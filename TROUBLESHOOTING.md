# 故障排除指南

## 常见问题与解决方案

### 1. ❌ `el-overlay` 组件未找到

**错误信息：**
```
[Vue warn]: Failed to resolve component: el-overlay
```

**原因：** Element Plus 组件导入问题

**解决方案：** ✅ 已修复
- 改用自定义的 `loading-overlay` 组件
- 使用 `@element-plus/icons-vue` 的 `Loading` 图标

---

### 2. ❌ JSON 解析失败

**错误信息：**
```
JSON 解析失败: expected value at line 47 column 29
```

**可能原因：**
1. 加密文件格式不正确
2. 解密算法与游戏不匹配
3. 文件已损坏

**调试步骤：**

#### 步骤 1：检查控制台输出

运行 `pnpm tauri dev` 后，在终端中查看：
```
正在解密文件: "EncryptedFile\\test_for_item.chr"
文件内容长度: XXXX bytes
解密后内容长度: XXXX bytes
解密后内容前200字符: {...}
```

#### 步骤 2：验证测试文件

确保 `test_for_item.chr` 是有效的存档文件：
```bash
# 使用 Python 工具测试解密
cd ../../pyscripts
python crypto_tool.py decrypt test_for_item.chr
```

如果 Python 工具能成功解密，说明文件是有效的。

#### 步骤 3：对比输出

比较 Python 和 Rust 解密结果：
- Python: `pyscripts/DecryptedFile/test_for_item.json`
- Rust 控制台输出

#### 步骤 4：检查 JSON 格式

解密后的内容应该是有效的 JSON：
```json
{
  "Current Level": 120,
  "Current Experience": 37023,
  ...
}
```

**常见问题：**
- ❌ 包含非 ASCII 字符编码错误
- ❌ JSON 中有尾随逗号
- ❌ 字符串未正确转义
- ❌ 数字格式错误（NaN, Infinity 等）

---

### 3. ❌ Rust 编译失败

**错误信息：**
```
error: could not compile `blockstory_savedunper`
```

**解决方案：**

1. **检查 Rust 版本**
   ```bash
   rustc --version  # 应该 >= 1.70
   ```

2. **清理并重建**
   ```bash
   cd src-tauri
   cargo clean
   cargo build
   ```

3. **检查依赖**
   确保 `Cargo.toml` 中的依赖正确：
   ```toml
   [dependencies]
   base64 = "0.21"
   aes = "0.8"
   cbc = "0.1"
   ```

---

### 4. ❌ 前端无法连接后端

**症状：**
- 双击存档没有反应
- 控制台显示 Tauri 命令调用失败

**检查步骤：**

1. **确认 Tauri 正在运行**
   - 应该看到桌面窗口打开
   - 终端显示 Tauri 编译成功

2. **检查命令注册**
   在 `src-tauri/src/lib.rs` 中确认：
   ```rust
   .invoke_handler(tauri::generate_handler![
       scan_encrypted_folder,
       decrypt_save_file,
       // ...
   ])
   ```

3. **测试命令调用**
   在浏览器控制台：
   ```javascript
   const { invoke } = window.__TAURI__.core;
   invoke('scan_encrypted_folder').then(console.log);
   ```

---

### 5. ❌ 文件路径问题

**错误信息：**
```
读取文件失败: No such file or directory
```

**解决方案：**

1. **确认文件位置**
   ```
   BlockStory_SaveDunper/
   └── src-tauri/
       └── EncryptedFile/
           └── test_for_item.chr  ← 文件必须在这里
   ```

2. **检查工作目录**
   Tauri 的工作目录应该是 `src-tauri/`

3. **使用绝对路径（调试）**
   临时修改 `commands.rs`：
   ```rust
   let file_path = std::env::current_dir()
       .unwrap()
       .join("EncryptedFile")
       .join(&filename);
   println!("完整路径: {:?}", file_path);
   ```

---

### 6. ❌ 加载指示器一直显示

**症状：**
- 加载遮罩不消失
- 数据没有加载

**检查：**

1. **控制台是否有错误**
   F12 → Console 标签

2. **Store 状态**
   ```javascript
   // 在浏览器控制台
   const store = useSaveEditorStore();
   console.log(store.isLoading);
   console.log(store.decryptedData);
   ```

3. **确保错误被捕获**
   检查 `saveEditor.js` 的 `decryptSave` 方法：
   ```javascript
   finally {
       this.isLoading = false;  // 必须执行
   }
   ```

---

### 7. 🔧 调试技巧

#### 启用详细日志

**Rust 后端：**
```rust
// 在 commands.rs 中添加
println!("DEBUG: {}", some_variable);
eprintln!("ERROR: {}", error_message);
```

**Vue 前端：**
```javascript
// 在组件中添加
console.log('DEBUG:', data);
console.error('ERROR:', error);
```

#### 查看完整的解密数据

修改 `commands.rs`，将完整内容写入文件：
```rust
// 添加到 decrypt_save_file 函数
std::fs::write("debug_decrypted.json", &decrypted_json)
    .expect("写入调试文件失败");
```

然后查看 `src-tauri/debug_decrypted.json`

#### 单元测试加密解密

```bash
cd src-tauri
cargo test crypto::tests::test_decrypt_encrypt_roundtrip -- --nocapture
```

---

### 8. 📋 检查清单

在报告问题前，请确认：

- [ ] Node.js 版本 >= 18
- [ ] Rust 已安装且版本 >= 1.70
- [ ] 所有依赖已安装 (`pnpm install`)
- [ ] 测试存档文件存在于 `src-tauri/EncryptedFile/`
- [ ] Python 工具能成功解密同一文件
- [ ] 控制台没有其他错误
- [ ] 浏览器已刷新

---

### 9. 🆘 获取帮助

如果问题仍未解决：

1. **收集信息**
   - 完整的错误信息
   - 控制台输出（前端和后端）
   - 环境信息（OS、Node、Rust 版本）

2. **创建最小复现**
   - 使用测试存档
   - 记录重现步骤

3. **查看日志**
   - 前端：F12 开发者工具
   - 后端：终端输出

---

## 常用命令

```bash
# 启动开发模式
pnpm tauri dev

# 清理并重新构建
cd src-tauri
cargo clean
cd ..
pnpm tauri build --debug

# 仅运行前端
pnpm dev

# 测试 Rust 后端
cd src-tauri
cargo test
cargo test -- --nocapture  # 显示 println 输出

# 检查 Rust 代码
cargo check
cargo clippy  # 代码检查工具
```

---

**最后更新：** 2025-12-10
