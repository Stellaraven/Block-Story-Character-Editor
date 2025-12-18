// 测试存档保存时的浮点数修复功能
// 注意：由于 commands 模块是私有的，我们无法直接测试
// 但我们可以通过单元测试（在 commands.rs 内部）来验证功能

#[test]
fn test_json_number_representation() {
    // 验证 serde_json 如何表示整数和浮点数
    let int_val = serde_json::json!(100);
    let float_val = serde_json::json!(100.0);

    println!("整数表示: {:?}", int_val);
    println!("浮点数表示: {:?}", float_val);

    // 验证转换逻辑
    let int_as_float = if let Some(i) = int_val.as_i64() {
        serde_json::json!(i as f64)
    } else {
        int_val
    };

    println!("转换后: {:?}", int_as_float);
    assert_eq!(int_as_float, serde_json::json!(100.0));
}
