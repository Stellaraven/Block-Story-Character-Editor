// 直接测试解密函数的键顺序
use blockstory_character_editor_lib::crypto;
use indexmap::IndexMap;
use std::fs;
use serde_json;

fn main() {
    println!("=== 测试 IndexMap 键顺序保持 ===\n");

    // 读取加密文件
    let file_path = "EncryptedFile/test_for_item.chr";
    println!("正在解密文件: {}", file_path);

    let encrypted_content = fs::read_to_string(file_path).expect("读取文件失败");

    // 解密
    let decrypted_json = crypto::decrypt_save(&encrypted_content).expect("解密失败");

    println!("解密后原始字符串前 500 字符:");
    println!("{}", &decrypted_json.chars().take(500).collect::<String>());
    println!("\n{}\n", "=".repeat(80));

    // 修复浮点数格式（使用 regex,与 commands.rs 一致）
    use regex::Regex;
    let re_positive = Regex::new(r":\.(\d)").unwrap();
    let fixed_positive = re_positive.replace_all(&decrypted_json, ":0.$1");
    let re_negative = Regex::new(r":-\.(\d)").unwrap();
    let fixed_json = re_negative.replace_all(&fixed_positive, ":-0.$1").to_string();

    // 解析为 IndexMap
    let data: IndexMap<String, serde_json::Value> = serde_json::from_str(&fixed_json).expect("JSON 解析失败");

    println!("成功解析 JSON，共 {} 个键\n", data.len());
    println!("前 10 个键:");

    for (i, key) in data.keys().take(10).enumerate() {
        println!("  {}. {}", i + 1, key);
    }

    // 验证顺序是否与 Python 版本一致
    let expected_first_keys = vec![
        "Skill Points_creative",
        "Purchased Skill Points_creative",
        "InventoryUpdate_creative",
    ];

    let actual_first_keys: Vec<_> = data.keys().take(3).map(|s| s.as_str()).collect();

    if actual_first_keys == expected_first_keys {
        println!("\n✓ 顺序验证成功! 与 Python 版本一致");
    } else {
        println!("\n✗ 顺序验证失败!");
        println!("期望: {:?}", expected_first_keys);
        println!("实际: {:?}", actual_first_keys);
    }
}
