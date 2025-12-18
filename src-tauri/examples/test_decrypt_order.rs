// 临时测试程序：解密存档并输出前10个键
use std::fs;
use indexmap::IndexMap;
use serde_json;

fn main() {
    // 读取和解密 test_for_item.chr
    let file_path = "EncryptedFile/test_for_item.chr";
    println!("正在读取文件: {}", file_path);

    let encrypted_content = fs::read_to_string(file_path).expect("读取文件失败");
    println!("文件内容长度: {} bytes", encrypted_content.len());

    // 这里需要调用实际的解密函数
    // 由于这是测试程序，我们需要手动链接 crypto 模块
    println!("\n请注意: 这个测试程序需要在实际的 Tauri 应用中运行才能使用解密功能");
    println!("建议使用 export_decrypted_json 命令导出JSON后检查顺序");
}
