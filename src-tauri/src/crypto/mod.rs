// 加密解密模块
use aes::Aes256;
use cbc::{Decryptor, Encryptor};
use cbc::cipher::{BlockDecryptMut, BlockEncryptMut, KeyIvInit};
use base64::{Engine as _, engine::general_purpose};

type Aes256CbcEnc = Encryptor<Aes256>;
type Aes256CbcDec = Decryptor<Aes256>;

// 从 Python crypto_tool.py 提取的密钥和 IV
// 这些值必须与游戏使用的完全一致！
const KEY: [u8; 32] = [
    0xA1, 0xB2, 0xC3, 0xD4, 0xE5, 0xF6, 0x17, 0x28,
    0x39, 0x4A, 0x5B, 0x6C, 0x7D, 0x8E, 0x9F, 0x10,
    0x21, 0x32, 0x43, 0x54, 0x65, 0x76, 0x87, 0x98,
    0xA9, 0xBA, 0xCB, 0xDC, 0xED, 0xFE, 0x0F, 0x1E,
];

const IV: [u8; 16] = [
    0x1A, 0x2B, 0x3C, 0x4D, 0x5E, 0x6F, 0x70, 0x81,
    0x92, 0xA3, 0xB4, 0xC5, 0xD6, 0xE7, 0xF8, 0x09,
];

/// 解密 Base64 编码的密文
pub fn decrypt_save(ciphertext_base64: &str) -> Result<String, String> {
    // 1. Base64 解码
    let ciphertext = general_purpose::STANDARD
        .decode(ciphertext_base64.trim())
        .map_err(|e| format!("Base64 解码失败: {}", e))?;

    // 2. AES-256-CBC 解密
    let mut buffer = ciphertext.clone();

    let decryptor = Aes256CbcDec::new(&KEY.into(), &IV.into());
    let plaintext = decryptor
        .decrypt_padded_mut::<cbc::cipher::block_padding::Pkcs7>(&mut buffer)
        .map_err(|e| format!("解密失败: {:?}", e))?;

    // 3. UTF-8 解码
    String::from_utf8(plaintext.to_vec())
        .map_err(|e| format!("UTF-8 解码失败: {}", e))
}

/// 加密明文为 Base64 编码的密文
pub fn encrypt_save(plaintext: &str) -> Result<String, String> {
    let data = plaintext.as_bytes();

    // 计算需要的缓冲区大小（包含 PKCS7 填充）
    let block_size = 16;
    let padding_len = block_size - (data.len() % block_size);
    let total_len = data.len() + padding_len;

    let mut buffer = vec![0u8; total_len];
    buffer[..data.len()].copy_from_slice(data);

    // AES-256-CBC 加密
    let encryptor = Aes256CbcEnc::new(&KEY.into(), &IV.into());
    let ciphertext = encryptor
        .encrypt_padded_mut::<cbc::cipher::block_padding::Pkcs7>(&mut buffer, data.len())
        .map_err(|e| format!("加密失败: {:?}", e))?;

    // Base64 编码
    Ok(general_purpose::STANDARD.encode(ciphertext))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_decrypt_encrypt_roundtrip() {
        let original = r#"{"Current Level": 120, "Skill Points": 15}"#;

        // 加密
        let encrypted = encrypt_save(original).unwrap();
        println!("加密后: {}", encrypted);

        // 解密
        let decrypted = decrypt_save(&encrypted).unwrap();
        println!("解密后: {}", decrypted);

        // 验证
        assert_eq!(original, decrypted);
    }
}
