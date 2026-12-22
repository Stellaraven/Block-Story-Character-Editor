// 模块声明
pub mod crypto;
mod commands;

use commands::{
    scan_encrypted_folder,
    decrypt_save_file,
    encrypt_and_save,
    check_daily_quest_count,
    get_default_save_path,
    load_editable_achievements,
    import_save_file,
    import_save_file_content,
    import_saves_from_folder,
    export_single_save_to_folder,
    export_saves_to_folder,
    export_decrypted_json,
};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            scan_encrypted_folder,
            decrypt_save_file,
            encrypt_and_save,
            check_daily_quest_count,
            get_default_save_path,
            load_editable_achievements,
            import_save_file,
            import_save_file_content,
            import_saves_from_folder,
            export_single_save_to_folder,
            export_saves_to_folder,
            export_decrypted_json,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
