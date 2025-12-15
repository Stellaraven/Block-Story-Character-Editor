# 物品查看器实现文档

## 概述

物品查看器功能已成功实现，允许用户浏览所有 516 个游戏物品，并通过拖拽方式将物品添加到人物背包、快捷栏或宠物背包中。

## 已完成的功能

### ✅ 1. 物品查看器核心组件 (`ItemBrowser.vue`)

**位置：** `src/components/MiddleEditor/ItemBrowser.vue`

**核心特性：**
- 📊 从 `items_database.json` 加载全部 516 个物品
- 🔢 按物品 ID 自动排序
- 🎨 4 列网格布局，响应式设计
- 🖼️ 显示物品图标（64×64 像素）
- 🌐 中英文名称双语显示
- 🔍 实时搜索功能（支持中英文输入）
- 📑 显示搜索结果计数（如 "23 / 516"）
- ♻️ vue-draggable 复制表模式（`pull: 'clone', put: false`）

**UI 设计：**
- 渐变背景（紫色主题）
- 卡片式物品单元格，悬停高亮效果
- 图标缺失时显示占位符 "?"

---

### ✅ 2. 搜索功能

**搜索栏位置：** 物品查看器顶部

**搜索特性：**
- 🔤 支持中文和英文关键词搜索
- ⚡ 实时过滤，输入即搜索
- 📊 显示匹配结果数量
- 🧹 清空按钮快速恢复完整列表
- 🎯 补全匹配模式（包含匹配，非完全匹配）

**示例：**
- 搜索 "Sword" → 返回所有包含 "Sword" 的物品
- 搜索 "钻石" → 返回所有包含 "钻石" 的物品

---

### ✅ 3. 拖拽交互集成

#### 3.1 物品查看器拖拽源

**Group 配置：**
```javascript
:group="{ name: 'items', pull: 'clone', put: false }"
```

**行为：**
- ✅ 可以拖出物品（克隆模式）
- ❌ 不接受其他区域拖入
- 🔁 拖拽后源列表保持不变

**克隆数据结构：**
```javascript
{
  id: 原始物品ID,
  name_en: 英文名称,
  name_zh: 中文名称,
  databaseID: 数据库类型,
  icon_path: 图标路径
}
```

---

#### 3.2 目标物品栏拖拽接收

已更新以下三个组件以支持接收拖拽：

##### 📦 人物物品栏 (`PlayerInventory.vue`)

**更新内容：**
- Group 配置改为：`{ name: 'inventory', put: ['inventory', 'items'] }`
- 新增 `evt.added` 事件处理逻辑
- 拖拽替换逻辑：直接覆盖目标槽位
- 默认数量：1

**行为：**
- 从物品查看器拖拽 → **替换**目标槽位
- 内部拖拽 → **交换**两个槽位

---

##### ⚡ 快捷栏 (`QuickSlot.vue`)

**更新内容：**
- Group 配置改为：`{ name: 'inventory', put: ['inventory', 'items'] }`
- 新增 `evt.added` 事件处理逻辑
- 支持从物品查看器直接添加到快捷栏

**槽位数量：** 10 个（ID: 0-9）

---

##### 🐾 宠物物品栏 (`PetInventory.vue`)

**更新内容：**
- Group 配置改为：`{ name: 'inventory', put: ['inventory', 'items'] }`
- 新增 `evt.added` 事件处理逻辑
- 支持为每只宠物单独拖拽添加物品

**槽位数量：** 16 个（ID: 0-15）
**宠物数量：** 15 只（Drako, Arachy, Gontar 等）

---

### ✅ 4. 数据流处理

#### 拖拽添加流程

```
1. 用户从物品查看器拖拽物品
   ↓
2. vue-draggable 克隆物品数据（包含 name_en, name_zh, id, databaseID）
   ↓
3. 物品放置到目标槽位（触发 onChange 事件）
   ↓
4. 检测 evt.added 事件
   ↓
5. 提取 element.name_en（英文名称）
   ↓
6. 更新 store.decryptedData：
      - `{容器}_name_{槽位ID}{难度后缀}` = element.name_en
      - `{容器}_count_{槽位ID}{难度后缀}` = 1
   ↓
7. Vue 响应式系统自动更新 UI
```

#### 键名格式示例

```javascript
// 人物物品栏槽位 4，生存模式
"Inventory_name_4_survival": "Diamond Ore"
"Inventory_count_4_survival": 1

// 快捷栏槽位 0，创造模式
"QuickSlot_name_0_creative": "Iron Hammer"
"QuickSlot_count_0_creative": 1

// 宠物 Drako 槽位 2，硬核模式
"Drako_name_2_hardcore": "Health Potion"
"Drako_count_2_hardcore": 1
```

---

## 技术实现细节

### 1. Vue-Draggable 版本

使用 `vuedraggable@next`（Vue 3 兼容版本）

### 2. 物品数据库结构

**路径：** `src/assets/Items/items_database.json`

**字段说明：**
```json
{
  "id": 65539,              // 32位物品ID (高16位=databaseID, 低16位=索引)
  "id16": 3,                // 16位索引
  "databaseID": 1,          // 数据库类型 (0=方块, 1=工具, 2=消耗品, 4=其他)
  "name_en": "Iron Hammer", // 英文名称
  "name_zh": "铁锤",        // 中文名称
  "icon_sprite": "...",     // 原始精灵名称
  "icon_atlas": "...",      // 图集路径（相对路径）
  "icon_path": "../split_icons/Iron Hammer.png"  // 图标路径
}
```

### 3. 图标路径转换

**原始路径（数据库）：**
```
../split_blocks/Grass.png
../split_blocks_transparent/Diamond Ore.png
../split_icons/Iron Hammer.png
```

**转换后（实际资源）：**
```
/src/assets/Items/split_blocks/Grass.png
/src/assets/Items/split_blocks_transparent/Diamond Ore.png
/src/assets/Items/split_icons/Iron Hammer.png
```

### 4. 拖拽事件类型

**vue-draggable 事件：**
- `evt.added`：从其他列表添加元素（包含 `element` 和 `newIndex`）
- `evt.moved`：列表内部移动元素（包含 `oldIndex` 和 `newIndex`）
- `evt.removed`：元素被移到其他列表（本功能中不使用）

---

## 用户操作流程

### 场景 1：从物品查看器添加物品到背包

1. 点击左侧 "物品查看器" 按钮
2. 在搜索栏输入物品名称（如 "Diamond"）
3. 找到目标物品（如 "Diamond Ore / 钻石矿"）
4. 拖拽物品图标到右侧人物背包的空槽位
5. 松开鼠标，物品自动添加，数量默认为 1
6. 双击物品数量可修改数量

### 场景 2：搜索并添加物品到快捷栏

1. 打开物品查看器
2. 搜索 "Sword"（或 "剑"）
3. 拖拽 "Diamond Sword" 到右侧快捷栏
4. 物品立即显示在快捷栏中

### 场景 3：为宠物添加物品

1. 打开物品查看器
2. 右侧切换到宠物面板（如点击 "Drako" 按钮）
3. 搜索并拖拽物品到宠物背包
4. 保存存档后生效

---

## 未来改进方向

### 装备栏拖拽支持

**当前状态：** 装备栏使用原生 HTML5 拖拽 API（非 vue-draggable）

**改进方案：**
1. 为 `InventorySlot.vue` 添加原生拖拽事件监听
2. 实现 `handleDrop` 逻辑以接收物品查看器的拖拽
3. 或将装备栏重构为 vue-draggable 列表

### 物品数量自定义

**当前：** 拖拽添加的物品数量默认为 1

**改进：**
- 拖拽时弹出数量输入框
- 或在物品查看器中预设数量

### 批量添加

**功能描述：**
- 按住 Ctrl/Shift 多选物品
- 批量拖拽到物品栏

---

## 文件变更清单

### 新增文件
- ✅ `src/components/MiddleEditor/ItemBrowser.vue`（物品查看器主组件）
- ✅ `ITEM_BROWSER_IMPLEMENTATION.md`（本文档）

### 修改文件
- ✅ `src/components/MiddleEditor/MiddleEditor.vue`
  - 导入 `ItemBrowser.vue`
  - 默认视图改为 `'item-browser'`
- ✅ `src/components/InventoryDisplay/PlayerInventory.vue`
  - 更新 group 配置：`put: ['inventory', 'items']`
  - 新增 `evt.added` 处理逻辑（添加物品）
  - 新增 `evt.removed` 处理逻辑（删除物品）
- ✅ `src/components/InventoryDisplay/QuickSlot.vue`
  - 更新 group 配置：`put: ['inventory', 'items']`
  - 新增 `evt.added` 处理逻辑（添加物品）
  - 新增 `evt.removed` 处理逻辑（删除物品）
- ✅ `src/components/InventoryDisplay/PetInventory.vue`
  - 更新 group 配置：`put: ['inventory', 'items']`
  - 新增 `evt.added` 处理逻辑（添加物品）
  - 新增 `evt.removed` 处理逻辑（删除物品）

### 依赖库
- ✅ `vuedraggable@next`（已安装）

---

## 测试建议

### 基础功能测试

1. **物品显示测试：**
   - [ ] 验证所有 516 个物品是否正确加载
   - [ ] 检查物品图标是否正确显示
   - [ ] 测试图标缺失时的占位符显示

2. **搜索功能测试：**
   - [ ] 中文搜索（如 "钻石"）
   - [ ] 英文搜索（如 "Diamond"）
   - [ ] 部分匹配（如 "Dia"）
   - [ ] 空搜索结果提示
   - [ ] 清空搜索栏恢复完整列表

3. **拖拽功能测试：**
   - [ ] 拖拽到人物背包（替换逻辑）
   - [ ] 拖拽到快捷栏（替换逻辑）
   - [ ] 拖拽到宠物背包（替换逻辑）
   - [ ] 内部拖拽交换（测试现有功能未被破坏）
   - [ ] 拖拽物品到物品查看器（删除逻辑）
   - [ ] 删除后槽位数据清空验证

4. **数据持久化测试：**
   - [ ] 添加物品后点击保存
   - [ ] 重新加载存档验证物品存在
   - [ ] 验证物品数量为 1

5. **跨难度测试：**
   - [ ] 切换难度模式（创造/硬核/生存/故事）
   - [ ] 验证拖拽到不同难度下的物品栏
   - [ ] 检查存档键名后缀是否正确

---

## ✅ 物品删除功能

### 删除方式

用户可以通过**将物品拖拽回物品查看器**来删除物品：

1. 从右侧物品栏/快捷栏/宠物背包拖拽物品
2. 拖拽到左侧物品查看器区域
3. 松开鼠标，物品自动从槽位中删除

### 技术实现

**物品查看器配置：**
```javascript
:group="{ name: 'items', pull: 'clone', put: ['inventory'] }"
```
- `put: ['inventory']`：允许接收来自 `inventory` 组的拖拽

**物品栏删除逻辑（removed 事件）：**
```javascript
if (evt.removed) {
  const { oldIndex } = evt.removed;
  const removedSlotId = inventorySlots[oldIndex];

  // 清空槽位数据
  store.decryptedData[`Inventory_name_${removedSlotId}${suffix}`] = '';
  store.decryptedData[`Inventory_count_${removedSlotId}${suffix}`] = 0;
}
```

**支持删除的容器：**
- ✅ 人物物品栏（PlayerInventory.vue）
- ✅ 快捷栏（QuickSlot.vue）
- ✅ 宠物物品栏（PetInventory.vue）
- ❌ 装备栏（暂不支持，使用原生拖拽 API）

### 用户操作流程

```
1. 右键物品栏中选择物品
   ↓
2. 按住鼠标拖拽到左侧物品查看器
   ↓
3. 看到物品查看器高亮（可接收状态）
   ↓
4. 松开鼠标
   ↓
5. 物品从槽位消失，数据自动清空
```

---

## 已知限制

1. **装备栏暂不支持拖拽操作：** 装备栏使用原生拖拽 API，需要单独适配添加和删除功能
2. **默认数量固定为 1：** 拖拽添加的物品数量默认为 1，需手动修改
3. **无批量操作：** 暂不支持多选和批量拖拽
4. **删除无确认提示：** 删除操作无二次确认，建议操作前保存存档备份

---

## 开发者备注

- **拖拽数据结构：** 确保 `cloneItem()` 返回的对象包含 `name_en` 字段（用于存档）
- **难度后缀：** 通过 `store.currentSuffix` 获取当前难度后缀
- **响应式更新：** 直接修改 `store.decryptedData` 即可触发 UI 更新
- **控制台日志：** 已在 `onChange` 事件中添加 `console.log` 用于调试

---

## 总结

物品查看器功能已完整实现，用户现在可以：
- ✅ 浏览全部 516 个游戏物品
- ✅ 通过中英文实时搜索物品
- ✅ 拖拽物品到背包/快捷栏/宠物背包（添加）
- ✅ 拖拽物品回物品查看器（删除）
- ✅ 自动替换目标槽位（默认数量为 1）
- ✅ 双击修改物品数量
- ✅ 内部拖拽交换物品位置
- ✅ 保存修改后的存档

功能已集成到 `MiddleEditor.vue` 中，作为默认视图显示。

**拖拽事件总览：**
- `evt.added`：从物品查看器添加物品 → 替换目标槽位
- `evt.removed`：拖拽到物品查看器删除 → 清空源槽位
- `evt.moved`：内部拖拽 → 交换两个槽位
