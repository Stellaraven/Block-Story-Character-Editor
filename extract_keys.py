#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
提取 Block Story 的 AES 密钥和 IV
"""

import os

# global-metadata.dat 文件路径
metadata_file = r"E:\SteamLibrary\steamapps\common\BlockStory\Block Story_Data\il2cpp_data\Metadata\global-metadata.dat"

# 根据 dump.cs 中找到的偏移
KEY_OFFSET = 0x6F35B8  # 32 字节
IV_OFFSET = 0x6F35E0   # 16 字节

def extract_keys():
    """从 metadata 文件中提取密钥"""
    
    if not os.path.exists(metadata_file):
        print(f"ERROR: File not found: {metadata_file}")
        return None, None
    
    print(f"Reading file: {metadata_file}")
    print(f"File size: {os.path.getsize(metadata_file):,} bytes\n")
    
    with open(metadata_file, 'rb') as f:
        # 提取 Key (32 字节)
        f.seek(KEY_OFFSET)
        key_bytes = f.read(32)
        
        # 提取 IV (16 字节)
        f.seek(IV_OFFSET)
        iv_bytes = f.read(16)
    
    return key_bytes, iv_bytes

def print_results(key_bytes, iv_bytes):
    """格式化输出结果"""
    
    if not key_bytes or not iv_bytes:
        return
    
    print("=" * 80)
    print("AES Encryption Keys Extracted Successfully!")
    print("=" * 80)
    
    # Hexadecimal format
    print("\nHexadecimal Format:")
    print("-" * 80)
    print(f"Key (32 bytes):")
    print(" ".join(f"{b:02X}" for b in key_bytes))
    
    print(f"\nIV (16 bytes):")
    print(" ".join(f"{b:02X}" for b in iv_bytes))
    
    # C# array format
    print("\n" + "=" * 80)
    print("C# Code Format:")
    print("=" * 80)
    print("\nprivate static readonly byte[] Key = new byte[]")
    print("{")
    # 每行8个字节
    for i in range(0, len(key_bytes), 8):
        chunk = key_bytes[i:i+8]
        formatted = ", ".join(f"0x{b:02X}" for b in chunk)
        print(f"    {formatted}{',' if i + 8 < len(key_bytes) else ''}")
    print("};")
    
    print("\nprivate static readonly byte[] IV = new byte[]")
    print("{")
    # 每行8个字节
    for i in range(0, len(iv_bytes), 8):
        chunk = iv_bytes[i:i+8]
        formatted = ", ".join(f"0x{b:02X}" for b in chunk)
        print(f"    {formatted}{',' if i + 8 < len(iv_bytes) else ''}")
    print("};")
    
    # Python format
    print("\n" + "=" * 80)
    print("Python Code Format:")
    print("=" * 80)
    print(f"\nKEY = bytes([{', '.join(f'0x{b:02X}' for b in key_bytes)}])")
    print(f"IV = bytes([{', '.join(f'0x{b:02X}' for b in iv_bytes)}])")
    
    # Base64 format
    import base64
    print("\n" + "=" * 80)
    print("Base64 Format:")
    print("=" * 80)
    print(f"\nKey (Base64): {base64.b64encode(key_bytes).decode()}")
    print(f"IV (Base64):  {base64.b64encode(iv_bytes).decode()}")
    
    print("\n" + "=" * 80)
    print("Extraction Complete!")
    print("=" * 80)

if __name__ == "__main__":
    key_bytes, iv_bytes = extract_keys()
    print_results(key_bytes, iv_bytes)
