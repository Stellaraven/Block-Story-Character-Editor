#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
Block Story Save File Decryptor
解密 Block Story 游戏的存档文件
"""

import base64
import sys
from Crypto.Cipher import AES
from Crypto.Util.Padding import pad, unpad

# AES-256 密钥（32 字节）
KEY = bytes([
    0xA1, 0xB2, 0xC3, 0xD4, 0xE5, 0xF6, 0x17, 0x28,
    0x39, 0x4A, 0x5B, 0x6C, 0x7D, 0x8E, 0x9F, 0x10,
    0x21, 0x32, 0x43, 0x54, 0x65, 0x76, 0x87, 0x98,
    0xA9, 0xBA, 0xCB, 0xDC, 0xED, 0xFE, 0x0F, 0x1E
])

# AES IV（16 字节）
IV = bytes([
    0x1A, 0x2B, 0x3C, 0x4D, 0x5E, 0x6F, 0x70, 0x81,
    0x92, 0xA3, 0xB4, 0xC5, 0xD6, 0xE7, 0xF8, 0x09
])


def decrypt(cipher_text):
    """
    解密 Base64 编码的密文
    
    Args:
        cipher_text: Base64 编码的密文字符串
        
    Returns:
        解密后的明文字符串，失败返回 None
    """
    if not cipher_text:
        return cipher_text
    
    try:
        # 1. Base64 解码
        encrypted_data = base64.b64decode(cipher_text)
        
        # 2. 创建 AES 解密器
        cipher = AES.new(KEY, AES.MODE_CBC, IV)
        
        # 3. 解密数据
        decrypted_data = cipher.decrypt(encrypted_data)
        
        # 4. 移除 PKCS7 填充
        unpadded_data = unpad(decrypted_data, AES.block_size)
        
        # 5. 转换为字符串
        return unpadded_data.decode('utf-8')
        
    except Exception as e:
        print(f"Decryption failed: {e}")
        return None


def encrypt(plain_text):
    """
    加密明文为 Base64 编码的密文
    
    Args:
        plain_text: 明文字符串
        
    Returns:
        Base64 编码的密文字符串，失败返回 None
    """
    if not plain_text:
        return plain_text
    
    try:
        # 1. 转换为字节
        plain_bytes = plain_text.encode('utf-8')
        
        # 2. 添加 PKCS7 填充
        padded_data = pad(plain_bytes, AES.block_size)
        
        # 3. 创建 AES 加密器
        cipher = AES.new(KEY, AES.MODE_CBC, IV)
        
        # 4. 加密数据
        encrypted_data = cipher.encrypt(padded_data)
        
        # 5. Base64 编码
        return base64.b64encode(encrypted_data).decode('utf-8')
        
    except Exception as e:
        print(f"Encryption failed: {e}")
        return None


def main():
    """主函数"""
    print("Block Story Save File Decryptor")
    print("================================\n")
    
    if len(sys.argv) < 2:
        print("Usage:")
        print("  python save_decryptor.py <encrypted_base64_string>")
        print("\nOr enter encrypted text:")
        cipher_text = input("> ")
    else:
        cipher_text = sys.argv[1]
    
    if cipher_text:
        decrypted = decrypt(cipher_text)
        if decrypted:
            print("\nDecrypted:")
            print(decrypted)
        else:
            print("\nDecryption failed!")
    
    print("\nTest encryption:")
    test_text = '{"test":"value"}'
    encrypted = encrypt(test_text)
    if encrypted:
        print(f"Original: {test_text}")
        print(f"Encrypted: {encrypted}")
        print(f"Decrypted back: {decrypt(encrypted)}")


if __name__ == "__main__":
    main()
