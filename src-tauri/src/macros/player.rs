use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBD_EVENT_FLAGS, KEYBDINPUT,
    KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, KEYEVENTF_SCANCODE, KEYEVENTF_UNICODE,
    MOUSE_EVENT_FLAGS, MOUSEEVENTF_ABSOLUTE, MOUSEEVENTF_HWHEEL, MOUSEEVENTF_LEFTDOWN,
    MOUSEEVENTF_LEFTUP, MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP, MOUSEEVENTF_MOVE,
    MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP, MOUSEEVENTF_VIRTUALDESK, MOUSEEVENTF_WHEEL,
    MOUSEEVENTF_XDOWN, MOUSEEVENTF_XUP, MOUSEINPUT, SendInput, VIRTUAL_KEY, VK_CONTROL, VK_LWIN,
    VK_MENU, VK_RETURN, VK_RWIN, VK_SHIFT, VK_TAB,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetSystemMetrics, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN,
    XBUTTON1, XBUTTON2,
};

use super::model::{KeyStroke, Macro, MacroStep, MouseButton};

/// Cada cuánto se comprueba la cancelación durante una espera.
const CANCEL_POLL: Duration = Duration::from_millis(10);
/// Retraso máximo acumulado antes de resincronizar el reloj (p. ej. tras suspender el equipo).
const MAX_SCHEDULE_LAG: Duration = Duration::from_millis(250);
/// Rango de coordenadas absolutas de SendInput.
const ABSOLUTE_RANGE: f64 = 65535.0;
const KEY_DOWN_MASK: u16 = 0x8000;
/// Si siguen pulsadas al empezar (p. ej. el atajo que lanzó la macro), se combinarían con lo reproducido.
const MODIFIER_KEYS: [VIRTUAL_KEY; 5] = [VK_SHIFT, VK_CONTROL, VK_MENU, VK_LWIN, VK_RWIN];

/**
 * Reproducir macro
 *
 * Ejecuta los pasos con la velocidad y repeticiones configuradas. Programa las esperas
 * sobre un reloj absoluto para que la granularidad de Windows no acumule desfase.
 * Al terminar o cancelar suelta las teclas y botones que hayan quedado pulsados.
 *
 * [Entrada]: Macro, retardo inicial y bandera de cancelación.
 * [Salida]: Error si Windows rechaza la entrada simulada.
 */
pub fn run(item: &Macro, start_delay: Duration, cancel: &AtomicBool) -> Result<(), String> {
    if !wait_until(Instant::now() + start_delay, cancel) || !wait_modifiers_released(cancel) {
        return Ok(());
    }
    let mut pressed = Pressed::default();
    let result = play(item, cancel, &mut pressed);
    pressed.release_all();
    result
}

fn play(item: &Macro, cancel: &AtomicBool, pressed: &mut Pressed) -> Result<(), String> {
    let speed = item.playback.speed;
    let mut deadline = Instant::now();
    let mut iteration = 0;
    while item.playback.repeat_count == 0 || iteration < item.playback.repeat_count {
        let screen = VirtualScreen::current();
        for step in &item.steps {
            if cancel.load(Ordering::Relaxed) {
                return Ok(());
            }
            match step {
                MacroStep::Wait { ms } => {
                    if let Some(floor) = Instant::now().checked_sub(MAX_SCHEDULE_LAG) {
                        deadline = deadline.max(floor);
                    }
                    deadline += Duration::from_secs_f64(f64::from(*ms) / 1000.0 / speed);
                    if !wait_until(deadline, cancel) {
                        return Ok(());
                    }
                }
                MacroStep::KeyDown { key } => {
                    send(key_input(key, false))?;
                    pressed.keys.insert(*key);
                }
                MacroStep::KeyUp { key } => {
                    send(key_input(key, true))?;
                    pressed.keys.remove(key);
                }
                MacroStep::MouseMove { x, y } => {
                    send(screen.mouse(*x, *y, MOUSE_EVENT_FLAGS(0), 0))?
                }
                MacroStep::MouseDown { button, x, y } => {
                    let (flags, data) = button_flags(*button, false);
                    send(screen.mouse(*x, *y, flags, data))?;
                    pressed.buttons.insert(*button);
                }
                MacroStep::MouseUp { button, x, y } => {
                    let (flags, data) = button_flags(*button, true);
                    send(screen.mouse(*x, *y, flags, data))?;
                    pressed.buttons.remove(button);
                }
                MacroStep::Wheel {
                    delta,
                    horizontal,
                    x,
                    y,
                } => {
                    let flags = if *horizontal {
                        MOUSEEVENTF_HWHEEL
                    } else {
                        MOUSEEVENTF_WHEEL
                    };
                    send(screen.mouse(*x, *y, flags, i32::from(*delta) as u32))?;
                }
                MacroStep::Text { text } => type_text(text)?,
                MacroStep::KeyCombo { keys } => {
                    let downs = keys.iter().map(|k| key_input(k, false));
                    let ups = keys.iter().rev().map(|k| key_input(k, true));
                    send_all(&downs.chain(ups).collect::<Vec<_>>())?;
                }
                MacroStep::Click {
                    button,
                    x,
                    y,
                    count,
                } => {
                    let (down, data) = button_flags(*button, false);
                    let (up, _) = button_flags(*button, true);
                    let mut inputs = vec![screen.mouse(*x, *y, MOUSE_EVENT_FLAGS(0), 0)];
                    for _ in 0..*count {
                        inputs.push(mouse_input(0, 0, down, data));
                        inputs.push(mouse_input(0, 0, up, data));
                    }
                    send_all(&inputs)?;
                }
            }
        }
        iteration += 1;
    }
    Ok(())
}

/// Devuelve false si se canceló antes de llegar al instante indicado.
fn wait_until(deadline: Instant, cancel: &AtomicBool) -> bool {
    loop {
        if cancel.load(Ordering::Relaxed) {
            return false;
        }
        let now = Instant::now();
        if now >= deadline {
            return true;
        }
        thread::sleep((deadline - now).min(CANCEL_POLL));
    }
}

fn wait_modifiers_released(cancel: &AtomicBool) -> bool {
    while MODIFIER_KEYS
        .iter()
        .any(|vk| unsafe { GetAsyncKeyState(i32::from(vk.0)) } as u16 & KEY_DOWN_MASK != 0)
    {
        if cancel.load(Ordering::Relaxed) {
            return false;
        }
        thread::sleep(CANCEL_POLL);
    }
    true
}

#[derive(Default)]
struct Pressed {
    keys: HashSet<KeyStroke>,
    buttons: HashSet<MouseButton>,
}

impl Pressed {
    fn release_all(&mut self) {
        for key in self.keys.drain() {
            let _ = send(key_input(&key, true));
        }
        for button in self.buttons.drain() {
            let (flags, data) = button_flags(button, true);
            let _ = send(mouse_input(0, 0, flags, data));
        }
    }
}

fn send(input: INPUT) -> Result<(), String> {
    send_all(&[input])
}

// Un solo SendInput evita que la entrada real del usuario se intercale en mitad del lote.
fn send_all(inputs: &[INPUT]) -> Result<(), String> {
    let sent = unsafe { SendInput(inputs, size_of::<INPUT>() as i32) };
    if sent as usize == inputs.len() {
        Ok(())
    } else {
        Err(format!(
            "Windows rechazó la entrada simulada: {}",
            std::io::Error::last_os_error()
        ))
    }
}

// Con código de escaneo la tecla llega también a juegos que leen la entrada en bruto.
fn key_input(key: &KeyStroke, up: bool) -> INPUT {
    let mut flags = KEYBD_EVENT_FLAGS(0);
    if up {
        flags |= KEYEVENTF_KEYUP;
    }
    if key.extended {
        flags |= KEYEVENTF_EXTENDEDKEY;
    }
    let (vk, scan) = if key.scan != 0 {
        flags |= KEYEVENTF_SCANCODE;
        (VIRTUAL_KEY(0), key.scan)
    } else {
        (VIRTUAL_KEY(key.vk), 0)
    };
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: scan,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

// Saltos de línea y tabuladores como teclas reales: muchas apps ignoran \n o \t en Unicode.
fn type_text(text: &str) -> Result<(), String> {
    let mut inputs = Vec::with_capacity(text.len() * 2);
    for c in text.chars() {
        let vk = match c {
            '\r' => continue,
            '\n' => Some(VK_RETURN),
            '\t' => Some(VK_TAB),
            _ => None,
        };
        if let Some(vk) = vk {
            let key = KeyStroke {
                vk: vk.0,
                scan: 0,
                extended: false,
            };
            inputs.push(key_input(&key, false));
            inputs.push(key_input(&key, true));
            continue;
        }
        let mut units = [0u16; 2];
        for unit in c.encode_utf16(&mut units) {
            inputs.push(unicode_input(*unit, false));
            inputs.push(unicode_input(*unit, true));
        }
    }
    send_all(&inputs)
}

fn unicode_input(unit: u16, up: bool) -> INPUT {
    let flags = if up {
        KEYEVENTF_UNICODE | KEYEVENTF_KEYUP
    } else {
        KEYEVENTF_UNICODE
    };
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VIRTUAL_KEY(0),
                wScan: unit,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

fn mouse_input(dx: i32, dy: i32, flags: MOUSE_EVENT_FLAGS, data: u32) -> INPUT {
    INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dx,
                dy,
                mouseData: data,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

fn button_flags(button: MouseButton, up: bool) -> (MOUSE_EVENT_FLAGS, u32) {
    match (button, up) {
        (MouseButton::Left, false) => (MOUSEEVENTF_LEFTDOWN, 0),
        (MouseButton::Left, true) => (MOUSEEVENTF_LEFTUP, 0),
        (MouseButton::Right, false) => (MOUSEEVENTF_RIGHTDOWN, 0),
        (MouseButton::Right, true) => (MOUSEEVENTF_RIGHTUP, 0),
        (MouseButton::Middle, false) => (MOUSEEVENTF_MIDDLEDOWN, 0),
        (MouseButton::Middle, true) => (MOUSEEVENTF_MIDDLEUP, 0),
        (MouseButton::X1, false) => (MOUSEEVENTF_XDOWN, u32::from(XBUTTON1)),
        (MouseButton::X1, true) => (MOUSEEVENTF_XUP, u32::from(XBUTTON1)),
        (MouseButton::X2, false) => (MOUSEEVENTF_XDOWN, u32::from(XBUTTON2)),
        (MouseButton::X2, true) => (MOUSEEVENTF_XUP, u32::from(XBUTTON2)),
    }
}

/// Rectángulo que abarca todos los monitores, en píxeles físicos.
struct VirtualScreen {
    left: i32,
    top: i32,
    width: i32,
    height: i32,
}

impl VirtualScreen {
    fn current() -> Self {
        unsafe {
            Self {
                left: GetSystemMetrics(SM_XVIRTUALSCREEN),
                top: GetSystemMetrics(SM_YVIRTUALSCREEN),
                width: GetSystemMetrics(SM_CXVIRTUALSCREEN),
                height: GetSystemMetrics(SM_CYVIRTUALSCREEN),
            }
        }
    }

    /// Mueve el cursor a (x, y) y aplica la acción en el mismo evento.
    fn mouse(&self, x: i32, y: i32, action: MOUSE_EVENT_FLAGS, data: u32) -> INPUT {
        let flags = action | MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_VIRTUALDESK;
        mouse_input(
            normalize(x, self.left, self.width),
            normalize(y, self.top, self.height),
            flags,
            data,
        )
    }
}

// Coordenadas fuera del escritorio actual (otro monitor desconectado) se ajustan al borde.
fn normalize(value: i32, origin: i32, extent: i32) -> i32 {
    let last = (extent - 1).max(1);
    let offset = (value - origin).clamp(0, last);
    (f64::from(offset) * ABSOLUTE_RANGE / f64::from(last)).round() as i32
}
