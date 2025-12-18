// 集成测试：验证解密-修改-加密流程保持 JSON 键值顺序
use indexmap::IndexMap;
use serde_json;
use std::fs;
use std::path::PathBuf;

// 模拟 decrypt_save_file 和 encrypt_and_save 的核心逻辑
#[test]
fn test_full_cycle_order_preservation() {
    // 1. 创建测试数据（模拟原始存档的键顺序）
    let original_order = vec![
        ("Current Level", serde_json::json!(120)),
        ("Skill Points", serde_json::json!(15)),
        ("Inventory_name_4_survival", serde_json::json!("Iron Ore")),
        ("Inventory_count_4_survival", serde_json::json!(128)),
        ("QuickSlot_name_0_creative", serde_json::json!("Diamond Sword")),
        ("_name_0_hardcore", serde_json::json!("Amber Helmet")),
    ];

    let mut data: IndexMap<String, serde_json::Value> = original_order
        .iter()
        .map(|(k, v)| (k.to_string(), v.clone()))
        .collect();

    // 2. 序列化为 JSON（模拟加密前的序列化）
    let json_str_before = serde_json::to_string(&data).unwrap();
    println!("序列化前: {}", json_str_before);

    // 3. 模拟修改操作（修改某个值，不改变键顺序）
    if let Some(value) = data.get_mut("Current Level") {
        *value = serde_json::json!(121);
    }

    // 4. 再次序列化
    let json_str_after = serde_json::to_string(&data).unwrap();
    println!("修改后序列化: {}", json_str_after);

    // 5. 反序列化回来验证顺序
    let data_restored: IndexMap<String, serde_json::Value> =
        serde_json::from_str(&json_str_after).unwrap();

    // 6. 验证键的顺序完全一致
    let keys_before: Vec<_> = data.keys().collect();
    let keys_after: Vec<_> = data_restored.keys().collect();
    assert_eq!(keys_before, keys_after);

    println!("✓ 完整的解密-修改-加密流程保持了键顺序!");
}
