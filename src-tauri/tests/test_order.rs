// 测试 IndexMap 是否保持插入顺序
use indexmap::IndexMap;
use serde_json;

#[test]
fn test_indexmap_order_preservation() {
    // 创建一个测试 JSON 字符串
    let json_str = r#"{"AAA":1,"ZZZ":2,"BBB":3,"YYY":4,"CCC":5}"#;

    // 解析为 IndexMap
    let map: IndexMap<String, serde_json::Value> = serde_json::from_str(json_str).unwrap();

    // 验证顺序
    let keys: Vec<&String> = map.keys().collect();
    assert_eq!(keys, vec!["AAA", "ZZZ", "BBB", "YYY", "CCC"]);

    // 重新序列化
    let serialized = serde_json::to_string(&map).unwrap();
    assert_eq!(serialized, json_str);

    println!("✓ IndexMap 保持了插入顺序!");
}
