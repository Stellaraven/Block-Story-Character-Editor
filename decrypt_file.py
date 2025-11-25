#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
Block Story 存档文件批量解密工具
支持单个文件和批量处理
"""

import os
import sys
import base64
import json
from pathlib import Path
from Crypto.Cipher import AES
from Crypto.Util.Padding import unpad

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


def decrypt_text(cipher_text):
    """
    解密 Base64 编码的密文
    
    Args:
        cipher_text: Base64 编码的密文字符串
        
    Returns:
        解密后的明文字符串，失败返回 None
    """
    if not cipher_text:
        return None
    
    try:
        # 移除可能的空白字符
        cipher_text = cipher_text.strip()
        
        # Base64 解码
        encrypted_data = base64.b64decode(cipher_text)
        
        # 创建 AES 解密器
        cipher = AES.new(KEY, AES.MODE_CBC, IV)
        
        # 解密数据
        decrypted_data = cipher.decrypt(encrypted_data)
        
        # 移除 PKCS7 填充
        unpadded_data = unpad(decrypted_data, AES.block_size)
        
        # 转换为字符串
        return unpadded_data.decode('utf-8')
        
    except Exception as e:
        print(f"  [ERROR] Decryption failed: {e}")
        return None


def decrypt_file(input_file, output_file=None, format_json=True):
    """
    解密单个文件
    
    Args:
        input_file: 输入文件路径
        output_file: 输出文件路径（可选，默认为输入文件名 + .decrypted.txt）
        format_json: 是否格式化 JSON 输出
        
    Returns:
        解密是否成功
    """
    input_path = Path(input_file)
    
    if not input_path.exists():
        print(f"[ERROR] File not found: {input_file}")
        return False
    
    # 确定输出文件路径
    if output_file is None:
        output_file = str(input_path.parent / f"{input_path.stem}.decrypted.txt")
    
    print(f"\n[*] Processing: {input_file}")
    print(f"    Output to: {output_file}")
    
    try:
        # 读取加密文件
        with open(input_file, 'r', encoding='utf-8') as f:
            encrypted_content = f.read()
        
        print(f"    File size: {len(encrypted_content)} bytes")
        
        # 解密
        decrypted_content = decrypt_text(encrypted_content)
        
        if decrypted_content is None:
            print("    [FAILED] Decryption failed")
            return False
        
        # 尝试格式化 JSON
        final_content = decrypted_content
        if format_json:
            try:
                json_data = json.loads(decrypted_content)
                final_content = json.dumps(json_data, indent=2, ensure_ascii=False)
                print("    [OK] JSON formatted")
            except json.JSONDecodeError:
                print("    [INFO] Not a JSON file, saving as plain text")
        
        # 保存解密结果
        with open(output_file, 'w', encoding='utf-8') as f:
            f.write(final_content)
        
        print(f"    [SUCCESS] Decrypted size: {len(final_content)} bytes")
        return True
        
    except Exception as e:
        print(f"    [ERROR] {e}")
        return False


def decrypt_directory(input_dir, output_dir=None, extensions=None):
    """
    批量解密目录中的文件
    
    Args:
        input_dir: 输入目录
        output_dir: 输出目录（可选）
        extensions: 要处理的文件扩展名列表（可选）
    """
    input_path = Path(input_dir)
    
    if not input_path.exists():
        print(f"[ERROR] Directory not found: {input_dir}")
        return
    
    if output_dir:
        output_path = Path(output_dir)
        output_path.mkdir(parents=True, exist_ok=True)
    else:
        output_path = input_path / "decrypted"
        output_path.mkdir(exist_ok=True)
    
    # 获取所有文件
    if extensions:
        files = []
        for ext in extensions:
            files.extend(input_path.glob(f"*{ext}"))
    else:
        files = [f for f in input_path.iterdir() if f.is_file()]
    
    if not files:
        print(f"[INFO] No files found in: {input_dir}")
        return
    
    print(f"\n[*] Found {len(files)} file(s) to process")
    
    success_count = 0
    failed_count = 0
    
    for file_path in files:
        output_file = output_path / f"{file_path.stem}.decrypted.txt"
        
        if decrypt_file(str(file_path), str(output_file)):
            success_count += 1
        else:
            failed_count += 1
    
    print(f"\n{'='*60}")
    print(f"[SUMMARY]")
    print(f"  Total files: {len(files)}")
    print(f"  Success: {success_count}")
    print(f"  Failed: {failed_count}")
    print(f"  Output directory: {output_path}")
    print(f"{'='*60}")


def main():
    """主函数"""
    print("="*60)
    print("Block Story Save File Decryption Tool")
    print("="*60)
    
    if len(sys.argv) < 2:
        print("\nUsage:")
        print("  Single file:")
        print("    python decrypt_file.py <input_file> [output_file]")
        print("\n  Batch mode:")
        print("    python decrypt_file.py -d <input_directory> [output_directory]")
        print("\nExamples:")
        print("    python decrypt_file.py save.dat")
        print("    python decrypt_file.py save.dat decrypted_save.json")
        print("    python decrypt_file.py -d ./saves ./decrypted_saves")
        sys.exit(1)
    
    # 批量模式
    if sys.argv[1] == '-d' or sys.argv[1] == '--directory':
        if len(sys.argv) < 3:
            print("[ERROR] Please specify input directory")
            sys.exit(1)
        
        input_dir = sys.argv[2]
        output_dir = sys.argv[3] if len(sys.argv) > 3 else None
        
        decrypt_directory(input_dir, output_dir)
    
    # 单文件模式
    else:
        input_file = sys.argv[1]
        output_file = sys.argv[2] if len(sys.argv) > 2 else None
        
        if decrypt_file(input_file, output_file):
            print("\n[SUCCESS] Decryption completed!")
        else:
            print("\n[FAILED] Decryption failed!")
            sys.exit(1)


if __name__ == "__main__":
    main()
