mod launcher;
mod macros;
mod pen;
mod proxy;
mod scripts;
mod share;
mod storage;
mod tray;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    pen::on_shortcut(app, shortcut, event);
                    macros::on_shortcut(app, shortcut, event);
                })
                .build(),
        )
        .manage(pen::PenState::default())
        .invoke_handler(tauri::generate_handler![
            pen::commands::open_pen,
            pen::commands::set_pen_passthrough,
            proxy::commands::list_proxies,
            proxy::commands::get_proxy_status,
            proxy::commands::create_proxy,
            proxy::commands::save_proxy,
            proxy::commands::delete_proxy,
            proxy::commands::set_active_proxy,
            macros::commands::open_macros,
            macros::commands::list_macros,
            macros::commands::create_macro,
            macros::commands::capture_cursor_position,
            macros::commands::save_macro,
            macros::commands::delete_macro,
            macros::commands::start_recording,
            macros::commands::play_macro,
            macros::commands::stop_macro,
            macros::commands::get_macro_status,
            macros::commands::list_running_apps,
            macros::commands::export_macro,
            macros::commands::preview_macro_import,
            macros::commands::import_macro,
            scripts::commands::open_scripts,
            scripts::commands::list_scripts,
            scripts::commands::create_script,
            scripts::commands::save_script,
            scripts::commands::delete_script,
            scripts::commands::list_running_scripts,
            scripts::commands::start_script,
            scripts::commands::stop_script,
            scripts::commands::lint_script,
            scripts::commands::list_script_history,
            scripts::commands::list_script_runs,
            scripts::commands::export_script,
            scripts::commands::preview_script_import,
            scripts::commands::import_script
        ])
        .setup(|app| {
            launcher::anchor_bottom_right(app.handle())?;
            launcher::keep_resident(app.handle());
            macros::setup(app.handle())?;
            scripts::setup(app.handle())?;
            proxy::setup(app.handle())?;
            tray::create(app.handle())?;
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while building tauri application")
        .run(|app, event| {
            if let tauri::RunEvent::Exit = event {
                scripts::shutdown(app);
            }
        });
}
