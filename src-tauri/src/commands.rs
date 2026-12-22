// Tauri 命令模块
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;
use regex::Regex;
use indexmap::IndexMap;

use crate::crypto;

/// 是否启用存档 AES-256-CBC 加解密功能
/// 当前游戏版本已取消角色存档加密，暂时禁用；后续若游戏恢复加密，改为 `true` 即可重新启用。
pub(crate) const ENCRYPTION_ENABLED: bool = false;

/// 编辑器 .chr 存档缓存目录（相对进程工作目录）
const DUMPED_CHR_DIR: &str = "Dumpedchr";

/// 编辑器导出的可读 .json 存档目录（相对进程工作目录）
const DUMPED_JSON_DIR: &str = "Dumpedjson";

/// 存档文件信息
#[derive(Debug, Serialize, Deserialize)]
pub struct SaveFileInfo {
    pub filename: String,
    pub path: String,
    pub last_modified: u64,
    pub file_size: u64,
    /// 是否为加密存档（false = 明文 JSON 存档）
    pub encrypted: bool,
}

/// 读取（并按需解密）后的存档
#[derive(Debug, Serialize)]
pub struct LoadedSave {
    pub filename: String,
    /// true = AES 加密存档，false = 明文 JSON 存档
    pub encrypted: bool,
    /// 保序的存档数据
    pub data: IndexMap<String, serde_json::Value>,
}

/// 扫描 Dumpedchr 文件夹中的所有 .chr 文件
#[tauri::command]
pub async fn scan_encrypted_folder() -> Result<Vec<SaveFileInfo>, String> {
    let chr_folder = PathBuf::from(DUMPED_CHR_DIR);

    // 检查文件夹是否存在
    if !chr_folder.exists() {
        // 如果不存在，创建文件夹
        fs::create_dir_all(&chr_folder)
            .map_err(|e| format!("创建 {} 文件夹失败: {}", DUMPED_CHR_DIR, e))?;
        return Ok(Vec::new());
    }

    let mut save_files = Vec::new();

    // 读取文件夹内容
    let entries = fs::read_dir(&chr_folder)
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

            // 加解密禁用期间跳过密文检测，直接标记为明文，避免扫描时全量读取文件
            let encrypted = if ENCRYPTION_ENABLED {
                fs::read_to_string(&path)
                    .map(|content| !looks_like_plain_save(&content))
                    .unwrap_or(true)
            } else {
                false
            };

            save_files.push(SaveFileInfo {
                filename: path
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("unknown")
                    .to_string(),
                path: path.to_string_lossy().to_string(),
                last_modified,
                file_size: metadata.len(),
                encrypted,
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
    // 匹配 : 后跟可选的负号和小数点的情况（如 :.3 或 :-.05）
    let re = Regex::new(r":(-?)\.").unwrap();
    re.replace_all(json_str, ":${1}0.").to_string()
}

/// 去掉 UTF-8 BOM 与首尾空白，得到存档正文
fn save_text_body(raw: &str) -> &str {
    raw.trim_start_matches('\u{feff}').trim()
}

/// 快速判断是否为明文 JSON 存档
/// 加密存档是 Base64 文本，字符集里没有 '{'，因此首字符即可区分
pub(crate) fn looks_like_plain_save(raw: &str) -> bool {
    save_text_body(raw).starts_with('{')
}

/// 解析存档正文为保序 JSON
/// 游戏写档时会省略浮点前导 0（如 :.5），必须先修复才能被严格解析器接受
pub(crate) fn parse_save_json(
    text: &str,
) -> Result<IndexMap<String, serde_json::Value>, String> {
    let fixed_json = fix_json_float_format(text);
    serde_json::from_str(&fixed_json).map_err(|e| {
        eprintln!("JSON 解析失败: {}", e);
        format!("JSON 解析失败: {}. 请检查文件格式是否正确", e)
    })
}

/// 自动识别存档格式并解析
///
/// 返回 `(数据, 是否加密)`：
/// - 正文以 `{` 开头 → 明文 JSON 存档，直接解析
/// - 否则按 Base64 + AES-256-CBC 解密，解密成功且能解析才认为是加密存档
pub(crate) fn decode_save_text(
    raw: &str,
) -> Result<(IndexMap<String, serde_json::Value>, bool), String> {
    let body = save_text_body(raw);

    if body.is_empty() {
        return Err("存档内容为空".to_string());
    }

    // 明文存档
    if body.starts_with('{') {
        let data = parse_save_json(body)?;
        return Ok((data, false));
    }

    // 加密存档（受 ENCRYPTION_ENABLED 开关控制）
    if !ENCRYPTION_ENABLED {
        return Err(
            "当前已暂时禁用存档解密功能，仅支持读取明文 JSON 格式的 .chr 存档（检测到非明文内容）"
                .to_string(),
        );
    }

    let plaintext = crypto::decrypt_save(body)
        .map_err(|e| format!("既不是明文 JSON，也无法按加密存档解密: {}", e))?;
    let data = parse_save_json(&plaintext)?;
    Ok((data, true))
}

/// 读取存档文件：自动识别明文 / 加密格式，并解析为保序 JSON
#[tauri::command]
pub async fn decrypt_save_file(filename: String) -> Result<LoadedSave, String> {
    let file_path = PathBuf::from(DUMPED_CHR_DIR).join(&filename);

    println!("正在读取存档文件: {:?}", file_path);

    let raw = fs::read_to_string(&file_path)
        .map_err(|e| format!("读取文件失败: {}", e))?;

    println!("文件内容长度: {} bytes", raw.len());

    let (data, encrypted) = decode_save_text(&raw)?;

    println!(
        "存档格式: {}，键数量: {}",
        if encrypted { "加密（AES-256-CBC）" } else { "明文 JSON" },
        data.len()
    );

    Ok(LoadedSave {
        filename,
        encrypted,
        data,
    })
}

/// 检查键名是否需要强制转换为浮点数
/// 包括玩家属性和宠物属性
fn should_force_float(key: &str) -> bool {
    // 玩家属性列表（需要匹配任意难度后缀）
    const PLAYER_ATTRIBUTES: &[&str] = &[
        "Current Health",
        "Max Health",
        "Max Health Regen",
        "Current Mana",
        "Max Mana",
        "Max Mana Regen",
        "Current Breath",
        "Max Breath",
        "Max Breath Regen",
        "Max Armor",
        "Max Loot Distance",
        "Max Walk Speed",
        "Max Fly Speed",
        "Max Dig Speed",
        "Max Sword Damage",
        "Max Magic Damage",
        "Max Bow Force",
        "Max Bow Damage",
        "Max Gun Damage",
        "Current Hunger",
        "Max Hunger",
        "Max Hunger Regen",
    ];

    // 宠物属性模式（格式：Pet_name(Clone) 属性名）
    const PET_ATTRIBUTES: &[&str] = &[
        " Attack",
        " Fireball",
        " MaxHealth",
        " CurHealth",
        " Hunger",
    ];

    // 检查是否为玩家属性（带难度后缀）
    for attr in PLAYER_ATTRIBUTES {
        if key.starts_with(attr) && (
            key.ends_with("_survival") ||
            key.ends_with("_hardcore") ||
            key.ends_with("_creative") ||
            key == *attr  // 故事模式无后缀
        ) {
            return true;
        }
    }

    // 检查是否为宠物属性
    // 格式：{PetName}(Clone) {AttributeName} 或 {PetName}(Clone) {AttributeName}_{difficulty}
    if key.contains("(Clone)") {
        for attr in PET_ATTRIBUTES {
            // 检查是否包含属性名（后面可能有难度后缀）
            if key.contains(attr) {
                // 进一步验证：属性名后面应该是结束、_survival、_hardcore 或 _creative
                let attr_pos = key.find(attr).unwrap();
                let after_attr = &key[attr_pos + attr.len()..];

                if after_attr.is_empty()
                    || after_attr == "_survival"
                    || after_attr == "_hardcore"
                    || after_attr == "_creative" {
                    return true;
                }
            }
        }
    }

    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_should_force_float_player_attributes() {
        // 测试玩家属性（各难度）
        assert!(should_force_float("Current Health_survival"));
        assert!(should_force_float("Max Health_hardcore"));
        assert!(should_force_float("Max Mana_creative"));
        assert!(should_force_float("Current Hunger_survival"));

        // 测试故事模式（无后缀）
        assert!(should_force_float("Current Health"));
        assert!(should_force_float("Max Health"));

        // 测试不匹配的属性
        assert!(!should_force_float("Current Level_survival"));
        assert!(!should_force_float("Experience_survival"));
    }

    #[test]
    fn test_should_force_float_pet_attributes() {
        // 测试宠物属性（无后缀）
        assert!(should_force_float("Drako(Clone) Attack"));
        assert!(should_force_float("Mech(Clone) MaxHealth"));
        assert!(should_force_float("Snowman(Clone) CurHealth"));
        assert!(should_force_float("Perseus(Clone) Hunger"));

        // 测试宠物属性（带难度后缀）
        assert!(should_force_float("Drako(Clone) Attack_survival"));
        assert!(should_force_float("Mech(Clone) MaxHealth_hardcore"));
        assert!(should_force_float("Perseus(Clone) Fireball_creative"));
        assert!(should_force_float("Arachy(Clone) CurHealth_survival"));

        // 测试不匹配的属性
        assert!(!should_force_float("Drako(Clone) Name"));
        assert!(!should_force_float("Some Random Key"));
    }

    #[test]
    fn test_ensure_float_value() {
        // 测试整数转浮点数
        let int_val = serde_json::json!(100);
        let result = ensure_float_value(int_val);
        assert_eq!(result, serde_json::json!(100.0));

        // 测试浮点数保持不变
        let float_val = serde_json::json!(100.5);
        let result = ensure_float_value(float_val);
        assert_eq!(result, serde_json::json!(100.5));

        // 测试非数字类型保持不变
        let string_val = serde_json::json!("test");
        let result = ensure_float_value(string_val);
        assert_eq!(result, serde_json::json!("test"));
    }

    #[test]
    fn test_looks_like_plain_save() {
        assert!(looks_like_plain_save(r#"{"a":1}"#));
        assert!(looks_like_plain_save("  \r\n{\"a\":1}"));
        assert!(looks_like_plain_save("\u{feff}{\"a\":1}"));

        // Base64 字符集里没有 '{'，加密存档不会被误判
        assert!(!looks_like_plain_save("wzzMDoA35KLorAVqDRH9pu33HSgxXUu+Ex2Xb45l"));
        assert!(!looks_like_plain_save(""));
    }

    #[test]
    fn test_decode_plain_save_with_omitted_leading_zero() {
        let raw = "\u{feff}{\n\"Current Health_survival\":.0,\n\"Inventory_count_4_survival\":128\n}";
        let (data, encrypted) = decode_save_text(raw).unwrap();

        assert!(!encrypted, "明文存档不应被判定为加密");
        assert_eq!(data.len(), 2);
        assert_eq!(data["Current Health_survival"].as_f64(), Some(0.0));
        assert_eq!(data["Inventory_count_4_survival"].as_i64(), Some(128));
    }

    #[test]
    fn test_decode_encrypted_save_roundtrip() {
        let json = r#"{"Current Level":120,"Inventory_name_4_survival":"Iron Ore"}"#;
        let ciphertext = crypto::encrypt_save(json).unwrap();

        assert!(!looks_like_plain_save(&ciphertext));

        if ENCRYPTION_ENABLED {
            let (data, encrypted) = decode_save_text(&ciphertext).unwrap();
            assert!(encrypted, "加密存档应被识别为加密");
            assert_eq!(data["Current Level"].as_i64(), Some(120));
            assert_eq!(data["Inventory_name_4_survival"].as_str(), Some("Iron Ore"));
        } else {
            let err = decode_save_text(&ciphertext).unwrap_err();
            assert!(
                err.contains("禁用"),
                "禁用加解密期间应明确拒绝密文，实际错误: {}",
                err
            );
        }
    }

    #[test]
    fn test_prepare_save_json_forces_float_for_attributes() {
        let mut data = IndexMap::new();
        data.insert("Current Health_survival".to_string(), serde_json::json!(100));
        data.insert(
            "Inventory_count_4_survival".to_string(),
            serde_json::json!(128),
        );

        let (json, changed) = prepare_save_json(&data).unwrap();

        assert!(
            json.contains(r#""Current Health_survival":100.0"#),
            "属性必须写成浮点，实际输出: {}",
            json
        );
        assert!(
            json.contains(r#""Inventory_count_4_survival":128"#),
            "数量必须保持整数，实际输出: {}",
            json
        );
        assert!(changed >= 1);
    }

    #[test]
    fn test_plain_save_text_is_loadable() {
        // 明文导出的文本必须能被自动识别并原样读回
        let mut data = IndexMap::new();
        data.insert("Max Armor_creative".to_string(), serde_json::json!(0));
        data.insert("Current Level".to_string(), serde_json::json!(120));

        let (json, _) = prepare_save_json(&data).unwrap();
        let (loaded, encrypted) = decode_save_text(&json).unwrap();

        assert!(!encrypted);
        assert_eq!(loaded["Max Armor_creative"].as_f64(), Some(0.0));
        assert_eq!(loaded["Current Level"].as_i64(), Some(120));
    }

    #[test]
    fn test_ensure_chr_extension() {
        assert_eq!(ensure_chr_extension("save.chr"), "save.chr");
        assert_eq!(ensure_chr_extension("SAVE.CHR"), "SAVE.CHR");
        assert_eq!(ensure_chr_extension("backup.json"), "backup.chr");
        assert_eq!(ensure_chr_extension(" 新存档 "), "新存档.chr");
    }

    #[test]
    fn test_decode_rejects_garbage() {
        assert!(decode_save_text("not a save").is_err());
        assert!(decode_save_text("   ").is_err());
    }

    #[test]
    fn test_real_encrypted_sample_is_detected() {
        if !ENCRYPTION_ENABLED {
            // 加解密禁用期间跳过加密样本读取测试
            return;
        }

        // 用仓库里的真实加密存档做只读校验（目录/文件不存在时跳过）
        let mut sample = None;
        if let Ok(entries) = fs::read_dir(DUMPED_CHR_DIR) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().and_then(|s| s.to_str()) == Some("chr") {
                    sample = Some(path);
                    break;
                }
            }
        }

        let Some(path) = sample else { return };

        let raw = fs::read_to_string(&path).unwrap();
        let (data, encrypted) = decode_save_text(&raw).unwrap();

        assert!(encrypted, "真实加密存档 {:?} 应被识别为加密", path);
        assert!(!data.is_empty(), "解密结果不应为空");
    }

    #[test]
    fn test_end_to_end_plain_and_encrypted_save_files() {
        // 走真实的文件读写路径：验证保存行为与 ENCRYPTION_ENABLED 开关一致
        let dir = PathBuf::from(DUMPED_CHR_DIR);
        if fs::create_dir_all(&dir).is_err() {
            return;
        }

        let plain_name = "__e2e_plain_test.chr";
        let enc_name = "__e2e_enc_test.chr";
        let plain_path = dir.join(plain_name);
        let enc_path = dir.join(enc_name);

        let mut data = IndexMap::new();
        data.insert("Current Health_survival".to_string(), serde_json::json!(100));
        data.insert(
            "Inventory_name_4_survival".to_string(),
            serde_json::json!("Iron Ore"),
        );
        data.insert(
            "Inventory_count_4_survival".to_string(),
            serde_json::json!(64),
        );

        // --- 明文保存 ---
        tauri::async_runtime::block_on(encrypt_and_save(
            data.clone(),
            plain_name.to_string(),
            Some(false),
            None,
        ))
        .unwrap();

        let plain_raw = fs::read_to_string(&plain_path).unwrap();
        assert!(
            plain_raw.starts_with('{'),
            "明文存档应直接是 JSON，实际: {}",
            &plain_raw[..plain_raw.len().min(40)]
        );

        let plain_loaded =
            tauri::async_runtime::block_on(decrypt_save_file(plain_name.to_string())).unwrap();
        assert!(!plain_loaded.encrypted);
        assert_eq!(
            plain_loaded.data["Inventory_count_4_survival"].as_i64(),
            Some(64)
        );

        // --- 传入 Some(true) 保存 ---
        tauri::async_runtime::block_on(encrypt_and_save(
            data.clone(),
            enc_name.to_string(),
            Some(true),
            None,
        ))
        .unwrap();

        let enc_raw = fs::read_to_string(&enc_path).unwrap();
        if ENCRYPTION_ENABLED {
            assert!(!enc_raw.starts_with('{'), "加密存档不应是明文 JSON");
            assert!(
                enc_raw
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "+/=\r\n".contains(c)),
                "加密存档应为 Base64 文本"
            );

            let enc_loaded =
                tauri::async_runtime::block_on(decrypt_save_file(enc_name.to_string())).unwrap();
            assert!(enc_loaded.encrypted);
            assert_eq!(
                enc_loaded.data["Inventory_name_4_survival"].as_str(),
                Some("Iron Ore")
            );
        } else {
            assert!(
                enc_raw.starts_with('{'),
                "加解密禁用期间，即使传入 encrypt=true 也必须按明文 JSON 保存"
            );
        }

        // 清理临时存档
        fs::remove_file(&plain_path).ok();
        fs::remove_file(&enc_path).ok();
    }

    #[test]
    fn test_is_ignored_achievement_key() {
        assert!(is_ignored_achievement_key(
            "Achieve: Grand Giveaway daily caught up"
        ));
        assert!(is_ignored_achievement_key(
            "Achieve: Grand Giveaway daily caught up_survival"
        ));
        assert!(is_ignored_achievement_key(
            "Achieve: Loyal Breaker daily caught up"
        ));
        assert!(is_ignored_achievement_key(
            "Achieve: Loyal Breaker daily caught up_hardcore"
        ));
        // 真正的每日进度条目不应被过滤
        assert!(!is_ignored_achievement_key(
            "Achieve: Grand Giveaway daily_survival"
        ));
        assert!(!is_ignored_achievement_key(
            "Achieve: Loyal Breaker daily_survival"
        ));
    }

    #[test]
    fn test_collect_travel_achievements_is_data_driven() {
        // 即使成就顺序重排、ID 改变或新增距离成就，也应完全按数据库 requirement.type == "travel" 自动识别
        let mut save = IndexMap::new();
        save.insert("Distance Travelled In Vehicle_survival".to_string(), serde_json::json!(12000));
        save.insert("Distance Travelled Mounted_survival".to_string(), serde_json::json!(3000));
        save.insert("Distance Travelled_survival".to_string(), serde_json::json!(50000));

        let db_achievements = vec![
            serde_json::json!({
                "id": "Player_099",
                "title": "Future Space Driver",
                "title_cn": "未来太空司机",
                "requirement": {
                    "type": "travel",
                    "description": "驾驶载具移动 200000 米",
                    "description_en": "Vehicle 200000 meters",
                    "parameters": { "type": "Vehicle", "distance": "200000" }
                }
            }),
            serde_json::json!({
                "id": "Player_100",
                "title": "Mount Master",
                "title_cn": "骑乘大师",
                "requirement": {
                    "type": "travel",
                    "description": "骑乘移动 10000 米",
                    "description_en": "Mount 10000 meters",
                    "parameters": { "type": "Mount", "distance": "10000" }
                }
            }),
            serde_json::json!({
                "id": "Player_101",
                "title": "Walk Master",
                "title_cn": "步行大师",
                "requirement": {
                    "type": "travel",
                    "description": "步行 100000 米",
                    "description_en": "Walk 100000 meters",
                    "parameters": { "type": "Walk", "distance": "100000" }
                }
            }),
        ];

        let found = collect_travel_achievements(&save, &db_achievements, "_survival");
        assert_eq!(found.len(), 3);
        assert_eq!(found[0].title_en, "Future Space Driver");
        assert_eq!(found[0].key, "Distance Travelled In Vehicle_survival");
        assert_eq!(found[0].current_value, 12000);
        assert_eq!(found[0].max_value, 200000);
        assert!(!found[0].is_completed);

        assert_eq!(found[1].title_en, "Mount Master");
        assert_eq!(found[1].key, "Distance Travelled Mounted_survival");
        assert_eq!(found[1].max_value, 10000);

        assert_eq!(found[2].title_en, "Walk Master");
        assert_eq!(found[2].key, "Distance Travelled_survival");
        assert_eq!(found[2].max_value, 100000);
    }

    #[test]
    fn test_export_chr_files_between_dirs() {
        let base = std::env::temp_dir().join(format!(
            "bs_export_chr_test_{}",
            std::process::id()
        ));
        let src = base.join("Dumpedchr");
        let dst = base.join("Target");
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&src).unwrap();
        fs::create_dir_all(&dst).unwrap();

        fs::write(src.join("alpha.chr"), r#"{"a":1}"#).unwrap();
        fs::write(src.join("beta.CHR"), r#"{"b":2}"#).unwrap();
        fs::write(src.join("notes.txt"), "ignored").unwrap();

        // 首次导出：应只导出 2 个 .chr 文件，忽略 .txt
        let exported = export_chr_files_between_dirs(&src, &dst, false).unwrap();
        assert_eq!(exported, vec!["alpha.chr".to_string(), "beta.CHR".to_string()]);
        assert_eq!(fs::read_to_string(dst.join("alpha.chr")).unwrap(), r#"{"a":1}"#);
        assert_eq!(fs::read_to_string(dst.join("beta.CHR")).unwrap(), r#"{"b":2}"#);
        assert!(!dst.join("notes.txt").exists());

        // 同名冲突且 overwrite=false：应返回冲突错误且不改写原文件内容
        fs::write(src.join("alpha.chr"), r#"{"a":999}"#).unwrap();
        let err = export_chr_files_between_dirs(&src, &dst, false).unwrap_err();
        assert!(err.contains("已存在"), "冲突错误应包含提示，实际: {}", err);
        assert_eq!(fs::read_to_string(dst.join("alpha.chr")).unwrap(), r#"{"a":1}"#);

        // overwrite=true：应覆盖成功
        let overwritten = export_chr_files_between_dirs(&src, &dst, true).unwrap();
        assert_eq!(overwritten.len(), 2);
        assert_eq!(fs::read_to_string(dst.join("alpha.chr")).unwrap(), r#"{"a":999}"#);

        // 目标目录与源目录相同：应拒绝导出
        let same_err = export_chr_files_between_dirs(&src, &src, true).unwrap_err();
        assert!(same_err.contains("不能与存档缓存目录相同"));

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn test_export_single_chr_between_dirs() {
        let base = std::env::temp_dir().join(format!(
            "bs_export_single_chr_test_{}",
            std::process::id()
        ));
        let src = base.join("Dumpedchr");
        let dst = base.join("Target");
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&src).unwrap();
        fs::create_dir_all(&dst).unwrap();

        fs::write(src.join("alpha.chr"), r#"{"a":1}"#).unwrap();
        fs::write(src.join("beta.chr"), r#"{"b":2}"#).unwrap();

        // 仅导出指定的单个存档
        let exported = export_single_chr_between_dirs(&src, "alpha.chr", &dst, false).unwrap();
        assert_eq!(exported, "alpha.chr");
        assert_eq!(fs::read_to_string(dst.join("alpha.chr")).unwrap(), r#"{"a":1}"#);
        assert!(!dst.join("beta.chr").exists());

        // 同名冲突且 overwrite=false 时拒绝覆盖
        fs::write(src.join("alpha.chr"), r#"{"a":42}"#).unwrap();
        let conflict = export_single_chr_between_dirs(&src, "alpha.chr", &dst, false).unwrap_err();
        assert!(conflict.contains("已存在"));
        assert_eq!(fs::read_to_string(dst.join("alpha.chr")).unwrap(), r#"{"a":1}"#);

        // overwrite=true 时成功覆盖
        export_single_chr_between_dirs(&src, "alpha.chr", &dst, true).unwrap();
        assert_eq!(fs::read_to_string(dst.join("alpha.chr")).unwrap(), r#"{"a":42}"#);

        // 拒绝非法文件名与同目录导出
        assert!(export_single_chr_between_dirs(&src, "../alpha.chr", &dst, true).is_err());
        assert!(export_single_chr_between_dirs(&src, "alpha.chr", &src, true).is_err());
        assert!(export_single_chr_between_dirs(&src, "missing.chr", &dst, true).is_err());

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn test_native_save_order_is_never_reordered() {
        // 验证即使前端传入的 data 已被 BTreeMap 按字典序打乱，保存后仍严格维持原文件条目顺序
        let dir = PathBuf::from(DUMPED_CHR_DIR);
        if fs::create_dir_all(&dir).is_err() {
            return;
        }

        let name = "__e2e_native_order_test.chr";
        let path = dir.join(name);

        // 故意构造非字典序的原生存档
        let native_json = "{\n\"Z_LastFirst\":1,\n\"A_Middle\":2,\n\"M_Tail\":3\n}";
        fs::write(&path, native_json).unwrap();

        // 模拟经 Tauri IPC BTreeMap 字典序打乱后的输入，并修改值、新增 2 个键
        let mut scrambled = IndexMap::new();
        scrambled.insert("A_Middle".to_string(), serde_json::json!(20));
        scrambled.insert("B_NewSecond".to_string(), serde_json::json!(99));
        scrambled.insert("M_Tail".to_string(), serde_json::json!(3));
        scrambled.insert("Z_LastFirst".to_string(), serde_json::json!(1));
        scrambled.insert("Z_NewFirst".to_string(), serde_json::json!(88));

        let client_order = vec![
            "Z_LastFirst".to_string(),
            "A_Middle".to_string(),
            "M_Tail".to_string(),
            "Z_NewFirst".to_string(),
            "B_NewSecond".to_string(),
        ];

        tauri::async_runtime::block_on(encrypt_and_save(
            scrambled,
            name.to_string(),
            Some(false),
            Some(client_order),
        ))
        .unwrap();

        let saved_raw = fs::read_to_string(&path).unwrap();
        assert_eq!(
            saved_raw,
            "{\n\"Z_LastFirst\":1,\n\"A_Middle\":20,\n\"M_Tail\":3,\n\"Z_NewFirst\":88,\n\"B_NewSecond\":99\n}",
            "保存后的 .chr 必须按原顺序逐条换行输出，且冒号后无空格、行首无缩进"
        );
        let (reloaded, _) = decode_save_text(&saved_raw).unwrap();
        let keys: Vec<&str> = reloaded.keys().map(|s| s.as_str()).collect();

        assert_eq!(
            keys,
            vec!["Z_LastFirst", "A_Middle", "M_Tail", "Z_NewFirst", "B_NewSecond"],
            "已有条目必须严格保持原文件顺序，新增条目按前端顺序追加在末尾"
        );
        assert_eq!(reloaded["A_Middle"].as_i64(), Some(20));

        fs::remove_file(&path).ok();
    }
}

/// 将值转换为浮点数（如果需要）
fn ensure_float_value(value: serde_json::Value) -> serde_json::Value {
    match value {
        serde_json::Value::Number(n) => {
            // 如果已经是浮点数，保持不变
            if n.is_f64() {
                serde_json::Value::Number(n)
            } else if let Some(i) = n.as_i64() {
                // 整数转为浮点数
                serde_json::json!(i as f64)
            } else if let Some(u) = n.as_u64() {
                // 无符号整数转为浮点数
                serde_json::json!(u as f64)
            } else {
                // 其他情况保持不变
                serde_json::Value::Number(n)
            }
        }
        // 非数字类型保持不变
        _ => value,
    }
}

/// 规范化存档数据（属性强制浮点）并序列化为逐条换行的紧凑 JSON
///
/// 输出格式与原生存档一致：每个条目占一行，行首无缩进，冒号后无空格（`{\n"k":v,\n...\n}`）。
/// 返回 `(json, 被转换的条目数)`，供 `.chr` 保存与 `.json` 导出共用，保证格式一致。
fn prepare_save_json(
    data: &IndexMap<String, serde_json::Value>,
) -> Result<(String, usize), String> {
    let mut fixed_data = data.clone();
    let mut fixed_count = 0;

    // 修复特定条目的值类型（整数 → 浮点数）
    for (key, value) in fixed_data.iter_mut() {
        if should_force_float(key) {
            let original_value = value.clone();
            *value = ensure_float_value(value.clone());

            if original_value != *value {
                println!("  [类型转换] {} : {:?} → {:?}", key, original_value, value);
                fixed_count += 1;
            }
        }
    }

    // 逐条构建 JSON 行，保持 IndexMap 顺序并确保每个条目独立换行
    let total_keys = fixed_data.len();
    let mut lines = Vec::with_capacity(total_keys + 2);
    lines.push("{".to_string());

    for (index, (key, value)) in fixed_data.iter().enumerate() {
        let key_str = serde_json::to_string(key)
            .map_err(|e| format!("序列化键名失败: {}", e))?;
        let mut value_str = serde_json::to_string(value)
            .map_err(|e| format!("序列化值失败: {}", e))?;

        // 双重保险：强制浮点数的属性在字符串层面也确保带有小数点
        if should_force_float(key) && value.is_number()
            && !value_str.contains('.')
            && !value_str.contains('e')
            && !value_str.contains('E')
        {
            value_str = format!("{}.0", value_str);
            println!("  [字符串修复] {} : 添加 .0 后缀", key);
        }

        if index + 1 < total_keys {
            lines.push(format!("{}:{},", key_str, value_str));
        } else {
            lines.push(format!("{}:{}", key_str, value_str));
        }
    }

    lines.push("}".to_string());
    let json_str = lines.join("\n");

    Ok((json_str, fixed_count))
}

/// 确保文件名以 .chr 结尾（导出的存档必须是 .chr）
fn ensure_chr_extension(filename: &str) -> String {
    let name = filename.trim();

    if name.to_ascii_lowercase().ends_with(".chr") {
        name.to_string()
    } else if name.to_ascii_lowercase().ends_with(".json") {
        format!("{}.chr", &name[..name.len() - ".json".len()])
    } else {
        format!("{}.chr", name)
    }
}

/// 从原存档文件恢复原生条目顺序，避免 Tauri IPC 的 `serde_json::Value`（默认 BTreeMap）
/// 将存档条目按字典序重排。
///
/// 排序优先级（绝不按字典序重排）：
/// 1. 磁盘上原存档文件的原生键序（所有已存在条目严格留在原位置）；
/// 2. 前端传入的 `key_order`（JSON 数组不会被 BTreeMap 排序，用于保持新增键的顺序）；
/// 3. `data` 中剩余键按当前顺序兜底追加。
fn restore_native_key_order(
    data: IndexMap<String, serde_json::Value>,
    original_file_path: Option<&Path>,
    client_key_order: Option<&[String]>,
) -> IndexMap<String, serde_json::Value> {
    let mut remaining = data;
    let mut ordered = IndexMap::with_capacity(remaining.len());

    // 1. 严格按磁盘上原存档文件的原生条目顺序还原已有键
    if let Some(path) = original_file_path {
        if let Ok(raw) = fs::read_to_string(path) {
            if let Ok((native_map, _)) = decode_save_text(&raw) {
                for native_key in native_map.keys() {
                    if let Some((k, v)) = remaining.shift_remove_entry(native_key) {
                        ordered.insert(k, v);
                    }
                }
            }
        }
    }

    // 2. 新增键按前端传入的原始顺序追加在末尾
    if let Some(order) = client_key_order {
        for key in order {
            if let Some((k, v)) = remaining.shift_remove_entry(key) {
                ordered.insert(k, v);
            }
        }
    }

    // 3. 兜底追加剩余键
    for (k, v) in remaining {
        ordered.insert(k, v);
    }

    ordered
}

/// 保存存档文件
///
/// 当 `ENCRYPTION_ENABLED` 为 `false` 时，忽略 `encrypt` 参数并始终写入明文 JSON；
/// 当重新启用加密后，`encrypt` 为 `true`（缺省）时写入 Base64 密文，为 `false` 时写入明文 JSON。
/// 两种格式的文件后缀都是 `.chr`。
#[tauri::command]
pub async fn encrypt_and_save(
    data: IndexMap<String, serde_json::Value>,
    filename: String,
    encrypt: Option<bool>,
    key_order: Option<Vec<String>>,
) -> Result<(), String> {
    let encrypt = if ENCRYPTION_ENABLED {
        encrypt.unwrap_or(true)
    } else {
        false
    };

    // 导出的文件后缀必须是 .chr
    let filename = ensure_chr_extension(&filename);
    let file_path = PathBuf::from(DUMPED_CHR_DIR).join(&filename);

    // 禁用条目重排：按原存档文件的原生顺序还原条目位置
    let ordered_data = restore_native_key_order(data, Some(&file_path), key_order.as_deref());

    println!("\n╔════════════════════════════════════════════════════════╗");
    println!("║         存档保存 - 数据类型修复                        ║");
    println!("╚════════════════════════════════════════════════════════╝");

    let (json_str, fixed_count) = prepare_save_json(&ordered_data)?;
    println!("✓ 修复了 {} 个条目的值类型", fixed_count);
    println!("✓ JSON 序列化完成，长度: {} bytes", json_str.len());

    let content = if encrypt {
        let ciphertext = crypto::encrypt_save(&json_str)?;
        println!("✓ 加密完成，密文长度: {} bytes", ciphertext.len());
        ciphertext
    } else {
        println!("✓ 未加密，按明文 JSON 保存");
        json_str
    };

    fs::write(&file_path, content).map_err(|e| format!("写入文件失败: {}", e))?;

    println!(
        "✓ 成功保存到: {:?}（{}）",
        file_path,
        if encrypt { "加密" } else { "明文" }
    );
    println!("════════════════════════════════════════════════════════\n");

    Ok(())
}

/// 检查每日任务完成数量
#[tauri::command]
pub async fn check_daily_quest_count(
    data: IndexMap<String, serde_json::Value>,
    suffix: String,
) -> Result<i32, String> {
    let mut total_completed = 0;

    // 统计所有 "Quest Complete: **_{suffix}" 的值
    for (key, value) in data.iter() {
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
    let target_folder = PathBuf::from(DUMPED_CHR_DIR);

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
    let target_folder = PathBuf::from(DUMPED_CHR_DIR);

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

/// 校验导出源目录与目标目录是否有效且不指向同一目录
fn validate_export_dirs(source_dir: &Path, target_dir: &Path) -> Result<(), String> {
    if !source_dir.exists() || !source_dir.is_dir() {
        return Err(format!(
            "存档缓存目录 {} 不存在，请先导入存档",
            DUMPED_CHR_DIR
        ));
    }

    if !target_dir.exists() || !target_dir.is_dir() {
        return Err(format!(
            "目标文件夹不存在或无效: {}",
            target_dir.to_string_lossy()
        ));
    }

    if let (Ok(src_canon), Ok(dst_canon)) = (fs::canonicalize(source_dir), fs::canonicalize(target_dir)) {
        if src_canon == dst_canon {
            return Err("目标文件夹不能与存档缓存目录相同".to_string());
        }
    }

    Ok(())
}

/// 将源目录中的单个 .chr 存档文件复制到目标文件夹（支持冲突检测与覆盖控制）
fn export_single_chr_between_dirs(
    source_dir: &Path,
    filename: &str,
    target_dir: &Path,
    overwrite: bool,
) -> Result<String, String> {
    validate_export_dirs(source_dir, target_dir)?;

    let clean_name = filename.trim();
    let is_plain_filename = Path::new(clean_name)
        .file_name()
        .and_then(|s| s.to_str())
        .map(|s| s == clean_name)
        .unwrap_or(false);
    let is_chr = Path::new(clean_name)
        .extension()
        .and_then(|s| s.to_str())
        .map(|ext| ext.eq_ignore_ascii_case("chr"))
        .unwrap_or(false);

    if !is_plain_filename || !is_chr {
        return Err(format!("无效的存档文件名: {}", filename));
    }

    let source_path = source_dir.join(clean_name);
    if !source_path.exists() || !source_path.is_file() {
        return Err(format!("存档 '{}' 不存在于 {} 目录中", clean_name, DUMPED_CHR_DIR));
    }

    let target_path = target_dir.join(clean_name);
    if target_path.exists() && !overwrite {
        return Err(format!("目标文件夹中已存在同名存档: {}", clean_name));
    }

    fs::copy(&source_path, &target_path)
        .map_err(|e| format!("导出存档 '{}' 失败: {}", clean_name, e))?;

    Ok(clean_name.to_string())
}

/// 将源目录内所有 .chr 文件批量复制到目标文件夹（支持冲突检测与覆盖控制）
fn export_chr_files_between_dirs(
    source_dir: &Path,
    target_dir: &Path,
    overwrite: bool,
) -> Result<Vec<String>, String> {
    validate_export_dirs(source_dir, target_dir)?;

    let mut chr_entries: Vec<(PathBuf, String)> = Vec::new();
    let entries = fs::read_dir(source_dir)
        .map_err(|e| format!("读取存档缓存目录失败: {}", e))?;

    for entry in entries {
        let entry = entry.map_err(|e| format!("读取文件条目失败: {}", e))?;
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let is_chr = path
            .extension()
            .and_then(|s| s.to_str())
            .map(|ext| ext.eq_ignore_ascii_case("chr"))
            .unwrap_or(false);
        if !is_chr {
            continue;
        }
        if let Some(filename) = path.file_name().and_then(|s| s.to_str()).map(str::to_string) {
            chr_entries.push((path, filename));
        }
    }

    if chr_entries.is_empty() {
        return Err(format!(
            "{} 目录中没有可导出的 .chr 存档文件",
            DUMPED_CHR_DIR
        ));
    }

    // 固定按文件名排序，保证提示信息与返回值稳定
    chr_entries.sort_by(|a, b| a.1.cmp(&b.1));

    // 先检查全部冲突，避免部分覆盖后才失败
    if !overwrite {
        let conflicts: Vec<&str> = chr_entries
            .iter()
            .filter(|(_, name)| target_dir.join(name).exists())
            .map(|(_, name)| name.as_str())
            .collect();

        if !conflicts.is_empty() {
            return Err(format!(
                "目标文件夹中已存在同名存档: {}",
                conflicts.join(", ")
            ));
        }
    }

    let mut exported_files = Vec::with_capacity(chr_entries.len());
    for (src_path, filename) in chr_entries {
        let dst_path = target_dir.join(&filename);
        fs::copy(&src_path, &dst_path)
            .map_err(|e| format!("导出存档 '{}' 失败: {}", filename, e))?;
        exported_files.push(filename);
    }

    Ok(exported_files)
}

/// 单独导出 Dumpedchr 目录中的指定 .chr 存档文件到用户选择的文件夹
#[tauri::command]
pub async fn export_single_save_to_folder(
    filename: String,
    target_folder: String,
    overwrite: bool,
) -> Result<String, String> {
    println!(
        "export_single_save_to_folder 调用: filename={}, target_folder={}, overwrite={}",
        filename, target_folder, overwrite
    );
    export_single_chr_between_dirs(
        Path::new(DUMPED_CHR_DIR),
        &filename,
        Path::new(&target_folder),
        overwrite,
    )
}

/// 批量导出 Dumpedchr 目录中的所有 .chr 存档文件到用户指定的目标文件夹
#[tauri::command]
pub async fn export_saves_to_folder(
    target_folder: String,
    overwrite: bool,
) -> Result<Vec<String>, String> {
    println!(
        "export_saves_to_folder 调用: target_folder={}, overwrite={}",
        target_folder, overwrite
    );
    export_chr_files_between_dirs(Path::new(DUMPED_CHR_DIR), Path::new(&target_folder), overwrite)
}

/// 成就条目结构
#[derive(Debug, Serialize, Deserialize)]
pub struct Achievement {
    pub key: String,            // 存档中的键名，如 "Achieve: Grand Giveaway daily_hardcore"
    pub title: String,          // 成就的中文标题
    pub title_en: String,       // 成就的英文标题（来自数据库 title）
    pub description: String,    // 成就条件中文描述（来自数据库 requirement.description）
    pub description_en: String, // 成就条件英文描述（来自数据库 requirement.description_en）
    pub type_name: String,      // 成就类型（如 "breakblock"、"collect"、"dailygift"）
    pub current_value: i64,     // 当前进度值
    pub max_value: i64,         // 最大值（目标值）
    pub is_completed: bool,     // 是否已完成（禁止编辑）
}

/// 判断成就键是否应禁用读取（如每日礼物的 `daily caught up` 标记项，修改无实际效果）
fn is_ignored_achievement_key(key: &str) -> bool {
    key.starts_with("Achieve: Grand Giveaway daily caught up")
        || key.starts_with("Achieve: Loyal Breaker daily caught up")
}

/// 将成就数据库中的 travel 子类型映射为存档内对应的距离统计键前缀
fn travel_type_to_distance_key_base(travel_type: &str) -> Option<&'static str> {
    match travel_type {
        "Vehicle" => Some("Distance Travelled In Vehicle"),
        "Mount" => Some("Distance Travelled Mounted"),
        "Walk" => Some("Distance Travelled"),
        _ => None,
    }
}

/// 根据成就数据库动态识别距离类成就（不硬编码 Player_006/007/008 等顺序编号，自动兼容游戏更新新增或重排成就）
fn collect_travel_achievements(
    data: &IndexMap<String, serde_json::Value>,
    achievements_array: &[serde_json::Value],
    suffix: &str,
) -> Vec<Achievement> {
    let mut result = Vec::new();

    for def in achievements_array {
        if def["requirement"]["type"].as_str() != Some("travel") {
            continue;
        }

        let Some(travel_type) = def["requirement"]["parameters"]["type"].as_str() else {
            continue;
        };
        let Some(distance_key_base) = travel_type_to_distance_key_base(travel_type) else {
            continue;
        };

        let distance_key = if suffix.is_empty() {
            distance_key_base.to_string()
        } else {
            format!("{}{}", distance_key_base, suffix)
        };

        let Some(current_distance) = data.get(&distance_key).and_then(|v| v.as_i64()) else {
            continue;
        };

        let title_cn = def["title_cn"]
            .as_str()
            .or_else(|| def["title"].as_str())
            .unwrap_or("")
            .to_string();
        let title_en = def["title"].as_str().unwrap_or("").to_string();
        let description = def["requirement"]["description"]
            .as_str()
            .or_else(|| def["requirement"]["description_en"].as_str())
            .unwrap_or("")
            .to_string();
        let description_en = def["requirement"]["description_en"]
            .as_str()
            .unwrap_or("")
            .to_string();
        let max_distance = def["requirement"]["parameters"]["distance"]
            .as_str()
            .and_then(|s| s.parse::<i64>().ok())
            .unwrap_or(1);

        result.push(Achievement {
            key: distance_key,
            title: title_cn,
            title_en,
            description,
            description_en,
            type_name: "travel".to_string(),
            current_value: current_distance,
            max_value: max_distance,
            is_completed: current_distance >= max_distance,
        });
    }

    result
}

/// 导出存档 JSON 到 Dumpedjson 目录
/// 保持原生存档条目顺序（禁止重排），每个条目一行，冒号后无空格，行首无缩进
#[tauri::command]
pub async fn export_decrypted_json(
    data: IndexMap<String, serde_json::Value>,
    filename: String,
    key_order: Option<Vec<String>>,
) -> Result<String, String> {
    println!("\n╔════════════════════════════════════════════════════════╗");
    println!("║         导出存档 JSON - 数据类型修复                   ║");
    println!("╚════════════════════════════════════════════════════════╝");
    println!("导出文件: {}", filename);

    // 锚定原 .chr 文件的原生条目顺序，避免经 Tauri IPC 后被字典序重排
    let source_chr_path = PathBuf::from(DUMPED_CHR_DIR).join(ensure_chr_extension(&filename));
    let ordered_data = restore_native_key_order(data, Some(&source_chr_path), key_order.as_deref());

    // 目标路径（替换扩展名为.json）
    let output_filename = if filename.ends_with(".chr") {
        filename.replace(".chr", ".json")
    } else {
        format!("{}.json", filename)
    };

    let target_folder = PathBuf::from(DUMPED_JSON_DIR);

    // 确保目标文件夹存在
    if !target_folder.exists() {
        fs::create_dir_all(&target_folder)
            .map_err(|e| format!("创建 {} 文件夹失败: {}", DUMPED_JSON_DIR, e))?;
    }

    let target_path = target_folder.join(&output_filename);

    // 复用统一序列化逻辑：属性强制浮点、保持原生顺序、逐条换行
    let (content, fixed_count) = prepare_save_json(&ordered_data)?;
    println!("✓ 修复了 {} 个条目的值类型", fixed_count);

    // 使用二进制模式写入，避免平台相关的换行符转换
    fs::write(&target_path, content.as_bytes())
        .map_err(|e| format!("写入文件失败: {}", e))?;

    println!("✓ 成功导出到: {:?}", target_path);
    println!("════════════════════════════════════════════════════════\n");

    Ok(target_path.to_string_lossy().to_string())
}

/// 加载可编辑的成就
#[tauri::command]
pub async fn load_editable_achievements(
    app_handle: tauri::AppHandle,
    data: IndexMap<String, serde_json::Value>,
    suffix: String,
) -> Result<Vec<Achievement>, String> {
    println!("\n╔════════════════════════════════════════════════════════╗");
    println!("║         成就加载系统 - 调试日志                       ║");
    println!("╚════════════════════════════════════════════════════════╝");
    println!("当前难度后缀: '{}'", suffix);

    // 创造模式游戏内无成就系统，直接返回空列表
    if suffix == "_creative" {
        return Ok(Vec::new());
    }

    println!("存档数据包含 {} 个键", data.len());

    // 预扫描：列出所有成就条目
    let achievement_keys: Vec<&String> = data.keys()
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
    // 使用 Tauri 资源路径解析器（开发和生产环境统一）
    use tauri::Manager;
    let database_path = app_handle
        .path()
        .resolve("database/achievements_database.json", tauri::path::BaseDirectory::Resource)
        .map_err(|e| format!("解析资源路径失败: {}", e))?;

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
    for (key, value) in data.iter() {
        // 禁用读取无实际效果的每日礼物 caught up 标记条目
        if is_ignored_achievement_key(key) {
            continue;
        }

        // 匹配当前难度的成就
        let is_match = if suffix.is_empty() {
            // 故事模式：只匹配不包含任何难度后缀的成就
            // 但必须包含类型关键词（daily/break/kill/collector/breakblock 等）
            // 排除纯标题的条目（如 "Achieve: Title"，这只是成就名不是数据）
            key.starts_with("Achieve: ")
                && !key.contains("_survival")
                && !key.contains("_hardcore")
                && !key.contains("_creative")
                && (
                    // 包含类型关键词
                    key.contains(" daily")
                    || key.contains(" break ")
                    || key.contains(" kill ")
                    || key.contains(" collector")
                    || key.contains(" breakblock")
                    || key.contains(" craft")
                    || key.contains(" collect")
                    // 或者是完成标记（简单格式，只有标题+值1）
                    || (value.as_i64() == Some(1) && !key[8..].contains(' '))  // "Achieve: " 后面没有空格
                )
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
                    // 获取中英文标题与条件描述
                    let title_cn = def["title_cn"].as_str()
                        .or_else(|| def["title"].as_str())
                        .unwrap_or("")
                        .to_string();

                    let def_title_en = def["title"].as_str()
                        .unwrap_or(title_en)
                        .to_string();

                    let description = def["requirement"]["description"].as_str()
                        .or_else(|| def["requirement"]["description_en"].as_str())
                        .unwrap_or("")
                        .to_string();

                    let description_en = def["requirement"]["description_en"].as_str()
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
                        title_en: def_title_en,
                        description,
                        description_en,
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

    // 根据成就数据库动态检测距离成就（无需硬编码成就 ID，自动兼容新增/重排）
    let travel_list = collect_travel_achievements(&data, achievements_array, &suffix);
    println!("动态匹配到距离类成就: {} 个", travel_list.len());
    achievements.extend(travel_list);

    println!("\n========================================");
    println!("最终成就统计:");
    println!("  - 总计返回: {} 个（含距离成就）", achievements.len());
    println!("========================================\n");

    Ok(achievements)
}
