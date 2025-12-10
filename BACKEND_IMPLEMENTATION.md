# 后端实现文档

## 🎉 已完成的功能

### 1. 加密解密模块 (`src/crypto/mod.rs`)

从 Python 的 `crypto_tool.py` 成功移植到 Rust：

**功能特性：**
- ✅ AES-256-CBC 加密
- ✅ Base64 编码/解码
- ✅ PKCS7 填充
- ✅ 与 Python 版本完全兼容

**关键代码：**
```rust
// 密钥和 IV 与 Python 版本完全一致
const KEY: [u8; 32] = [0xA1, 0xB2, ...];
const IV: [u8; 16] = [0x1A, 0x2B, ...];

pub fn decrypt_save(ciphertext_base64: &str) -> Result<String, String>
pub fn encrypt_save(plaintext: &str) -> Result<String, String>
```

### 2. Tauri 命令实现 (`src/commands.rs`)

#### 2.1 扫描存档文件
```rust
#[tauri::command]
pub async fn scan_encrypted_folder() -> Result<Vec<SaveFileInfo>, String>
```
- 扫描 `EncryptedFile/` 目录
- 返回所有 `.chr` 文件信息
- 包含文件名、路径、修改时间、文件大小
- 按修改时间倒序排序

#### 2.2 解密存档
```rust
#[tauri::command]
pub async fn decrypt_save_file(filename: String) -> Result<serde_json::Value, String>
```
- 读取加密的 `.chr` 文件
- 解密为 JSON 数据
- 返回解析后的 JSON 对象

#### 2.3 加密并保存
```rust
#[tauri::command]
pub async fn encrypt_and_save(
    data: serde_json::Value,
    filename: String,
) -> Result<(), String>
```
- 将 JSON 数据序列化（紧凑格式）
- 加密为 Base64
- 保存到文件

#### 2.4 检查每日任务完成数
```rust
#[tauri::command]
pub async fn check_daily_quest_count(
    data: serde_json::Value,
    suffix: String,
) -> Result<i32, String>
```
- 统计指定难度下的每日任务完成总数
- 用于重置每日任务功能

#### 2.5 获取默认存档路径
```rust
#[tauri::command]
pub async fn get_default_save_path() -> Result<String, String>
```
- Windows: `%USERPROFILE%\AppData\LocalLow\Mindblocks\Block Story\characters`

### 3. 依赖配置 (`Cargo.toml`)

```toml
[dependencies]
tauri = { version = "2", features = [] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
base64 = "0.21"
aes = "0.8"
cbc = "0.1"
hex = "0.4"
thiserror = "1.0"
tauri-plugin-fs = "2"
tauri-plugin-opener = "2"
```

## 📁 项目结构

```
src-tauri/
├── src/
│   ├── lib.rs           # 主入口，注册 Tauri 命令
│   ├── crypto/
│   │   └── mod.rs       # 加密解密模块
│   └── commands.rs      # Tauri 命令实现
├── EncryptedFile/       # 存档文件目录
│   └── test_for_item.chr # 测试存档
├── DecryptedFile/       # 解密文件输出目录（可选）
├── database/            # 数据库文件目录
│   └── achievements_database.json # 成就数据库（待创建）
├── Cargo.toml           # Rust 依赖配置
└── tauri.conf.json      # Tauri 配置
```

## 🚀 开发与测试

### 启动开发模式

```bash
cd BlockStory_SaveDunper

# 方式 1：使用 npm
npm run tauri dev

# 方式 2：使用 pnpm
pnpm tauri dev
```

这会同时启动：
1. **Vite 前端开发服务器** (http://localhost:1420)
2. **Tauri 桌面应用窗口** (包含 Rust 后端)

### 测试流程

1. **启动应用**
   ```bash
   pnpm tauri dev
   ```

2. **在应用中测试**
   - 点击"刷新"按钮 → 应该看到 `test_for_item.chr`
   - 双击存档 → 应该成功加载并显示数据
   - 查看难度选项卡 → 应该自动检测并启用相应难度
   - 点击"成就编辑器" → 应该显示成就列表（需要成就数据库）

3. **查看控制台输出**
   - Rust 后端日志在命令行终端
   - 前端日志在浏览器开发者工具（F12）

## 🔧 调试技巧

### Rust 后端调试

在 `commands.rs` 中添加日志：
```rust
#[tauri::command]
pub async fn decrypt_save_file(filename: String) -> Result<serde_json::Value, String> {
    println!("正在解密文件: {}", filename);

    let file_path = PathBuf::from("EncryptedFile").join(&filename);
    println!("文件路径: {:?}", file_path);

    // ... 其余代码
}
```

### 前端调试

在浏览器控制台查看 Tauri 命令调用：
```javascript
// 手动测试命令
const { invoke } = window.__TAURI__.core;

// 测试扫描文件
invoke('scan_encrypted_folder').then(console.log);

// 测试解密
invoke('decrypt_save_file', { filename: 'test_for_item.chr' }).then(console.log);
```

## ⚠️ 重要注意事项

### 1. 密钥安全
- **绝对不要修改** `KEY` 和 `IV` 常量！
- 这些值从游戏中提取，修改后将无法读取存档

### 2. 文件路径
- 所有存档文件必须放在 `src-tauri/EncryptedFile/` 目录
- 路径是相对于 Tauri 应用的工作目录

### 3. JSON 格式
- 保存时使用紧凑格式（无空格）
- 保持与游戏原始格式一致

### 4. 错误处理
- 所有命令都返回 `Result<T, String>`
- 错误信息会自动传递到前端显示

## 📊 测试状态

### 已测试功能
- ✅ 加密/解密算法（单元测试通过）
- ✅ 文件扫描功能
- ✅ 命令注册和导出
- 🔲 完整前后端集成（待测试）
- 🔲 存档加载和显示（待测试）
- 🔲 数据修改和保存（待测试）

### 待实现功能
- 🔲 成就数据库加载
- 🔲 导入存档功能
- 🔲 存档备份功能
- 🔲 错误日志系统

## 🐛 已知问题

1. **成就数据库缺失**
   - 需要创建 `src-tauri/database/achievements_database.json`
   - 前端会显示错误但不影响其他功能

2. **路径问题**
   - Windows 路径使用反斜杠 `\`
   - Rust 中使用 `PathBuf` 自动处理跨平台

## 💡 下一步开发

### 短期目标
1. 测试前后端集成
2. 创建成就数据库文件
3. 实现成就编辑器完整功能

### 中期目标
1. 添加物品数据库
2. 实现物品栏显示
3. 完善错误处理

### 长期目标
1. 添加自动备份
2. 实现批量操作
3. 性能优化

---

**最后更新**: 2025-12-10
**状态**: ✅ 后端核心功能已完成，等待集成测试
