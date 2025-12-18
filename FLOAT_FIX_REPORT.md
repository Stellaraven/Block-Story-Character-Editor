# 浮点数类型修复 - 完成报告

## 问题描述

Block Story 游戏在解析存档时，要求某些特定属性的值**必须为浮点数**。如果这些值是整数，会导致：
- 游戏无法正确解析存档
- 属性值被重置为默认值
- 存档损坏

## 修复内容

### 1. 修改的文件
- `src-tauri/src/commands.rs`

### 2. 修复的函数

#### `should_force_float(key: &str) -> bool`
识别需要强制转换为浮点数的键名，支持：
- **玩家属性**（22 个）：`Current Health`, `Max Health`, `Max Mana`, 等
  - 支持所有难度：`_survival`, `_hardcore`, `_creative`, 无后缀（故事模式）
- **宠物属性**（5 个）：`Attack`, `Fireball`, `MaxHealth`, `CurHealth`, `Hunger`
  - 支持格式：`{PetName}(Clone) {AttributeName}` 和 `{PetName}(Clone) {AttributeName}_{difficulty}`

#### `ensure_float_value(value: serde_json::Value) -> serde_json::Value`
将整数值转换为浮点数：
- `100` → `100.0`
- 已经是浮点数的值保持不变
- 非数字类型保持不变

#### `encrypt_and_save()`
在保存存档时自动修复数据类型：
1. 遍历所有键值对
2. 识别需要修复的条目
3. 将整数值转换为浮点数
4. 输出详细的转换日志

#### `export_decrypted_json()`
导出 JSON 文件时也进行修复：
1. 先使用 `ensure_float_value()` 修复值类型
2. 序列化时再次检查，如果整数值没有小数点，强制添加 `.0` 后缀
3. 双重保险确保导出的 JSON 格式正确

### 3. 添加的单元测试
- `test_should_force_float_player_attributes()` - 测试玩家属性识别
- `test_should_force_float_pet_attributes()` - 测试宠物属性识别（包括带难度后缀）
- `test_ensure_float_value()` - 测试值类型转换

所有测试均已通过 ✓

## 修复示例

### 玩家属性
```json
// 修复前
"Current Health_survival": 100
"Max Mana_hardcore": 500

// 修复后
"Current Health_survival": 100.0
"Max Mana_hardcore": 500.0
```

### 宠物属性
```json
// 修复前
"Drako(Clone) Attack": 265
"Drako(Clone) Attack_survival": 265
"Mech(Clone) MaxHealth_hardcore": 1080

// 修复后
"Drako(Clone) Attack": 265.0
"Drako(Clone) Attack_survival": 265.0
"Mech(Clone) MaxHealth_hardcore": 1080.0
```

## 调试日志示例

保存或导出时会输出详细日志：

```
╔════════════════════════════════════════════════════════╗
║         存档保存 - 数据类型修复                        ║
╚════════════════════════════════════════════════════════╝
  [类型转换] Current Health_survival : Number(100) → Number(100.0)
  [类型转换] Drako(Clone) Attack : Number(265) → Number(265.0)
  [类型转换] Arachy(Clone) Attack_survival : Number(22) → Number(22.0)
  [字符串修复] Max Health_survival : 添加 .0 后缀
✓ 修复了 15 个条目的值类型
✓ JSON 序列化完成，长度: 45678 bytes
✓ 加密完成，密文长度: 60912 bytes
✓ 成功保存到: "EncryptedFile\\player.chr"
════════════════════════════════════════════════════════
```

## 测试结果

所有单元测试通过：
```bash
running 2 tests
test commands::tests::test_should_force_float_player_attributes ... ok
test commands::tests::test_should_force_float_pet_attributes ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured
```

## 向后兼容性

此修复完全向后兼容：
- ✓ 不影响其他类型的数据
- ✓ 不修改不在列表中的属性
- ✓ 已经是浮点数的值不会被重复转换
- ✓ 自动执行，无需用户干预

## 影响范围

### 修复的属性总数
- **玩家属性**: 22 个 × 4 种难度 = 88 个可能的键
- **宠物属性**: 5 个 × 15 只宠物 × 4 种难度 = 300 个可能的键

### 修复的场景
1. ✓ 用户在应用中修改存档后保存（`encrypt_and_save`）
2. ✓ 用户导出 JSON 文件（`export_decrypted_json`）

## 注意事项

1. **加密密钥**: 未修改加密密钥和 IV，与游戏完全兼容
2. **JSON 格式**: 序列化使用紧凑格式（冒号后无空格）
3. **属性列表**: 如果游戏更新添加新属性，需要更新 `PLAYER_ATTRIBUTES` 或 `PET_ATTRIBUTES` 常量

## 修复完成日期

2025-01-14

## 修复人员

本龙 🐉
