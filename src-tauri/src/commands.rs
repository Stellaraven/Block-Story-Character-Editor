// Tauri 命令模块
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use regex::Regex;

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

/// 修复 JSON 中省略前导零的浮点数
/// 例如：将 :.3 转换为 :0.3，将 :-.05 转换为 :-0.05
fn fix_json_float_format(json_str: &str) -> String {
    // 匹配 :. 后跟数字的情况（如 :.3）
    let re_positive = Regex::new(r":\.(\d)").unwrap();
    let fixed_positive = re_positive.replace_all(json_str, ":0.$1");

    // 匹配 :-. 后跟数字的情况（如 :-.05）
    let re_negative = Regex::new(r":-\.(\d)").unwrap();
    let fixed_negative = re_negative.replace_all(&fixed_positive, ":-0.$1");

    fixed_negative.to_string()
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

    // 修复 JSON 中省略前导零的浮点数格式
    let fixed_json = fix_json_float_format(&decrypted_json);

    println!("修复后的 JSON 前200字符: {}", &fixed_json.chars().take(200).collect::<String>());

    // 解析 JSON
    let data: serde_json::Value = serde_json::from_str(&fixed_json)
        .map_err(|e| {
            eprintln!("JSON 解析失败: {}", e);
            eprintln!("完整内容: {}", fixed_json);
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

/// 导入单个存档文件
#[tauri::command]
pub async fn import_save_file(source_path: String, overwrite: bool) -> Result<String, String> {
    println!("import_save_file 调用: source_path={}, overwrite={}", source_path, overwrite);

    let source = Path::new(&source_path);

    // 验证源文件存在
    if !source.exists() {
        return Err(format!("源文件不存在: {}", source_path));
    }

    // 验证文件扩展名为 .chr
    if source.extension().and_then(|s| s.to_str()) != Some("chr") {
        return Err(format!("文件格式错误: 只支持 .chr 文件"));
    }

    // 获取文件名
    let filename = source
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or("无法获取文件名".to_string())?;

    // 目标路径
    let target_folder = PathBuf::from("EncryptedFile");

    // 确保目标文件夹存在
    if !target_folder.exists() {
        fs::create_dir_all(&target_folder)
            .map_err(|e| format!("创建目标文件夹失败: {}", e))?;
    }

    let target_path = target_folder.join(filename);

    // 检查是否已存在同名文件
    if target_path.exists() && !overwrite {
        return Err(format!("存档 '{}' 已存在", filename));
    }

    // 复制文件（如果 overwrite=true，则覆盖已有文件）
    fs::copy(&source, &target_path)
        .map_err(|e| format!("复制文件失败: {}", e))?;

    Ok(filename.to_string())
}

/// 导入存档文件（接收文件内容，直接覆盖）
#[tauri::command]
pub async fn import_save_file_content(
    filename: String,
    content: String,
) -> Result<String, String> {
    println!("import_save_file_content 调用: filename={}", filename);

    // 验证文件扩展名为 .chr
    if !filename.ends_with(".chr") {
        return Err(format!("文件格式错误: 只支持 .chr 文件"));
    }

    // 目标路径
    let target_folder = PathBuf::from("EncryptedFile");

    // 确保目标文件夹存在
    if !target_folder.exists() {
        fs::create_dir_all(&target_folder)
            .map_err(|e| format!("创建目标文件夹失败: {}", e))?;
    }

    let target_path = target_folder.join(&filename);

    // 写入文件内容（直接覆盖）
    fs::write(&target_path, content.as_bytes())
        .map_err(|e| format!("写入文件失败: {}", e))?;

    Ok(filename)
}

/// 批量导入存档文件（从文件夹）
#[tauri::command]
pub async fn import_saves_from_folder(folder_path: String, overwrite: bool) -> Result<Vec<String>, String> {
    println!("import_saves_from_folder 调用: folder_path={}, overwrite={}", folder_path, overwrite);

    let folder = Path::new(&folder_path);

    // 验证文件夹存在
    if !folder.exists() || !folder.is_dir() {
        return Err(format!("文件夹不存在或无效: {}", folder_path));
    }

    let mut imported_files = Vec::new();
    let mut has_conflict = false;

    // 读取文件夹内容
    let entries = fs::read_dir(folder)
        .map_err(|e| format!("读取文件夹失败: {}", e))?;

    for entry in entries {
        let entry = entry.map_err(|e| format!("读取文件条目失败: {}", e))?;
        let path = entry.path();

        // 只处理 .chr 文件
        if path.extension().and_then(|s| s.to_str()) == Some("chr") {
            match import_save_file(path.to_string_lossy().to_string(), overwrite).await {
                Ok(filename) => {
                    imported_files.push(filename);
                }
                Err(e) => {
                    eprintln!("导入文件失败: {}", e);
                    // 检测是否为文件冲突错误
                    if e.contains("已存在") {
                        has_conflict = true;
                    }
                }
            }
        }
    }

    // 如果有冲突且不允许覆盖，返回错误让前端处理
    if has_conflict && !overwrite {
        return Err("部分存档文件已存在".to_string());
    }

    if imported_files.is_empty() {
        return Err("文件夹中没有找到 .chr 存档文件".to_string());
    }

    Ok(imported_files)
}

/// 成就条目结构
#[derive(Debug, Serialize, Deserialize)]
pub struct Achievement {
    pub key: String,           // 存档中的键名，如 "Achieve: Grand Giveaway daily_hardcore"
    pub title: String,         // 成就的中文标题
    pub type_name: String,     // 成就类型（如 "breakblock"、"collect"、"dailygift"）
    pub current_value: i64,    // 当前进度值
    pub max_value: i64,        // 最大值（目标值）
    pub is_completed: bool,    // 是否已完成（禁止编辑）
}

/// 导出解密后的JSON到DecryptedFile目录
/// 保持原始顺序，每个条目一行，冒号后无空格，行首无缩进
#[tauri::command]
pub async fn export_decrypted_json(
    data: serde_json::Value,
    filename: String,
) -> Result<String, String> {
    println!("export_decrypted_json 调用: filename={}", filename);

    // 获取JSON对象
    let obj = data.as_object()
        .ok_or("无效的存档数据格式：不是JSON对象")?;

    // 目标路径（替换扩展名为.json）
    let output_filename = if filename.ends_with(".chr") {
        filename.replace(".chr", ".json")
    } else {
        format!("{}.json", filename)
    };

    let target_folder = PathBuf::from("DecryptedFile");

    // 确保目标文件夹存在
    if !target_folder.exists() {
        fs::create_dir_all(&target_folder)
            .map_err(|e| format!("创建 DecryptedFile 文件夹失败: {}", e))?;
    }

    let target_path = target_folder.join(&output_filename);

    // 手动构建JSON字符串以保持键的顺序
    let mut lines = Vec::new();
    lines.push("{".to_string());

    let total_keys = obj.len();
    for (index, (key, value)) in obj.iter().enumerate() {
        // 序列化值（使用紧凑格式）
        let value_str = serde_json::to_string(value)
            .map_err(|e| format!("序列化值失败: {}", e))?;

        // 构建行：`"key":value,` 或 `"key":value`（最后一行无逗号）
        let line = if index < total_keys - 1 {
            format!("\"{}\":{},", key, value_str)
        } else {
            format!("\"{}\":{}", key, value_str)
        };

        lines.push(line);
    }

    lines.push("}".to_string());

    // 写入文件（每行用换行符连接）
    let content = lines.join("\n");
    fs::write(&target_path, content)
        .map_err(|e| format!("写入文件失败: {}", e))?;

    println!("成功导出到: {:?}", target_path);
    Ok(target_path.to_string_lossy().to_string())
}

/// 加载可编辑的成就
#[tauri::command]
pub async fn load_editable_achievements(
    data: serde_json::Value,
    suffix: String,
) -> Result<Vec<Achievement>, String> {
    println!("\n╔════════════════════════════════════════════════════════╗");
    println!("║         成就加载系统 - 调试日志                       ║");
    println!("╚════════════════════════════════════════════════════════╝");
    println!("当前难度后缀: '{}'", suffix);

    let obj = data.as_object().ok_or("无效的存档数据格式")?;
    println!("存档数据包含 {} 个键", obj.len());

    // 预扫描：列出所有成就条目
    let achievement_keys: Vec<&String> = obj.keys()
        .filter(|k| k.starts_with("Achieve: "))
        .collect();

    println!("\n存档中找到 {} 个成就条目:", achievement_keys.len());
    for (i, key) in achievement_keys.iter().enumerate() {
        println!("  {}. {}", i + 1, key);
    }

    // 筛选当前难度的成就
    // 注意：前端传入的 suffix 已经包含下划线（如 "_survival"）
    // 故事模式的 suffix 为空字符串，需要特殊处理：只匹配不包含其他难度后缀的成就
    let current_difficulty_achievements: Vec<&String> = if suffix.is_empty() {
        // 故事模式：排除所有带难度后缀的成就
        achievement_keys.iter()
            .filter(|k| {
                !k.contains("_survival")
                && !k.contains("_hardcore")
                && !k.contains("_creative")
            })
            .copied()
            .collect()
    } else {
        // 其他难度：匹配包含对应后缀的成就
        achievement_keys.iter()
            .filter(|k| k.contains(&suffix))
            .copied()
            .collect()
    };

    println!("\n当前难度 '{}' 下的成就条目: {} 个",
        if suffix.is_empty() { "story (无后缀)" } else { &suffix },
        current_difficulty_achievements.len()
    );
    println!("（匹配模式: {}）",
        if suffix.is_empty() {
            "排除 _survival, _hardcore, _creative".to_string()
        } else {
            format!("包含 '{}'", suffix)
        }
    );
    for (i, key) in current_difficulty_achievements.iter().enumerate() {
        println!("  {}. {}", i + 1, key);
    }

    // 从成就数据库加载元数据
    let database_path = PathBuf::from("database").join("achievements_database.json");
    println!("尝试读取成就数据库: {:?}", database_path);

    let database_content = fs::read_to_string(&database_path)
        .map_err(|e| format!("读取成就数据库失败: {}", e))?;

    let database: serde_json::Value = serde_json::from_str(&database_content)
        .map_err(|e| format!("解析成就数据库失败: {}", e))?;

    let achievements_array = database["achievements"]
        .as_array()
        .ok_or("成就数据库格式错误")?;

    println!("成就数据库包含 {} 个成就定义", achievements_array.len());

    let mut achievements = Vec::new();
    let mut matched_count = 0;
    let mut not_found_count = 0;
    let mut parse_error_count = 0;

    println!("========================================");
    println!("开始遍历存档中的成就条目...");
    println!("========================================");

    // 遍历存档中所有的成就条目
    // 格式包括：
    // 1. Achieve: {title} daily{suffix}
    // 2. Achieve: {title} break {suffix}
    // 3. Achieve: {title} kill {id}{suffix}
    // 4. Achieve: {title} collector{suffix}
    // 5. Achieve: {title} break {id}{suffix}
    // 6. Achieve: {title}{suffix} (完成标记)
    // 注意：suffix 已包含下划线，如 "_survival"；故事模式的 suffix 为空字符串
    for (key, value) in obj.iter() {
        // 匹配当前难度的成就
        let is_match = if suffix.is_empty() {
            // 故事模式：只匹配不包含任何难度后缀的成就
            key.starts_with("Achieve: ")
                && !key.contains("_survival")
                && !key.contains("_hardcore")
                && !key.contains("_creative")
        } else {
            // 其他难度：匹配包含对应后缀的成就
            key.starts_with("Achieve: ") && key.contains(&suffix)
        };

        if is_match {
            println!("\n[发现成就条目] {}", key);
            println!("  └─ 当前值: {:?}", value);

            // 提取成就的英文标题（去掉前缀 "Achieve: " 和各种中间部分及后缀）
            let prefix = "Achieve: ";
            let without_prefix = key.strip_prefix(prefix).unwrap_or("");

            // 尝试各种格式的解析
            let title_en = if let Some(pos) = without_prefix.find(" daily") {
                // 格式: {title} daily{suffix}
                &without_prefix[..pos]
            } else if let Some(pos) = without_prefix.find(" break ") {
                // 格式: {title} break {suffix} 或 {title} break {id}{suffix}
                &without_prefix[..pos]
            } else if let Some(pos) = without_prefix.find(" kill ") {
                // 格式: {title} kill {id}{suffix}
                &without_prefix[..pos]
            } else if let Some(pos) = without_prefix.find(" collector") {
                // 格式: {title} collector{suffix}
                &without_prefix[..pos]
            } else if let Some(pos) = without_prefix.rfind(&suffix) {
                // 格式: {title}{suffix} (完成标记)
                &without_prefix[..pos]
            } else {
                without_prefix
            };

            println!("  └─ 提取的英文标题: '{}'", title_en);

            // 检测是否为"完成标记"条目（格式: Achieve: {title}{suffix}，且值为1）
            // 这种条目是已完成成就的标记，对应的进度条目格式为其他类型
            let is_completion_marker = if suffix.is_empty() {
                // 故事模式：检测不包含空格的简单格式（如 "Achieve: Title"）
                !without_prefix.contains(' ') && value.as_i64() == Some(1)
            } else {
                // 其他难度：检测以 suffix 结尾且不包含特殊关键词的格式
                without_prefix.ends_with(&suffix)
                    && !without_prefix.contains(" daily")
                    && !without_prefix.contains(" break ")
                    && !without_prefix.contains(" kill ")
                    && !without_prefix.contains(" collector")
                    && value.as_i64() == Some(1)
            };

            if is_completion_marker {
                println!("  └─ 识别为完成标记，跳过（对应的进度条目应该已加载）");
                continue;
            }

            // 在数据库中查找对应的成就定义
            let achievement_def = achievements_array.iter().find(|def| {
                def["title"].as_str() == Some(title_en)
            });

            if let Some(def) = achievement_def {
                println!("  ✓ 在数据库中找到匹配!");

                if let Some(current_value) = value.as_i64() {
                    // 获取中文标题
                    let title_cn = def["title_cn"].as_str()
                        .or_else(|| def["title"].as_str())
                        .unwrap_or("")
                        .to_string();

                    // 获取成就类型
                    let type_name = def["requirement"]["type"].as_str()
                        .unwrap_or("unknown")
                        .to_string();

                    // 获取最大值（从 requirement.parameters.count）
                    let max_value = def["requirement"]["parameters"]["count"]
                        .as_str()
                        .and_then(|s| s.parse::<i64>().ok())
                        .unwrap_or(1);

                    // 判断是否已完成
                    let is_completed = current_value >= max_value;

                    println!("  └─ 中文名: {}", title_cn);
                    println!("  └─ 类型: {}", type_name);
                    println!("  └─ 进度: {}/{} ({})",
                        current_value,
                        max_value,
                        if is_completed { "已完成" } else { "未完成" }
                    );

                    achievements.push(Achievement {
                        key: key.clone(),
                        title: title_cn,
                        type_name,
                        current_value,
                        max_value,
                        is_completed,
                    });

                    matched_count += 1;
                } else {
                    println!("  ✗ 值类型错误: 无法解析为整数");
                    parse_error_count += 1;
                }
            } else {
                println!("  ✗ 在数据库中未找到匹配的成就定义!");
                println!("  └─ 查找的标题: '{}'", title_en);
                println!("  └─ 可能原因: 1) 标题拼写不一致 2) 数据库缺少此成就");

                // 列出数据库中前10个成就标题供参考
                println!("  └─ 数据库中的成就标题示例(前10个):");
                for (i, def) in achievements_array.iter().take(10).enumerate() {
                    if let Some(db_title) = def["title"].as_str() {
                        println!("      {}. '{}'", i + 1, db_title);
                    }
                }

                not_found_count += 1;
            }
        }
    }

    println!("\n========================================");
    println!("成就加载统计:");
    println!("  - 成功匹配: {} 个", matched_count);
    println!("  - 数据库未找到: {} 个", not_found_count);
    println!("  - 值解析错误: {} 个", parse_error_count);
    println!("  - 总计返回: {} 个", achievements.len());
    println!("========================================");

    Ok(achievements)
}
