use std::sync::Mutex;
use std::sync::mpsc::{self, Sender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{HINSTANCE, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetMessageW, HC_ACTION, HHOOK, KBDLLHOOKSTRUCT, LLKHF_EXTENDED, LLKHF_INJECTED,
    LLMHF_INJECTED, MSG, MSLLHOOKSTRUCT, PM_NOREMOVE, PeekMessageW, PostThreadMessageW,
    SetWindowsHookExW, UnhookWindowsHookEx, WH_KEYBOARD_LL, WH_MOUSE_LL, WM_KEYDOWN, WM_KEYUP,
    WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MBUTTONDOWN, WM_MBUTTONUP, WM_MOUSEHWHEEL, WM_MOUSEMOVE,
    WM_MOUSEWHEEL, WM_QUIT, WM_RBUTTONDOWN, WM_RBUTTONUP, WM_SYSKEYDOWN, WM_SYSKEYUP, WM_USER,
    WM_XBUTTONDOWN, WM_XBUTTONUP, XBUTTON1,
};
use windows::core::PCWSTR;

use super::lock;
use super::model::{KeyStroke, MAX_STEPS, MAX_WAIT_MS, MacroStep, MouseButton};

/// Intervalo mínimo entre movimientos grabados: ~60 Hz basta para reproducir trayectorias.
const MOUSE_MOVE_SAMPLE: Duration = Duration::from_millis(15);

struct Session {
    steps: Vec<MacroStep>,
    /// Instante hasta el que ya se contabilizó espera; arrastra los restos de milisegundo.
    clock: Option<Instant>,
    last_move: Option<Instant>,
    record_mouse_moves: bool,
}

impl Session {
    fn push(&mut self, step: MacroStep) {
        // Reserva hueco para la espera que precede al paso.
        if self.steps.len() + 2 > MAX_STEPS {
            return;
        }
        let now = Instant::now();
        match self.clock {
            Some(clock) => {
                let elapsed = now.saturating_duration_since(clock);
                let ms = elapsed.as_millis().min(u128::from(MAX_WAIT_MS)) as u32;
                if ms > 0 {
                    self.steps.push(MacroStep::Wait { ms });
                    self.clock = Some(clock + Duration::from_millis(u64::from(ms)));
                }
            }
            None => self.clock = Some(now),
        }
        self.steps.push(step);
    }

    fn push_move(&mut self, x: i32, y: i32) {
        if !self.record_mouse_moves {
            return;
        }
        let now = Instant::now();
        if self
            .last_move
            .is_some_and(|last| now.duration_since(last) < MOUSE_MOVE_SAMPLE)
        {
            return;
        }
        self.last_move = Some(now);
        self.push(MacroStep::MouseMove { x, y });
    }
}

// Los hooks de bajo nivel son callbacks sin contexto: la sesión activa tiene que ser global.
static SESSION: Mutex<Option<Session>> = Mutex::new(None);

/// Grabación en curso: hilo propio con los hooks y su bucle de mensajes.
pub struct Recorder {
    thread_id: u32,
    thread: JoinHandle<()>,
}

/**
 * Iniciar grabación
 *
 * Instala los hooks globales de teclado y ratón en un hilo dedicado. Ignora la
 * entrada inyectada para no grabar la reproducción de otras macros.
 *
 * [Entrada]: Si se graban los movimientos del ratón además de clics y rueda.
 * [Salida]: Grabación activa; error si Windows rechaza los hooks.
 */
pub fn start(record_mouse_moves: bool) -> Result<Recorder, String> {
    *lock(&SESSION) = Some(Session {
        steps: Vec::new(),
        clock: None,
        last_move: None,
        record_mouse_moves,
    });
    let (ready_tx, ready_rx) = mpsc::channel();
    let thread = thread::spawn(move || run_hook_thread(ready_tx));
    let ready = ready_rx
        .recv()
        .unwrap_or_else(|_| Err("El hilo de grabación terminó inesperadamente".into()));
    match ready {
        Ok(thread_id) => Ok(Recorder { thread_id, thread }),
        Err(e) => {
            let _ = thread.join();
            lock(&SESSION).take();
            Err(e)
        }
    }
}

impl Recorder {
    /**
     * Terminar grabación
     *
     * Desinstala los hooks y devuelve los pasos. Recorta las pulsaciones finales sin
     * soltar, que corresponden al atajo usado para detener.
     *
     * [Salida]: Pasos grabados; vacío si no hubo actividad.
     */
    pub fn finish(self) -> Vec<MacroStep> {
        // Sin el WM_QUIT el join bloquearía para siempre: en ese caso se abandona el hilo.
        match unsafe { PostThreadMessageW(self.thread_id, WM_QUIT, WPARAM(0), LPARAM(0)) } {
            Ok(()) => {
                let _ = self.thread.join();
            }
            Err(e) => eprintln!("No se pudo detener el hilo de grabación: {e}"),
        }
        let mut steps = lock(&SESSION).take().map(|s| s.steps).unwrap_or_default();
        while matches!(
            steps.last(),
            Some(MacroStep::KeyDown { .. } | MacroStep::Wait { .. })
        ) {
            steps.pop();
        }
        steps
    }
}

fn run_hook_thread(ready: Sender<Result<u32, String>>) {
    let hooks = unsafe { install_hooks() };
    let (keyboard, mouse) = match hooks {
        Ok(hooks) => hooks,
        Err(e) => {
            let _ = ready.send(Err(e));
            return;
        }
    };
    let mut msg = MSG::default();
    unsafe {
        // Fuerza la creación de la cola para que PostThreadMessageW no falle al detener.
        let _ = PeekMessageW(&mut msg, None, WM_USER, WM_USER, PM_NOREMOVE);
        let _ = ready.send(Ok(GetCurrentThreadId()));
        while GetMessageW(&mut msg, None, 0, 0).0 > 0 {}
        let _ = UnhookWindowsHookEx(mouse);
        let _ = UnhookWindowsHookEx(keyboard);
    }
}

unsafe fn install_hooks() -> Result<(HHOOK, HHOOK), String> {
    let error = |e: windows::core::Error| format!("Windows no permitió capturar la entrada: {e}");
    unsafe {
        let module = GetModuleHandleW(PCWSTR::null()).map_err(error)?;
        let instance = Some(HINSTANCE(module.0));
        let keyboard =
            SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_proc), instance, 0).map_err(error)?;
        match SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_proc), instance, 0) {
            Ok(mouse) => Ok((keyboard, mouse)),
            Err(e) => {
                let _ = UnhookWindowsHookEx(keyboard);
                Err(error(e))
            }
        }
    }
}

fn record(step: MacroStep) {
    if let Some(session) = lock(&SESSION).as_mut() {
        session.push(step);
    }
}

unsafe extern "system" fn keyboard_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let info = unsafe { &*(lparam.0 as *const KBDLLHOOKSTRUCT) };
        if !info.flags.contains(LLKHF_INJECTED) {
            let key = KeyStroke {
                vk: info.vkCode as u16,
                scan: info.scanCode as u16,
                extended: info.flags.contains(LLKHF_EXTENDED),
            };
            match wparam.0 as u32 {
                WM_KEYDOWN | WM_SYSKEYDOWN => record(MacroStep::KeyDown { key }),
                WM_KEYUP | WM_SYSKEYUP => record(MacroStep::KeyUp { key }),
                _ => {}
            }
        }
    }
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

unsafe extern "system" fn mouse_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let info = unsafe { &*(lparam.0 as *const MSLLHOOKSTRUCT) };
        if info.flags & LLMHF_INJECTED == 0 {
            record_mouse(wparam.0 as u32, info);
        }
    }
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

fn record_mouse(message: u32, info: &MSLLHOOKSTRUCT) {
    let (x, y) = (info.pt.x, info.pt.y);
    // La palabra alta de mouseData lleva el delta de rueda o el botón X pulsado.
    let high = (info.mouseData >> 16) as u16;
    let x_button = if high == XBUTTON1 {
        MouseButton::X1
    } else {
        MouseButton::X2
    };
    let step = match message {
        WM_MOUSEMOVE => {
            if let Some(session) = lock(&SESSION).as_mut() {
                session.push_move(x, y);
            }
            return;
        }
        WM_LBUTTONDOWN => MacroStep::MouseDown {
            button: MouseButton::Left,
            x,
            y,
        },
        WM_LBUTTONUP => MacroStep::MouseUp {
            button: MouseButton::Left,
            x,
            y,
        },
        WM_RBUTTONDOWN => MacroStep::MouseDown {
            button: MouseButton::Right,
            x,
            y,
        },
        WM_RBUTTONUP => MacroStep::MouseUp {
            button: MouseButton::Right,
            x,
            y,
        },
        WM_MBUTTONDOWN => MacroStep::MouseDown {
            button: MouseButton::Middle,
            x,
            y,
        },
        WM_MBUTTONUP => MacroStep::MouseUp {
            button: MouseButton::Middle,
            x,
            y,
        },
        WM_XBUTTONDOWN => MacroStep::MouseDown {
            button: x_button,
            x,
            y,
        },
        WM_XBUTTONUP => MacroStep::MouseUp {
            button: x_button,
            x,
            y,
        },
        WM_MOUSEWHEEL => MacroStep::Wheel {
            delta: high as i16,
            horizontal: false,
            x,
            y,
        },
        WM_MOUSEHWHEEL => MacroStep::Wheel {
            delta: high as i16,
            horizontal: true,
            x,
            y,
        },
        _ => return,
    };
    record(step);
}
