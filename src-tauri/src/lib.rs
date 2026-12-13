mod launcher;
mod pen;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(pen::on_shortcut)
                .build(),
        )
        .manage(pen::PenState::default())
        .invoke_handler(tauri::generate_handler![
            pen::commands::open_pen,
            pen::commands::set_pen_passthrough
        ])
        .setup(|app| {
            launcher::anchor_bottom_right(app.handle())?;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
