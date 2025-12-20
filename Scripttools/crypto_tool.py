#!/usr/bin/env python3
# -*- coding: utf-8 -*-
"""
Block Story Character File Encryption/Decryption Tool
"""

import sys
import os
import base64
import json
from pathlib import Path
from Crypto.Cipher import AES
from Crypto.Util.Padding import pad, unpad

# AES-256 Key (32 bytes)
KEY = bytes([
    0xA1, 0xB2, 0xC3, 0xD4, 0xE5, 0xF6, 0x17, 0x28,
    0x39, 0x4A, 0x5B, 0x6C, 0x7D, 0x8E, 0x9F, 0x10,
    0x21, 0x32, 0x43, 0x54, 0x65, 0x76, 0x87, 0x98,
    0xA9, 0xBA, 0xCB, 0xDC, 0xED, 0xFE, 0x0F, 0x1E
])

# AES IV (16 bytes)
IV = bytes([
    0x1A, 0x2B, 0x3C, 0x4D, 0x5E, 0x6F, 0x70, 0x81,
    0x92, 0xA3, 0xB4, 0xC5, 0xD6, 0xE7, 0xF8, 0x09
])


def decrypt_text(cipher_text):
    """Decrypt Base64 encoded cipher text"""
    if not cipher_text:
        return None
    
    try:
        cipher_text = cipher_text.strip()
        encrypted_data = base64.b64decode(cipher_text)
        cipher = AES.new(KEY, AES.MODE_CBC, IV)
        decrypted_data = cipher.decrypt(encrypted_data)
        unpadded_data = unpad(decrypted_data, AES.block_size)
        return unpadded_data.decode('utf-8')
    except Exception as e:
        print(f"ERROR: Decryption failed - {e}")
        return None


def encrypt_text(plain_text):
    """Encrypt plain text to Base64 encoded cipher text"""
    if not plain_text:
        return None
    
    try:
        plain_bytes = plain_text.encode('utf-8')
        padded_data = pad(plain_bytes, AES.block_size)
        cipher = AES.new(KEY, AES.MODE_CBC, IV)
        encrypted_data = cipher.encrypt(padded_data)
        return base64.b64encode(encrypted_data).decode('utf-8')
    except Exception as e:
        print(f"ERROR: Encryption failed - {e}")
        return None


def decrypt_file(input_file):
    """Decrypt .chr file to .json"""
    input_path = Path(input_file)
    
    if not input_path.exists():
        print(f"ERROR: File not found - {input_file}")
        return False
    
    # Output file: same name with .json extension
    output_file = input_path.with_suffix('.json')
    
    print(f"Decrypting: {input_path.name}")
    print(f"Output to: {output_file.name}")
    
    try:
        # Read encrypted file
        with open(input_file, 'r', encoding='utf-8') as f:
            encrypted_content = f.read()
        
        # Decrypt
        decrypted_content = decrypt_text(encrypted_content)
        
        if decrypted_content is None:
            print("FAILED: Could not decrypt file")
            return False
        
        # Try to format as JSON
        try:
            json_data = json.loads(decrypted_content)
            formatted_content = json.dumps(json_data, indent=2, ensure_ascii=False)
        except json.JSONDecodeError:
            formatted_content = decrypted_content
        
        # Save decrypted file
        with open(output_file, 'w', encoding='utf-8') as f:
            f.write(formatted_content)
        
        print(f"SUCCESS: Decrypted to {output_file}")
        return True
        
    except Exception as e:
        print(f"ERROR: {e}")
        return False


def encrypt_file(input_file):
    """Encrypt .json file to .chr"""
    input_path = Path(input_file)
    
    if not input_path.exists():
        print(f"ERROR: File not found - {input_file}")
        return False
    
    # Output file: same name with .chr extension
    output_file = input_path.with_suffix('.chr')
    
    print(f"Encrypting: {input_path.name}")
    print(f"Output to: {output_file.name}")
    
    try:
        # Read plain text file
        with open(input_file, 'r', encoding='utf-8') as f:
            plain_content = f.read()
        
        # Encrypt
        encrypted_content = encrypt_text(plain_content)
        
        if encrypted_content is None:
            print("FAILED: Could not encrypt file")
            return False
        
        # Save encrypted file
        with open(output_file, 'w', encoding='utf-8') as f:
            f.write(encrypted_content)
        
        print(f"SUCCESS: Encrypted to {output_file}")
        return True
        
    except Exception as e:
        print(f"ERROR: {e}")
        return False


def main():
    """Main function"""
    if len(sys.argv) < 3:
        print("Block Story Character File Crypto Tool")
        print("Usage:")
        print("  python crypto_tool.py decrypt <file.chr>")
        print("  python crypto_tool.py encrypt <file.json>")
        sys.exit(1)
    
    operation = sys.argv[1].lower()
    input_file = sys.argv[2]
    
    if operation == 'decrypt':
        success = decrypt_file(input_file)
    elif operation == 'encrypt':
        success = encrypt_file(input_file)
    else:
        print(f"ERROR: Unknown operation '{operation}'")
        print("Use 'decrypt' or 'encrypt'")
        success = False
    
    sys.exit(0 if success else 1)


if __name__ == "__main__":
    main()
