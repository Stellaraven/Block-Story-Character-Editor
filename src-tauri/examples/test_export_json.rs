// 测试导出 JSON 功能是否保持顺序
use blockstory_character_editor_lib::crypto;
use indexmap::IndexMap;
use std::fs;
use serde_json;
use regex::Regex;

fn main() {
    println!("=== 测试导出 JSON 保持顺序 ===\n");

    // 1. 读取并解密
    let file_path = "EncryptedFile/Stellaraven.chr";
    println!("正在解密文件: {}", file_path);

    let encrypted_content = fs::read_to_string(file_path).expect("读取文件失败");
    let decrypted_json = crypto::decrypt_save(&encrypted_content).expect("解密失败");

    // 2. 修复浮点数格式
    let re_positive = Regex::new(r":\.(\d)").unwrap();
    let fixed_positive = re_positive.replace_all(&decrypted_json, ":0.$1");
    let re_negative = Regex::new(r":-\.(\d)").unwrap();
    let fixed_json = re_negative.replace_all(&fixed_positive, ":-0.$1").to_string();

    // 3. 解析为 IndexMap
    let data: IndexMap<String, serde_json::Value> = serde_json::from_str(&fixed_json).expect("JSON 解析失败");
    println!("成功解析 JSON，共 {} 个键\n", data.len());

    // 4. 手动构建 JSON 字符串以保持键的顺序
    let mut lines = Vec::new();
    lines.push("{".to_string());

    let total_keys = data.len();
    for (index, (key, value)) in data.iter().enumerate() {
        let value_str = serde_json::to_string(value).expect("序列化值失败");
        let line = if index < total_keys - 1 {
            format!("\"{}\":{},", key, value_str)
        } else {
            format!("\"{}\":{}", key, value_str)
        };
        lines.push(line);
    }

    lines.push("}".to_string());

    // 5. 写入文件（使用 Windows 换行符）
    let output_path = "DecryptedFile/Stellaraven.json";
    let content = lines.join("\r\n");
    fs::write(output_path, &content).expect("写入文件失败");

    println!("成功导出到: {}\n", output_path);

    // 6. 验证顺序：读取导出的文件并检查前10个键
    let exported_content = fs::read_to_string(output_path).expect("读取导出文件失败");
    let exported_data: IndexMap<String, serde_json::Value> = serde_json::from_str(&exported_content).expect("解析导出文件失败");

    println!("导出文件的前 10 个键:");
    for (i, key) in exported_data.keys().take(10).enumerate() {
        println!("  {}. {}", i + 1, key);
    }

    // 7. 验证顺序是否一致
    let original_keys: Vec<_> = data.keys().collect();
    let exported_keys: Vec<_> = exported_data.keys().collect();

    if original_keys == exported_keys {
        println!("\n✓ 导出文件的键顺序与原始顺序完全一致!");
    } else {
        println!("\n✗ 顺序不一致!");
    }
}
