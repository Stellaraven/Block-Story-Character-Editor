# 物品栏查看器组件说明

本龙根据 EDITOR_ARCHITECTURE.md 架构文档编写的右侧物品栏查看器组件系统。

## 组件结构

```
src/components/InventoryDisplay/
├── InventoryDisplay.vue      # 主容器组件(整合所有功能)
├── InventorySlot.vue          # 物品栏槽位组件(单个格子)
├── PanelSwitcher.vue          # 右侧切换按钮组件
├── PlayerInventory.vue        # 人物物品栏(5行12列,60槽位)
├── QuickSlot.vue              # 快捷栏(2行5列,10槽位)
├── EquipmentSlot.vue          # 装备栏(7个槽位,跳过ID 6)
└── PetInventory.vue           # 宠物物品栏(4行4列,16槽位)
```

## 功能特性

### 1. InventorySlot - 物品槽位组件

**功能:**
- 显示物品图标(根据 databaseID 自动选择 split_blocks_transparent 或 split_icons)
- 显示物品数量(大于1时显示)
- 鼠标悬停显示 Tooltip(物品中文名、ID、类型)
- 自动处理图标加载错误

**使用示例:**
```vue
<InventorySlot
  item-name="Iron Ore"
  :item-count="128"
/>
```

### 2. PanelSwitcher - 右侧切换按钮

**功能:**
- 物品栏/装备栏/快捷栏切换按钮
- 15个宠物切换按钮(根据解锁状态自动禁用)
- 垂直排列,可滚动
- 激活状态高亮显示

**宠物解锁检测逻辑:**
```javascript
// 检查存档中是否存在 {PetName}_name_0{suffix} 键
isPetUnlocked(petName)
```

### 3. PlayerInventory - 人物物品栏

**规格:**
- 5行 × 12列 = 60个槽位
- 槽位 ID: 4-63
- 显示已使用槽位统计

**数据键名格式:**
```
Inventory_name_{slotId}{suffix}
Inventory_count_{slotId}{suffix}
```

### 4. QuickSlot - 快捷栏与制作栏

**规格:**
- 快捷栏: 2行 × 5列 = 10个槽位，槽位 ID: 0-9
- 制作栏: 2行 × 2列 = 4个槽位，槽位 ID: 0-3（位于快捷栏下方中央）

**数据键名格式:**
```
QuickSlot_name_{slotId}{suffix}
QuickSlot_count_{slotId}{suffix}
QuickSlot_data_{slotId}{suffix}

CraftTable2x2_name_{slotId}{suffix}
CraftTable2x2_count_{slotId}{suffix}
CraftTable2x2_data_{slotId}{suffix}
```

### 5. EquipmentSlot - 装备栏

**重要:**
- 装备栏有7个槽位: 0, 1, 2, 3, 4, 5, 7
- **第6位槽位不存在**(游戏原始设计)

**槽位对应:**
| ID | 装备类型   |
|----|-----------|
| 0  | 头盔      |
| 1  | 胸甲      |
| 2  | 护腿      |
| 3  | 项链      |
| 4  | 戒指      |
| 5  | 交通工具   |
| 7  | 靴子      |

**数据键名格式:**
```
Equipment_name_{slotId}{suffix}
Equipment_count_{slotId}{suffix}  # 耐久度
Equipment_data_{slotId}{suffix}
```

### 6. PetInventory - 宠物物品栏

**规格:**
- 4行 × 4列 = 16个槽位
- 槽位 ID: 0-15
- 显示宠物头像和名称

**数据键名格式:**
```
{PetName}_name_{slotId}{suffix}
{PetName}_count_{slotId}{suffix}
```

**支持的宠物列表(15只):**
```javascript
['Drako', 'Arachy', 'Gontar', 'Slinki', 'Perseus',
 'Mech', 'Snowman', 'BabyAshkore', 'RainbowBasilisk',
 'Mati', 'Onyx', 'Daithir', 'Vairmut', 'Xordaraxus', 'Eldriar']
```

## 数据流

### Store 状态管理

**新增状态:**
```javascript
{
  itemDatabase: [],           // 物品数据库(516个物品)
  itemDatabaseLoaded: false,  // 数据库加载标志
  activeRightPanel: 'inventory', // 当前激活的面板
  activePet: null             // 当前选中的宠物
}
```

**新增 Actions:**
```javascript
loadItemDatabase()  // 从 items_database.json 加载物品数据库
```

### 难度后缀映射

```javascript
const suffixMap = {
  creative: '_creative',
  hardcore: '_hardcore',
  survival: '_survival',
  story: ''
}
```

## 物品数据库

**路径:** `src/assets/Items/items_database.json`

**结构:**
```json
{
  "version": "1.0",
  "total_items": 516,
  "items": [
    {
      "id": 0,
      "id16": 0,
      "databaseID": 0,
      "name_en": "Grass",
      "name_zh": "草",
      "icon_sprite": "Grass",
      "icon_path": "../split_blocks/Grass.png"
    }
  ]
}
```

**databaseID 类型:**
- `0`: 方块(使用 split_blocks_transparent)
- `1`: 工具/武器(使用 split_icons)
- `2`: 消耗品(使用 split_icons)
- `4`: 其他(使用 split_icons)

## 资源路径

**UI 资源:**
```
src/assets/ui/
├── InventorySlot.png          # 槽位背景
├── Background.png             # 表格背景
├── Drako.png                  # 宠物图标(15个)
├── Arachy.png
└── ...
```

**物品贴图:**
```
src/assets/Items/
├── split_icons/               # 工具/武器/消耗品图标
└── split_blocks_transparent/  # 方块图标(透明背景)
```

## UI 设计规范

### 单元格尺寸
- 单个槽位: 96×96 px
- 物品图标: 64×64 px(居中)
- 槽位间距: 8px

### 颜色主题
- 人物物品栏: 绿色主题 (#67c23a)
- 快捷栏: 蓝色主题 (#409eff)
- 装备栏: 橙色主题 (#ff9800)
- 宠物物品栏: 紫色主题 (#9c27b0)

### Tooltip 样式
- 背景: rgba(0, 0, 0, 0.9)
- 边框: 2px solid #666
- 物品名称: 金色 (#ffd700)
- 信息文字: 灰色 (#aaa)

## 使用方式

在主页面直接使用 InventoryDisplay 组件即可:

```vue
<template>
  <div class="page-container">
    <!-- 其他组件 -->
    <InventoryDisplay />
  </div>
</template>

<script setup>
import InventoryDisplay from '@/components/InventoryDisplay/InventoryDisplay.vue';
</script>
```

组件会自动:
1. 加载物品数据库
2. 根据当前难度显示对应数据
3. 响应面板切换操作
4. 检测宠物解锁状态

## 注意事项

### 1. 装备栏第6位
装备栏数据补全和显示时**必须跳过 ID=6 的槽位**,这是游戏原始设计,不是 bug。

### 2. JSON 序列化格式
存档保存时必须使用紧凑格式(无空格):
```json
{"key":value}  // 正确
{"key": value} // 错误
```

### 3. 物品图标路径
- 方块使用 `split_blocks_transparent` 目录
- 其他物品使用 `split_icons` 目录
- 文件名必须与存档中的英文名完全匹配

### 4. 宠物解锁检测
只有当存档中存在 `{PetName}_name_0{suffix}` 键时,宠物才视为已解锁。

## 开发者提示

如需扩展功能:
- **添加物品编辑功能**: 在 InventorySlot 组件添加点击事件
- **添加物品拖拽**: 使用 HTML5 Drag & Drop API
- **添加搜索过滤**: 在各表格组件添加搜索框
- **添加批量操作**: 在主组件添加批量选择和修改功能

---

*本文档由本龙编写,覆盖了物品栏查看器的所有核心功能和设计细节。* 🐉
