# 刷怪箱编辑器功能说明

## 概述

刷怪箱编辑器是 Block Story 存档编辑器的核心功能之一，允许用户通过**拖拽方式**将刷怪箱添加到物品栏中，并自定义刷怪箱生成的怪物类型。采用 `vuedraggable` 实现类似物品浏览器的克隆拖拽模式。

## v1.1 更新内容（2025-01-14）

### 架构重构

✅ **拖拽系统统一化**
- 刷怪箱编辑器现在使用 `group: { name: 'items', pull: 'clone', put: false }` 配置
- 与物品浏览器（ItemBrowser）共享相同的拖拽组名 `'items'`
- 物品栏的 `put: ['inventory', 'items']` 自动接收刷怪箱拖拽

✅ **UI 优化**
- 增加顶部标题说明区（可选，已注释）
- 增加预览区标题："刷怪箱列表 (拖动到物品栏)"
- Tooltip 增加操作提示："💡 拖动到物品栏添加刷怪箱"
- 优化样式间距和布局比例

✅ **代码清理**
- 移除未使用的 `reactive` 导入
- 统一注释风格（中文）

### Bug 修复：刷怪箱 data 字段未保存

**问题描述：**
拖拽刷怪箱到物品栏后，虽然物品名称正确显示，但是 `data` 字段（怪物 ID）没有保存到存档 JSON 中，导致游戏加载时无法生成对应怪物。

**修复内容：**

1. **物品栏组件增加 data 字段支持**（3 个组件）：
   - `PlayerInventory.vue`：人物物品栏
   - `QuickSlot.vue`：快捷栏
   - `PetInventory.vue`：宠物背包

2. **修改 `onChange` 函数处理 `evt.added` 事件**：
   ```javascript
   // 之前（只保存名称和数量）
   store.decryptedData[targetNameKey] = element.name_en;
   store.decryptedData[targetCountKey] = 1;

   // 现在（增加 data 字段处理）
   store.decryptedData[targetNameKey] = element.name_en;
   store.decryptedData[targetCountKey] = 1;

   if (element.data !== undefined && element.data !== null) {
     store.decryptedData[targetDataKey] = element.data;  // ✅ 保存怪物 ID
   } else {
     delete store.decryptedData[targetDataKey];  // 清除旧数据
   }
   ```

3. **InventorySlot.vue 增强**：
   - 新增 `itemData` prop（接收 data 字段）
   - 导入 `antique_spawner_mob_mapping.json` 怪物映射表
   - 增加 `mobInfo` 计算属性（根据 mob_id 查找怪物信息）
   - 增加 `shouldShowData` 计算属性（只有刷怪箱物品才显示 data）
   - Tooltip 显示增强：
     ```
     数据: 123 (僵尸 / Zombie)  ← 仅刷怪箱显示
            ↑    ↑       ↑
          怪物ID 中文名  英文名
     ```
   - **白名单过滤**：只有以下 6 种刷怪箱物品显示 data 字段：
     - `Yellow Flower`
     - `Spider Web`
     - `DuckSpawner`
     - `Nest`
     - `Antique Spawner`
     - `Desert Bird Spawner`
   - 其他物品即使有 data 值也不显示（因为 data=0 无意义）

4. **物品栏组件增加数据获取函数**：
   ```javascript
   // 新增函数
   function getItemData(slotId) {
     if (!store.decryptedData) return null;
     const suffix = store.currentSuffix;
     const key = `Inventory_data_${slotId}${suffix}`;  // 或 QuickSlot_data_ / PetName_data_
     const data = store.decryptedData[key];
     return data !== undefined && data !== null ? parseInt(data) : null;
   }

   // 传递给 InventorySlot
   <InventorySlot :item-data="element.itemData" />
   ```

**数据流验证：**
```
刷怪箱编辑器
  ↓ cloneSpawner() 克隆
{ name_en: "Antique Spawner", data: 123 }
  ↓ 拖拽到物品栏
物品栏 onChange(evt.added)
  ↓ 保存到存档
store.decryptedData["Inventory_name_4_survival"] = "Antique Spawner"
store.decryptedData["Inventory_data_4_survival"] = 123  ✅
  ↓ 传递到 InventorySlot
<InventorySlot :item-data="123" />
  ↓ Tooltip 显示
"数据: 123 (僵尸 / Zombie)"  ✅
```

**影响范围：**
- ✅ 人物物品栏（60 槽位）
- ✅ 快捷栏（10 槽位）
- ✅ 宠物背包（16 槽位 × 15 宠物）
- ⚠️ 装备栏（暂不支持刷怪箱）

## 功能特性

### 1. 刷怪箱预览区（上方 2/7）

**支持的刷怪箱类型（6种）：**
- Yellow Flower（黄花）
- Spider Web（蜘蛛网）
- DuckSpawner（鸭子产卵器）
- Nest（巢）
- Antique Spawner（仿古产卵器）
- Desert Bird Spawner（沙漠鸟产卵器）

**布局：**
- 2行 × 3列网格布局
- 每个格子显示物品图标

**交互功能：**
- **悬停显示 Tooltip**：
  - 第一行：`{怪物中文名} + {刷怪箱中文名}`（例如："马宝宝 黄花"）
  - 第二行：`怪物类型：{怪物英文名}`
  - 第三行：`怪物id：{怪物ID}`
- **拖拽到物品栏**：支持将刷怪箱拖拽到右侧物品栏（复制模式，不改变预览区）

### 2. 怪物选择区（下方 5/7）

**搜索栏：**
- 支持中文名、英文名、ID 搜索
- 实时搜索（输入时自动过滤）
- 显示搜索结果数量

**怪物按钮列表：**
- 显示格式：`mob_type ; display_name_en ; display_name_zh ; mob_id`
  - 例如：`BabyHorse ; Baby Horse ; 马宝宝 ; 0`
- **颜色标识**：
  - 怪物类型（mob_type）：绿色
  - 英文名（display_name_en）：天蓝色
  - 中文名（display_name_zh）：金色
  - ID（mob_id）：粉色
- **激活态**：当前选中的怪物按钮高亮显示
- **点击切换**：点击按钮后，预览区所有刷怪箱的怪物ID更新为该怪物

**搜索排序规则：**
1. 完全匹配优先（匹配度 = 3）
2. 开头匹配次之（匹配度 = 2）
3. 包含匹配最后（匹配度 = 1）
4. 相同匹配度按怪物 ID 升序排列

### 3. 拖拽机制

**实现方式：**
- 使用 `vuedraggable` 库
- 配置：`{ name: 'spawners', pull: 'clone', put: false }`
  - `pull: 'clone'`：拖出时克隆数据，不移除源元素
  - `put: false`：不接受外部元素拖入

**拖拽数据结构：**
```javascript
{
  id: 63,                    // 物品ID
  name_en: "Antique Spawner", // 英文名
  name_zh: "{0} 仿古产卵",    // 中文名（含占位符）
  databaseID: 0,             // 数据库ID
  icon_path: "...",          // 图标路径
  data: 116                  // 当前选中的怪物ID
}
```

**使用流程：**
1. 在怪物选择区选择目标怪物（点击按钮）
2. 拖拽刷怪箱到物品栏
3. 刷怪箱自动携带选中怪物的 ID（`data` 字段）
4. 游戏中放置该刷怪箱时会生成对应的怪物

## 数据映射

### 怪物数据库
- 位置：`src/assets/Items/antique_spawner_mob_mapping.json`
- 条目数：~200+ 种怪物
- 数据结构：
  ```json
  {
    "data": 116,
    "mob_type": "PeasantMale",
    "mob_id": 116,
    "display_name_en": "Countryman",
    "display_name_zh": "Countryman"
  }
  ```

### 物品数据库
- 位置：`src/assets/Items/items_database.json`
- 刷怪箱名称格式：`{0}黄花` / `{0} 仿古产卵`
  - `{0}` 占位符在 Tooltip 中被替换为当前选中怪物的中文名

## UI 设计规范

### 布局比例
- 上方刷怪箱预览区：`flex: 2`（占 2/7）
- 下方怪物选择区：`flex: 5`（占 5/7）

### 颜色主题
- **背景**：深色半透明（`rgba(0, 0, 0, 0.3)`）
- **边框**：棕色/金色（`rgba(210, 180, 140, 0.6)`）
- **悬停高亮**：金色（`rgba(255, 215, 0, 0.8)`）
- **激活态**：亮棕色背景 + 金色光晕

### 交互反馈
- **刷怪箱单元格**：
  - 默认：棕色背景 + 棕色边框
  - 悬停：背景变亮 + 边框变金色 + 放大 1.05 倍
  - 拖拽：`cursor: grab` → `cursor: grabbing`
- **怪物按钮**：
  - 默认：棕色背景 + 棕色边框
  - 悬停：背景变亮 + 边框变金色 + 向上位移 2px
  - 激活：亮背景 + 金色边框 + 金色光晕

## 已知限制

1. **刷怪箱类型固定**：只能编辑需求文档中列出的 6 种刷怪箱
2. **怪物ID范围**：由 `antique_spawner_mob_mapping.json` 决定
3. **拖拽目标**：只能拖拽到物品栏，不能拖拽到其他区域（由 `vuedraggable` group 配置决定）

## 后续扩展建议

- [ ] 支持更多刷怪箱类型
- [ ] 添加怪物预览图标（如果有资源）
- [ ] 支持批量编辑（一次性修改多个刷怪箱）
- [ ] 添加常用怪物快捷选择
