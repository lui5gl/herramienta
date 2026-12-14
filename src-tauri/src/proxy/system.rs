use std::io::ErrorKind;

use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::Networking::WinInet::{
    INTERNET_OPTION_REFRESH, INTERNET_OPTION_SETTINGS_CHANGED, InternetSetOptionW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    HWND_BROADCAST, SMTO_ABORTIFHUNG, SendMessageTimeoutW, WM_SETTINGCHANGE,
};
use winreg::RegKey;
use winreg::enums::{HKEY_CURRENT_USER, KEY_READ, KEY_SET_VALUE};

use super::model::{BYPASS_LOCAL, ProxyProfile};

const INTERNET_SETTINGS_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Internet Settings";
const ENVIRONMENT_KEY: &str = "Environment";
const VALUE_PROXY_ENABLE: &str = "ProxyEnable";
const VALUE_PROXY_SERVER: &str = "ProxyServer";
const VALUE_PROXY_OVERRIDE: &str = "ProxyOverride";
const ENV_HTTP_PROXY: &str = "HTTP_PROXY";
const ENV_HTTPS_PROXY: &str = "HTTPS_PROXY";
const ENV_NO_PROXY: &str = "NO_PROXY";
/// Equivalente de `<local>` para NO_PROXY, que no entiende ese token.
const ENV_LOCAL_HOSTS: &str = "localhost,127.0.0.1";
const BROADCAST_TIMEOUT_MS: u32 = 2000;

fn io_error(context: &str, e: std::io::Error) -> String {
    format!("{context}: {e}")
}

/// Un valor ausente es un estado válido (nunca se configuró): solo se propaga el resto de errores.
fn read_optional<T: winreg::types::FromRegValue>(
    key: &RegKey,
    name: &str,
) -> Result<Option<T>, String> {
    match key.get_value::<T, _>(name) {
        Ok(value) => Ok(Some(value)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(io_error(&format!("No se pudo leer {name}"), e)),
    }
}

/**
 * Leer proxy del sistema
 *
 * Consulta la configuración de proxy del usuario que usan Edge, Chrome y la
 * mayoría de aplicaciones.
 *
 * [Entrada]: Ninguna.
 * [Salida]: Servidor configurado si el proxy está activo; `None` si no.
 */
pub fn enabled_server() -> Result<Option<String>, String> {
    let settings = RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey_with_flags(INTERNET_SETTINGS_KEY, KEY_READ)
        .map_err(|e| io_error("No se pudo abrir la configuración de Internet", e))?;
    let enabled = read_optional::<u32>(&settings, VALUE_PROXY_ENABLE)?.unwrap_or(0);
    if enabled == 0 {
        return Ok(None);
    }
    Ok(read_optional::<String>(&settings, VALUE_PROXY_SERVER)?.filter(|s| !s.is_empty()))
}

/**
 * Aplicar proxy
 *
 * Activa el perfil, o desactiva el proxy si es `None`, en el proxy del sistema
 * del usuario y en las variables de entorno HTTP_PROXY, HTTPS_PROXY y NO_PROXY
 * del usuario. Las variables solo las ven los procesos que se inicien después.
 * Al desactivar se borran esas variables aunque no las hubiera creado la app.
 *
 * [Entrada]: Perfil a activar o `None` para conexión directa.
 * [Salida]: Error descriptivo si falla alguna escritura en el registro.
 */
pub fn apply(profile: Option<&ProxyProfile>) -> Result<(), String> {
    let hkcu = RegKey::predef(HKEY_CURRENT_USER);
    write_system_proxy(&hkcu, profile)?;
    write_environment(&hkcu, profile)?;
    notify_changed();
    Ok(())
}

fn write_system_proxy(hkcu: &RegKey, profile: Option<&ProxyProfile>) -> Result<(), String> {
    let settings = hkcu
        .open_subkey_with_flags(INTERNET_SETTINGS_KEY, KEY_SET_VALUE)
        .map_err(|e| io_error("No se pudo abrir la configuración de Internet", e))?;
    let set = |name: &str, result: std::io::Result<()>| {
        result.map_err(|e| io_error(&format!("No se pudo escribir {name}"), e))
    };
    match profile {
        Some(p) => {
            set(VALUE_PROXY_SERVER, settings.set_value(VALUE_PROXY_SERVER, &p.server()))?;
            set(
                VALUE_PROXY_OVERRIDE,
                settings.set_value(VALUE_PROXY_OVERRIDE, &p.bypass.join(";")),
            )?;
            set(VALUE_PROXY_ENABLE, settings.set_value(VALUE_PROXY_ENABLE, &1u32))
        }
        None => set(VALUE_PROXY_ENABLE, settings.set_value(VALUE_PROXY_ENABLE, &0u32)),
    }
}

fn write_environment(hkcu: &RegKey, profile: Option<&ProxyProfile>) -> Result<(), String> {
    let env = hkcu
        .open_subkey_with_flags(ENVIRONMENT_KEY, KEY_SET_VALUE)
        .map_err(|e| io_error("No se pudo abrir las variables de entorno", e))?;
    let values: [(&str, Option<String>); 3] = match profile {
        Some(p) => {
            let url = format!("http://{}", p.server());
            let no_proxy = no_proxy_value(&p.bypass);
            [
                (ENV_HTTP_PROXY, Some(url.clone())),
                (ENV_HTTPS_PROXY, Some(url)),
                (ENV_NO_PROXY, (!no_proxy.is_empty()).then_some(no_proxy)),
            ]
        }
        None => [(ENV_HTTP_PROXY, None), (ENV_HTTPS_PROXY, None), (ENV_NO_PROXY, None)],
    };
    for (name, value) in values {
        let result = match value {
            Some(v) => env.set_value(name, &v),
            None => match env.delete_value(name) {
                Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
                other => other,
            },
        };
        result.map_err(|e| io_error(&format!("No se pudo escribir {name}"), e))?;
    }
    Ok(())
}

fn no_proxy_value(bypass: &[String]) -> String {
    bypass
        .iter()
        .map(|entry| if entry == BYPASS_LOCAL { ENV_LOCAL_HOSTS } else { entry })
        .collect::<Vec<_>>()
        .join(",")
}

// Best effort: el registro ya está escrito; sin aviso solo tardan más en enterarse las apps abiertas.
fn notify_changed() {
    let environment: Vec<u16> = "Environment\0".encode_utf16().collect();
    // SAFETY: los punteros son válidos durante las llamadas y el buffer termina en nulo.
    unsafe {
        let _ = InternetSetOptionW(None, INTERNET_OPTION_SETTINGS_CHANGED, None, 0);
        let _ = InternetSetOptionW(None, INTERNET_OPTION_REFRESH, None, 0);
        SendMessageTimeoutW(
            HWND_BROADCAST,
            WM_SETTINGCHANGE,
            WPARAM(0),
            LPARAM(environment.as_ptr() as isize),
            SMTO_ABORTIFHUNG,
            BROADCAST_TIMEOUT_MS,
            None,
        );
    }
}
