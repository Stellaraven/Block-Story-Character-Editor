// Tauri 命令模块
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use crate::crypto;

/// 存档文件信息
#[derive(Debug, Serialize, Deserialize)]
pub struct SaveFileInfo {
    pub filename: String,
    pub path: String,
    pub last_modified: u64,
    pub file_size: u64,
}

/// 扫描 EncryptedFile 文件夹中的所有 .chr 文件
#[tauri::command]
pub async fn scan_encrypted_folder() -> Result<Vec<SaveFileInfo>, String> {
    let encrypted_folder = PathBuf::from("EncryptedFile");

    // 检查文件夹是否存在
    if !encrypted_folder.exists() {
        // 如果不存在，创建文件夹
        fs::create_dir_all(&encrypted_folder)
            .map_err(|e| format!("创建 EncryptedFile 文件夹失败: {}", e))?;
        return Ok(Vec::new());
    }

    let mut save_files = Vec::new();

    // 读取文件夹内容
    let entries = fs::read_dir(&encrypted_folder)
        .map_err(|e| format!("读取文件夹失败: {}", e))?;

    for entry in entries {
        let entry = entry.map_err(|e| format!("读取文件条目失败: {}", e))?;
        let path = entry.path();

        // 只处理 .chr 文件
        if path.extension().and_then(|s| s.to_str()) == Some("chr") {
            let metadata = fs::metadata(&path)
                .map_err(|e| format!("读取文件元数据失败: {}", e))?;

            let last_modified = metadata
                .modified()
                .unwrap_or(SystemTime::UNIX_EPOCH)
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs();

            save_files.push(SaveFileInfo {
                filename: path
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("unknown")
                    .to_string(),
                path: path.to_string_lossy().to_string(),
                last_modified,
                file_size: metadata.len(),
            });
        }
    }

    // 按修改时间倒序排序（最新的在前）
    save_files.sort_by(|a, b| b.last_modified.cmp(&a.last_modified));

    Ok(save_files)
}

/// 解密存档文件
#[tauri::command]
pub async fn decrypt_save_file(filename: String) -> Result<serde_json::Value, String> {
    let file_path = PathBuf::from("EncryptedFile").join(&filename);

    println!("正在解密文件: {:?}", file_path);

    // 读取加密文件
    let encrypted_content = fs::read_to_string(&file_path)
        .map_err(|e| format!("读取文件失败: {}", e))?;

    println!("文件内容长度: {} bytes", encrypted_content.len());

    // 解密
    let decrypted_json = crypto::decrypt_save(&encrypted_content)?;

    println!("解密后内容长度: {} bytes", decrypted_json.len());
    println!("解密后内容前200字符: {}", &decrypted_json.chars().take(200).collect::<String>());

    // 解析 JSON
    let data: serde_json::Value = serde_json::from_str(&decrypted_json)
        .map_err(|e| {
            eprintln!("JSON 解析失败: {}", e);
            eprintln!("完整内容: {}", decrypted_json);
            format!("JSON 解析失败: {}. 请检查文件格式是否正确", e)
        })?;

    println!("成功解析 JSON，键数量: {}", data.as_object().map(|o| o.len()).unwrap_or(0));

    Ok(data)
}

/// 加密并保存存档文件
#[tauri::command]
pub async fn encrypt_and_save(
    data: serde_json::Value,
    filename: String,
) -> Result<(), String> {
    // 序列化为 JSON 字符串（紧凑格式，无空格）
    let json_str = serde_json::to_string(&data)
        .map_err(|e| format!("JSON 序列化失败: {}", e))?;

    // 加密
    let encrypted = crypto::encrypt_save(&json_str)?;

    // 写入文件
    let file_path = PathBuf::from("EncryptedFile").join(&filename);
    fs::write(&file_path, encrypted)
        .map_err(|e| format!("写入文件失败: {}", e))?;

    Ok(())
}

/// 检查每日任务完成数量
#[tauri::command]
pub async fn check_daily_quest_count(
    data: serde_json::Value,
    suffix: String,
) -> Result<i32, String> {
    let obj = data.as_object().ok_or("无效的存档数据格式")?;

    let mut total_completed = 0;

    // 统计所有 "Quest Complete: **_{suffix}" 的值
    for (key, value) in obj.iter() {
        if key.starts_with("Quest Complete: ") && key.ends_with(&suffix) {
            if let Some(count) = value.as_i64() {
                total_completed += count as i32;
            }
        }
    }

    Ok(total_completed)
}

/// 获取默认存档路径（Windows）
#[tauri::command]
pub async fn get_default_save_path() -> Result<String, String> {
    #[cfg(target_os = "windows")]
    {
        let userprofile = std::env::var("USERPROFILE")
            .map_err(|_| "无法获取用户目录".to_string())?;

        let path = format!(
            r"{}\AppData\LocalLow\Mindblocks\Block Story\characters",
            userprofile
        );

        if Path::new(&path).exists() {
            Ok(path)
        } else {
            Err("游戏存档目录不存在".to_string())
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        Err("此功能仅支持 Windows 系统".to_string())
    }
}
