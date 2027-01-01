mod commands;
mod engine;

#[cfg(test)]
mod tests;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    if let Err(error) = tauri::Builder::default()
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .manage(commands::optimizer::BatchTaskState::default())
        .manage(engine::history::HistoryState::default())
        .invoke_handler(tauri::generate_handler![
            commands::system::get_app_info,
            commands::files::read_local_text_file,
            commands::files::write_local_text_file,
            commands::optimizer::optimize_local_file,
            commands::optimizer::scan_local_folder,
            commands::optimizer::start_batch_optimization,
            commands::optimizer::cancel_batch_optimization,
            commands::optimizer::start_batch_simplification,
            commands::optimizer::cancel_batch_simplification,
            commands::simplify::simplify_code,
            commands::history::get_history,
            commands::history::add_history,
            commands::history::delete_history_item,
            commands::history::clear_history,
        ])
        .run(tauri::generate_context!())
    {
        eprintln!("Error while running Ikazuchi: {error}");
    }
}
