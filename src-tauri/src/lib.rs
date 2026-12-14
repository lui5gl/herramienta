mod launcher;
mod macros;
mod pen;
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
            macros::commands::list_running_apps
        ])
        .setup(|app| {
            launcher::anchor_bottom_right(app.handle())?;
            launcher::keep_resident(app.handle());
            macros::setup(app.handle())?;
            tray::create(app.handle())?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
