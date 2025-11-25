#!/usr/bin/env python3
"""
创建测试用的加密文件
"""

import base64
from Crypto.Cipher import AES
from Crypto.Util.Padding import pad

KEY = bytes([0xA1, 0xB2, 0xC3, 0xD4, 0xE5, 0xF6, 0x17, 0x28,
             0x39, 0x4A, 0x5B, 0x6C, 0x7D, 0x8E, 0x9F, 0x10,
             0x21, 0x32, 0x43, 0x54, 0x65, 0x76, 0x87, 0x98,
             0xA9, 0xBA, 0xCB, 0xDC, 0xED, 0xFE, 0x0F, 0x1E])

IV = bytes([0x1A, 0x2B, 0x3C, 0x4D, 0x5E, 0x6F, 0x70, 0x81,
            0x92, 0xA3, 0xB4, 0xC5, 0xD6, 0xE7, 0xF8, 0x09])

# 测试数据（模拟 Block Story 存档格式）
test_data = '''{
  "character": {
    "name": "TestHero",
    "level": 50,
    "health": 100,
    "maxHealth": 100,
    "experience": 12500,
    "position": {
      "x": 128.5,
      "y": 64.0,
      "z": 256.3
    }
  },
  "inventory": [
    {
      "id": 1,
      "name": "Iron Sword",
      "count": 1,
      "durability": 100
    },
    {
      "id": 2,
      "name": "Health Potion",
      "count": 5
    }
  ],
  "stats": {
    "damage": 25,
    "defense": 15,
    "speed": 10
  }
}'''

# 加密
plain_bytes = test_data.encode('utf-8')
padded_data = pad(plain_bytes, AES.block_size)
cipher = AES.new(KEY, AES.MODE_CBC, IV)
encrypted_data = cipher.encrypt(padded_data)
encrypted_base64 = base64.b64encode(encrypted_data).decode('utf-8')

# 保存到文件
with open('test_encrypted.dat', 'w') as f:
    f.write(encrypted_base64)

print("Test encrypted file created: test_encrypted.dat")
print(f"Encrypted data: {encrypted_base64[:100]}...")
print(f"\nYou can now decrypt it with:")
print("  python decrypt_file.py test_encrypted.dat test_decrypted.json")
