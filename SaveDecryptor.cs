using System;
using System.IO;
using System.Security.Cryptography;
using System.Text;

namespace BlockStorySaveDecryptor
{
    /// <summary>
    /// Block Story 存档解密工具
    /// </summary>
    public class SaveDecryptor
    {
        // AES-256 密钥（32 字节）
        private static readonly byte[] Key = new byte[]
        {
            0xA1, 0xB2, 0xC3, 0xD4, 0xE5, 0xF6, 0x17, 0x28,
            0x39, 0x4A, 0x5B, 0x6C, 0x7D, 0x8E, 0x9F, 0x10,
            0x21, 0x32, 0x43, 0x54, 0x65, 0x76, 0x87, 0x98,
            0xA9, 0xBA, 0xCB, 0xDC, 0xED, 0xFE, 0x0F, 0x1E
        };

        // AES IV（16 字节）
        private static readonly byte[] IV = new byte[]
        {
            0x1A, 0x2B, 0x3C, 0x4D, 0x5E, 0x6F, 0x70, 0x81,
            0x92, 0xA3, 0xB4, 0xC5, 0xD6, 0xE7, 0xF8, 0x09
        };

        /// <summary>
        /// 解密 Base64 编码的密文
        /// </summary>
        /// <param name="cipherText">Base64 编码的密文</param>
        /// <returns>解密后的明文</returns>
        public static string Decrypt(string cipherText)
        {
            if (string.IsNullOrEmpty(cipherText))
            {
                return cipherText;
            }

            try
            {
                // 1. Base64 解码
                byte[] buffer = Convert.FromBase64String(cipherText);

                // 2. 创建 AES 解密器
                using (Aes aes = Aes.Create())
                {
                    aes.Key = Key;
                    aes.IV = IV;
                    aes.Mode = CipherMode.CBC;
                    aes.Padding = PaddingMode.PKCS7;

                    // 3. 创建解密流
                    using (MemoryStream memoryStream = new MemoryStream(buffer, false))
                    using (ICryptoTransform decryptor = aes.CreateDecryptor())
                    using (CryptoStream cryptoStream = new CryptoStream(memoryStream, decryptor, CryptoStreamMode.Read))
                    using (StreamReader streamReader = new StreamReader(cryptoStream, Encoding.UTF8))
                    {
                        // 4. 读取解密后的文本
                        return streamReader.ReadToEnd();
                    }
                }
            }
            catch (Exception ex)
            {
                Console.WriteLine($"Decryption failed: {ex.Message}");
                return null;
            }
        }

        /// <summary>
        /// 加密明文为 Base64 编码的密文
        /// </summary>
        /// <param name="plainText">明文</param>
        /// <returns>Base64 编码的密文</returns>
        public static string Encrypt(string plainText)
        {
            if (string.IsNullOrEmpty(plainText))
            {
                return plainText;
            }

            try
            {
                using (Aes aes = Aes.Create())
                {
                    aes.Key = Key;
                    aes.IV = IV;
                    aes.Mode = CipherMode.CBC;
                    aes.Padding = PaddingMode.PKCS7;

                    using (MemoryStream memoryStream = new MemoryStream())
                    {
                        using (ICryptoTransform encryptor = aes.CreateEncryptor())
                        using (CryptoStream cryptoStream = new CryptoStream(memoryStream, encryptor, CryptoStreamMode.Write))
                        using (StreamWriter streamWriter = new StreamWriter(cryptoStream, Encoding.UTF8))
                        {
                            streamWriter.Write(plainText);
                        }

                        return Convert.ToBase64String(memoryStream.ToArray());
                    }
                }
            }
            catch (Exception ex)
            {
                Console.WriteLine($"Encryption failed: {ex.Message}");
                return null;
            }
        }

        /// <summary>
        /// 测试示例
        /// </summary>
        static void Main(string[] args)
        {
            Console.WriteLine("Block Story Save File Decryptor");
            Console.WriteLine("================================\n");

            if (args.Length == 0)
            {
                Console.WriteLine("Usage:");
                Console.WriteLine("  SaveDecryptor.exe <encrypted_base64_string>");
                Console.WriteLine("\nOr enter encrypted text:");
                string input = Console.ReadLine();
                
                if (!string.IsNullOrEmpty(input))
                {
                    string decrypted = Decrypt(input);
                    if (decrypted != null)
                    {
                        Console.WriteLine("\nDecrypted:");
                        Console.WriteLine(decrypted);
                    }
                }
            }
            else
            {
                string cipherText = args[0];
                string decrypted = Decrypt(cipherText);
                
                if (decrypted != null)
                {
                    Console.WriteLine("Decrypted:");
                    Console.WriteLine(decrypted);
                }
            }

            Console.WriteLine("\nPress any key to exit...");
            Console.ReadKey();
        }
    }
}
