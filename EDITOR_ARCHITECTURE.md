# Block Story 存档编辑器 - 前后端架构设计方案

## 项目概述

Block Story 存档编辑器是一个基于 Tauri + Vue 3 的桌面应用程序,用于解密、查看和编辑 Block Story 游戏的存档文件(`.chr`)。

**技术栈:**
- **前端**: Vue 3 (Composition API) + Vite
- **后端**: Rust (Tauri 2.x)
- **加密算法**: AES-256-CBC (从 Python `crypto_tool.py` 移植)
- **数据格式**: JSON (存档解密后的明文格式)

---

## 一、前端架构设计

### 1.1 总体布局方案

#### 布局结构

采用三栏式布局,使用 Flexbox 实现响应式宽度比例:

```
┌───────────────────────────────────────────────────────────────────────┐
│  [导入存档按钮]                                  [窗口控制按钮]        │ ← 顶部操作栏 (80px 高)
├─────────┬─────────────────────────────┬──────────────────────────────┤
│         │             [创造][硬核][生存][故事]    │  ← 难度选项卡 (48px 高)
│         ├─────────────────────────────┼──────────────────────────────┤
│  存档   │  ┌──┐  中间编辑区域  ┌───┐ │                              │
│  列表   │  │物│                │玩│ │   存档数据显示区域           │
│         │  │品│  [物品查看器]  │家│ │                              │
│  ● 存档1│  │查│    或          │按│ │   [物品栏/装备栏/快捷栏]     │
│  ○ 存档2│  │看│  [刷怪箱编辑]  │钮│ │                              │
│  ○ 存档3│  ├──┤                ├───┤ │   [宠物物品栏]       ┌────┐ │
│         │  │刷│                │宠│ │                      │切换│ │
│         │  │怪│                │物│ │                      │按钮│ │
│         │  │箱│                │按│ │                      └────┘ │
│         │  └──┘                │钮│ │                              │
│         │                      └───┘ │                              │
│ 300px   │          600px              │           600px              │
└─────────┴─────────────────────────────┴──────────────────────────────┘
宽度比例:   1         :         2         :            2
```

#### 尺寸规范

| 区域               | 宽度      | 高度                     | 备注                          |
| ------------------ | --------- | ------------------------ | ----------------------------- |
| 顶部操作栏         | 100%      | 80px                     | 固定高度,包含导入按钮和每日任务重置按钮 |
| 难度选项卡栏       | 100%      | 48px                     | 固定高度,四个难度切换         |
| 左侧存档列表       | 300px     | 窗口高度 - 80px          | 固定宽度,可滚动               |
| 中间编辑区域       | flex: 2   | 窗口高度 - 128px (80+48) | 弹性宽度,包含左右侧功能按钮   |
| 右侧数据显示区域   | flex: 2   | 窗口高度 - 128px (80+48) | 弹性宽度,包含右侧切换按钮     |

#### 响应式策略

- 使用 CSS `flex-grow` 和 `flex-shrink` 保证宽度比例
- 设置 `min-width` 防止过度压缩:
  - 左侧存档列表: `min-width: 250px`
  - 中间编辑区域: `min-width: 500px`
  - 右侧数据区域: `min-width: 500px`
- 窗口最小尺寸: `1500px × 800px`

---

### 1.2 UI 资源管理

#### 资源路径规范

```
BlockStory_SaveDunper/src/assets/
├── ui/                          # UI 背景与装饰元素
│   ├── Background.png           # 表格背景
│   ├── InventorySlot.png        # 单元格背景
│   ├── Button_*.png             # 各类按钮资源
│   ├── Player_Icon.png          # 玩家属性图标
│   ├── Pet_Drako.png            # 各宠物图标 (15个)
│   ├── Pet_Arachy.png
│   ├── Pet_*.png
│   └── ...
├── Items/                       # 游戏数据库
│   └── items_database.json      # 物品 ID、名称、类型映射表
└── Materials/                   # 物品贴图资源
    ├── split_icons/             # 工具/武器图标
    ├── split_blocks/            # 方块图标 (不透明)
    └── split_blocks_transparent/ # 方块图标 (透明背景)
```

#### UI 组件资源使用原则

| 组件类型           | 资源来源                      | 备注                                      |
| ------------------ | ----------------------------- | ----------------------------------------- |
| 游戏相关           | `assets/ui/` + `Materials/`   | 物品栏背景、物品贴图、游戏按钮等          |
| 系统控制           | 系统默认 (Element Plus 等)    | 窗口控制按钮、滚动条、通知提示等          |

#### 资源适配策略

- **拉伸适配**: 使用 CSS `background-size: 100% 100%` 拉伸背景图适配容器
- **九宫格切片**: 对于需要保持边角不变形的 UI(如按钮),使用 `border-image-slice`
- **高 DPI 支持**: 提供 `@2x` / `@3x` 高清资源,使用 `image-set()` 或媒体查询加载

---

### 1.3 顶部操作栏按钮

#### 1.3.1 每日任务一键重置按钮

**位置与尺寸:**

- **位置**: 位于存档列表上方,与难度选项卡栏平齐
- **尺寸**: 宽 250px,高 48px
- **文字**: "重置每日任务",白色,36px

**功能说明:**

当用户点击该按钮时,系统会：
1. **检查每日任务状态**：只有当任务状态为 `"#end"` 时才进行重置操作
2. 将符合条件的每日任务时间戳日期修改为昨天
3. 根据每日任务完成数量自动调整任务状态：
   - 如果完成数量 ≤ 5：状态改为 `"daily"`
   - 如果完成数量 > 5：状态改为 `"dailyPlus"`

**每日任务数据结构:**

```json
{
  "Daily: Scary Giant_survival": "2025-11-09T00:00:00.0000000+08:00",
  "Quest: Scary Giant_survival": "#end",
  "Quest Complete: Scary Giant_survival": 26
}
```

**数据模式:**

```
"Daily: {任务名称}_{难度}": "时间戳",
"Quest: {任务名称}_{难度}": "状态",
"Quest Complete: {任务名称}_{难度}": 完成次数
```

**前端实现逻辑:**

```javascript
async function resetDailyQuests() {
  const store = useSaveEditorStore();
  const currentDifficulty = store.activeMode;
  const suffix = difficultyToSuffix(currentDifficulty);

  // 1. 调用后端检查每日任务完成数量
  const completionCount = await invoke('check_daily_quest_count', {
    data: store.decryptedData,
    suffix
  });

  // 2. 确定新状态
  const newStatus = completionCount <= 5 ? 'daily' : 'dailyPlus';

  // 3. 遍历所有每日任务条目
  const yesterday = new Date();
  yesterday.setDate(yesterday.getDate() - 1);
  const yesterdayStr = yesterday.toISOString().split('T')[0] + 'T00:00:00.0000000+08:00';

  let resetCount = 0;

  for (const key in store.decryptedData) {
    // 匹配 "Daily: **_{suffix}" 格式
    if (key.startsWith('Daily: ') && key.endsWith(suffix)) {
      // 提取任务名称
      const questName = key.replace('Daily: ', '').replace(suffix, '');
      const questKey = `Quest: ${questName}${suffix}`;

      // **重要：只有当任务状态为 "#end" 时才重置**
      if (store.decryptedData[questKey] === '#end') {
        // 修改时间戳为昨天
        store.decryptedData[key] = yesterdayStr;

        // 修改任务状态
        store.decryptedData[questKey] = newStatus;

        resetCount++;
      }
    }
  }

  // 4. 显示成功提示
  if (resetCount > 0) {
    ElMessage.success(`"${store.currentSaveFile}"的每日任务已重置 (${resetCount} 个任务)`);
  } else {
    ElMessage.warning('没有已完成的每日任务需要重置');
  }
}
```

**后端实现逻辑 (Rust):**

```rust
#[tauri::command]
async fn check_daily_quest_count(
    data: serde_json::Value,
    suffix: String
) -> Result<i32, String> {
    let obj = data.as_object()
        .ok_or("无效的存档数据格式")?;

    let mut total_completed = 0;

    // 统计所有 "Quest Complete: **_{suffix}" 的值
    for (key, value) in obj.iter() {
        if key.starts_with("Quest Complete: ") && key.ends_with(&suffix) {
            if let Some(count) = value.as_i64() {
                total_completed += count as i32;
            }
        }
    }

    Ok(total_completed)
}
```

**UI 设计:**

```vue
<template>
  <div class="top-bar">
    <button class="import-save-btn" @click="importSave">
      导入存档
    </button>

    <button
      class="reset-daily-btn"
      :disabled="!currentSaveFile"
      @click="resetDailyQuests"
    >
      重置每日任务
    </button>
  </div>
</template>

<style scoped>
.top-bar {
  display: flex;
  gap: 16px;
  align-items: center;
  height: 80px;
  padding: 0 20px;
  background: #f5f7fa;
}

.reset-daily-btn {
  width: 250px;
  height: 48px;
  background: url('@/assets/ui/Button_Quest.png') center/contain no-repeat;
  color: white;
  font-size: 36px;
  border: none;
  cursor: pointer;
  transition: opacity 0.3s;
}

.reset-daily-btn:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}

.reset-daily-btn:hover:not(:disabled) {
  filter: brightness(1.1);
}
</style>
```

**重置条件总结:**

| 任务状态       | 是否重置 | 说明                     |
| -------------- | -------- | ------------------------ |
| `"#end"`       | ✅ 是    | 任务已完成,可以重置      |
| `"daily"`      | ❌ 否    | 任务进行中,不重置        |
| `"dailyPlus"`  | ❌ 否    | 任务进行中,不重置        |
| 其他状态       | ❌ 否    | 未知状态,安全起见不重置  |

---

### 1.4 存档导入与列表显示

#### 1.4.1 存档自动扫描逻辑

**启动时行为:**

```javascript
// 伪代码示例
async function onAppLaunch() {
  // 1. 扫描 EncryptedFile 目录
  const encryptedFiles = await invoke('scan_encrypted_folder');

  // 2. 渲染存档列表
  saveList.value = encryptedFiles.map(file => ({
    filename: file.name,
    path: file.path,
    lastModified: file.mtime,
    isSelected: false
  }));
}
```

**目录路径:**
- 后端扫描目录: `BlockStory_SaveDunper/src-tauri/EncryptedFile/`
- 列表只显示 `.chr` 文件

#### 1.4.2 导入存档功能

**优先路径策略:**

1. **自动检测游戏存档目录** (Windows):
   ```
   %USERPROFILE%\AppData\LocalLow\Mindblocks\Block Story\characters\
   ```
   - 如果路径存在,文件选择对话框默认打开此目录
   - 如果不存在,则使用用户的"文档"文件夹

2. **手动拖拽导入**:
   - 监听 `drop` 事件
   - 验证文件扩展名为 `.chr`
   - 调用 Tauri 命令复制到 `EncryptedFile/`

**用户交互流程:**

```
用户点击[导入存档]
    ↓
弹出文件夹选择对话框 (优先打开游戏存档目录)
    ↓
用户选择文件夹
    ↓
前端调用 Tauri 命令: copy_chr_files_to_encrypted_folder(folder_path)
    ↓
后端复制所有 .chr 文件到 EncryptedFile/
    ↓
前端重新扫描 EncryptedFile 并刷新列表
```

**拖拽导入流程:**

```html
<div
  @drop.prevent="handleDrop"
  @dragover.prevent
  class="drop-zone"
>
  <!-- 存档列表内容 -->
</div>
```

```javascript
async function handleDrop(event) {
  const files = Array.from(event.dataTransfer.files);

  for (const file of files) {
    if (!file.name.endsWith('.chr')) {
      ElMessage.error(`文件格式错误: ${file.name}`);
      continue;
    }

    await invoke('import_save_file', {
      sourcePath: file.path
    });
  }

  // 刷新列表
  await refreshSaveList();
}
```

#### 1.4.3 存档列表 UI 组件

**单个列表项设计:**

```vue
<template>
  <div
    class="save-item"
    :class="{ active: isSelected }"
    @dblclick="loadSave"
  >
    <img :src="saveIcon" class="save-icon" />
    <div class="save-info">
      <div class="save-name">{{ filename }}</div>
      <div class="save-time">{{ formattedTime }}</div>
    </div>
  </div>
</template>
```

**样式规范:**
- 单项高度: `80px`
- 选中状态: 高亮背景 + 左侧边框
- 双击触发加载存档

---

### 1.5 难度模式选项卡（全局）

#### 1.5.1 选项卡位置与作用

**位置:**

难度选项卡位于**中间编辑区域**和**右侧数据显示区域**的顶部，高度为 **48px**，横跨两个区域（不包含左侧存档列表）。

**作用:**

选项卡用于**同时切换**中间编辑区域和右侧数据显示区域的难度数据。当用户点击某个难度选项卡时：
- 中间编辑区域的属性编辑器会加载该难度下的玩家/宠物数据
- 右侧数据显示区域会显示该难度下的物品栏/装备栏/快捷栏数据

#### 1.5.2 难度模式检测逻辑

游戏存档 JSON 中的键名后缀决定难度模式:

| 后缀          | 难度模式 | 显示名称 |
| ------------- | -------- | -------- |
| `_creative`   | 创造模式 | 创造     |
| `_hardcore`   | 硬核模式 | 硬核     |
| `_survival`   | 生存模式 | 生存     |
| 无后缀 (`""`) | 故事模式 | 故事     |

**检测策略:**

```javascript
function detectGameModes(saveData) {
  const allModes = [
    { key: 'creative', label: '创造', suffix: '_creative' },
    { key: 'hardcore', label: '硬核', suffix: '_hardcore' },
    { key: 'survival', label: '生存', suffix: '_survival' },
    { key: 'story', label: '故事', suffix: '' }
  ];

  // 检测每个难度是否存在数据
  return allModes.map(mode => ({
    ...mode,
    enabled: hasKeysWithSuffix(saveData, mode.suffix)
  }));
}
```

#### 1.5.3 选项卡 UI 实现

```vue
<template>
  <div class="main-content-wrapper">
    <!-- 难度选项卡 - 横跨中间编辑区域和右侧数据显示区域 -->
    <div class="difficulty-tabs-bar">
      <el-tabs v-model="activeMode" type="card" @tab-change="handleDifficultyChange">
        <el-tab-pane
          v-for="mode in allGameModes"
          :key="mode.key"
          :label="mode.label"
          :name="mode.key"
          :disabled="!mode.enabled"
        />
      </el-tabs>
    </div>

    <!-- 下方内容区域 - 同时响应难度切换 -->
    <div class="content-areas">
      <div class="middle-editor-area">
        <!-- 中间编辑区域：显示当前难度下的属性编辑器 -->
        <AttributeEditor :difficulty="activeMode" />
      </div>

      <div class="right-data-display-area">
        <!-- 右侧数据显示区域：显示当前难度下的物品栏数据 -->
        <InventoryDisplay :difficulty="activeMode" />
      </div>
    </div>
  </div>
</template>

<script setup>
import { ref, computed } from 'vue';
import { useSaveEditorStore } from '@/stores/saveEditor';

const store = useSaveEditorStore();
const activeMode = ref('survival'); // 默认显示生存模式

// 计算所有难度模式（包含禁用状态）
const allGameModes = computed(() =>
  detectGameModes(store.decryptedData)
);

// 难度切换事件 - 同时更新两个区域的数据
function handleDifficultyChange(newMode) {
  console.log(`切换到难度: ${newMode}`);
  // 触发数据重新加载（通过响应式自动更新）
}
</script>

<style scoped>
.difficulty-tabs-bar {
  height: 48px;
  width: 100%;
  border-bottom: 1px solid #dcdfe6;
}

/* 禁用状态样式 */
:deep(.el-tabs__item.is-disabled) {
  opacity: 0.4;
  cursor: not-allowed;
  pointer-events: none;
  color: #c0c4cc;
}

.content-areas {
  display: flex;
  height: calc(100% - 48px);
}

.middle-editor-area {
  flex: 1;
}

.right-data-display-area {
  flex: 1;
}
</style>
```

**禁用状态说明:**

- 如果某个难度的数据不存在于存档中，对应的选项卡按钮会：
  - **变淡显示**（`opacity: 0.4`）
  - **无法点击交互**（`pointer-events: none`）
  - **鼠标悬停时显示禁用光标**（`cursor: not-allowed`）
  - **文字颜色变灰**（`color: #c0c4cc`）

---

### 1.6 存档数据显示区域

#### 1.6.1 数据显示规则

存档数据显示区域会根据当前选中的**难度选项卡**自动加载对应难度的数据

#### 1.6.2 物品栏表格设计

**表格规格:**

| 类型       | 行数 | 列数 | 单元格尺寸 | 总尺寸        |
| ---------- | ---- | ---- | ---------- | ------------- |
| 人物物品栏 | 5    | 12   | 96×96 px   | 1152×480 px   |
| 快捷栏     | 2    | 5    | 96×96 px   | 480×192 px    |
| 装备栏     | 2    | 4    | 96×96 px   | 384×192 px    |
| 宠物物品栏 | 4    | 4    | 96×96 px   | 384×384 px    |

**层级结构 (Z-Index):**

```
┌─────────────────┐
│  物品数量文字    │ ← z-index: 4
├─────────────────┤
│  物品贴图        │ ← z-index: 3
├─────────────────┤
│  单元格背景      │ ← z-index: 2
├─────────────────┤
│  表格背景        │ ← z-index: 1
└─────────────────┘
```

**单元格组件实现:**

```vue
<template>
  <div class="inventory-slot">
    <img
      v-if="item.icon"
      :src="getItemIcon(item.name)"
      class="item-icon"
      @mouseenter="showTooltip"
    />
    <span v-if="item.count > 1" class="item-count">
      {{ item.count }}
    </span>
  </div>
</template>

<style scoped>
.inventory-slot {
  width: 96px;
  height: 96px;
  background: url('@/assets/ui/InventorySlot.png') center/contain no-repeat;
  position: relative;
}

.item-icon {
  position: absolute;
  top: 12px;
  left: 16px;
  width: 64px;
  height: 64px;
  object-fit: contain;
}

.item-count {
  position: absolute;
  bottom: 4px;
  right: 4px;
  color: white;
  font-weight: bold;
  text-shadow: 2px 2px 2px black;
}
</style>
```

**物品贴图加载逻辑:**

```javascript
function getItemIcon(itemName) {
  const itemData = itemDatabase.find(i => i.name === itemName);
  if (!itemData) return '/assets/ui/unknown_item.png';

  // 根据物品类型选择贴图目录
  const folder = itemData.type === 'block'
    ? 'split_blocks_transparent'
    : 'split_icons';

  return `/assets/Materials/${folder}/${itemName}.png`;
}
```

#### 1.6.3 鼠标悬停提示 (Tooltip)

**显示内容:**
- 物品名称 (中文翻译)
- 物品 ID (32 位整数)
- 物品类型 (从 `items_database.json` 读取)

**实现方式:**

```vue
<el-tooltip
  :content="getTooltipContent(item)"
  placement="top"
  effect="dark"
>
  <img :src="item.icon" />
</el-tooltip>
```

```javascript
function getTooltipContent(item) {
  return `
    ${item.displayName}
    ID: ${item.id}
    类型: ${item.type}
  `.trim();
}
```

---

### 1.7 中间编辑区域

#### 1.7.1 区域整体结构

中间编辑区域采用**三列布局**：

```
┌────────────────────────────────────┐
│ 左侧   │     中央编辑区域    │ 右侧 │
│ 功能   │                    │ 切换 │
│ 按钮   │   [物品查看器]     │ 按钮 │
│        │      或            │      │
│ ┌──┐  │   [刷怪箱编辑器]   │ ┌──┐│
│ │物│  │                    │ │玩││
│ │品│  │                    │ │家││
│ │查│  │                    │ ├──┤│
│ │看│  │                    │ │宠││
│ ├──┤  │                    │ │物││
│ │刷│  │                    │ │1 ││
│ │怪│  │                    │ ├──┤│
│ │箱│  │                    │ │宠││
│ └──┘  │                    │ │物││
│       │                    │ │2 ││
│ 80px  │     440px          │ 80px│
└────────────────────────────────────┘
```

**尺寸规范:**

| 区域           | 宽度  | 说明                             |
| -------------- | ----- | -------------------------------- |
| 左侧功能按钮列 | 80px  | 固定宽度,包含物品查看器/刷怪箱按钮 |
| 中央编辑区域   | 440px | 弹性宽度,显示具体编辑内容         |
| 右侧切换按钮列 | 80px  | 固定宽度,包含玩家/宠物切换按钮    |

#### 1.7.2 左侧功能按钮

**按钮配置:**

| 按钮         | 尺寸        | 功能                                  | 图标资源                          |
| ------------ | ----------- | ------------------------------------- | --------------------------------- |
| 物品查看器   | 48×48 px    | 浏览所有游戏物品,支持搜索和添加到背包 | `assets/ui/Button_Item.png`       |
| 刷怪箱编辑器 | 48×48 px    | 编辑刷怪箱配置 (未来功能)             | `assets/ui/Button_Spawner.png`    |
| 成就编辑器   | 48×48 px    | 修改当前难度下的成就进度              | `assets/ui/Button_Achievement.png`|

**成就编辑器位置:** 垂直排列在刷怪箱编辑器按钮的正下方

**按钮布局:**

- 垂直排列，间距 `16px`
- 居中对齐
- 按钮之间保持等间距
- 成就编辑器按钮位于刷怪箱编辑器按钮下方

**默认状态:**

- 中央编辑区域**默认显示物品查看器**
- 物品查看器按钮默认为选中状态（高亮显示）

#### 1.7.3 右侧切换按钮

**按钮类型:**

右侧按钮用于切换**当前难度下**的玩家数据或宠物数据的属性编辑器。

**按钮配置:**

| 按钮类型 | 数量    | 尺寸      | 图标资源                      |
| -------- | ------- | --------- | ----------------------------- |
| 玩家按钮 | 1 个    | 48×48 px  | `assets/ui/Player_Icon.png`   |
| 宠物按钮 | 最多 15 个 | 48×48 px  | `assets/ui/Pet_{宠物名}.png` |

**按钮排列:**

- 垂直排列，可滚动
- 玩家按钮固定在顶部
- 宠物按钮按照宠物列表顺序排列在下方

**禁用状态:**

- 如果某个宠物在当前难度下**未解锁**，对应的宠物按钮会：
  - **变淡显示**（`opacity: 0.4`）
  - **无法点击交互**（`pointer-events: none`）
  - **鼠标悬停时显示禁用光标**（`cursor: not-allowed`）

**宠物解锁检测逻辑:**

```javascript
// 检测某个宠物在当前难度下是否解锁
function isPetUnlocked(petName, difficulty) {
  const suffix = difficultyToSuffix(difficulty); // 例如: "_survival"
  const inventoryKey = `${petName}_name_0${suffix}`;

  return store.decryptedData.hasOwnProperty(inventoryKey);
}
```

#### 1.7.4 中央编辑区域

**默认显示:**

- 启动后默认显示**物品查看器**

**切换逻辑:**

- 点击左侧按钮切换**物品查看器**或**刷怪箱编辑器**
- 点击右侧按钮切换至**玩家属性编辑器**或**宠物属性编辑器**

**数据关联:**

- 属性编辑器显示的数据与**当前选中的难度选项卡**关联
- 切换难度选项卡时，属性编辑器自动更新数据

#### 1.7.5 组件实现示例

```vue
<template>
  <div class="middle-editor-container">
    <!-- 左侧功能切换按钮 -->
    <div class="left-function-buttons">
      <button
        class="function-btn"
        :class="{ active: activeView === 'item-browser' }"
        @click="activeView = 'item-browser'"
      >
        <img src="@/assets/ui/Button_Item.png" alt="物品查看器" />
      </button>

      <button
        class="function-btn"
        :class="{ active: activeView === 'spawner-editor' }"
        @click="activeView = 'spawner-editor'"
      >
        <img src="@/assets/ui/Button_Spawner.png" alt="刷怪箱编辑器" />
      </button>

      <button
        class="function-btn"
        :class="{ active: activeView === 'achievement-editor' }"
        @click="activeView = 'achievement-editor'"
      >
        <img src="@/assets/ui/Button_Achievement.png" alt="成就编辑器" />
      </button>
    </div>

    <!-- 中央编辑区域 -->
    <div class="central-edit-area">
      <ItemBrowserView v-if="activeView === 'item-browser'" />
      <SpawnerEditor v-else-if="activeView === 'spawner-editor'" />
      <AchievementEditor v-else-if="activeView === 'achievement-editor'" :difficulty="currentDifficulty" />
      <AttributeEditor v-else-if="activeTarget !== null" :target="activeTarget" :difficulty="currentDifficulty" />
    </div>

    <!-- 右侧切换按钮 -->
    <div class="right-switch-buttons">
      <!-- 玩家按钮 -->
      <button
        class="switch-btn"
        :class="{ active: activeTarget === 'player' }"
        @click="switchToPlayer"
      >
        <img src="@/assets/ui/Player_Icon.png" alt="玩家" />
      </button>

      <!-- 宠物按钮列表 -->
      <button
        v-for="pet in petList"
        :key="pet.name"
        class="switch-btn"
        :class="{ active: activeTarget === pet.name, disabled: !pet.unlocked }"
        :disabled="!pet.unlocked"
        @click="switchToPet(pet.name)"
      >
        <img :src="`@/assets/ui/Pet_${pet.name}.png`" :alt="pet.displayName" />
      </button>
    </div>
  </div>
</template>

<script setup>
import { ref, computed } from 'vue';
import { useSaveEditorStore } from '@/stores/saveEditor';

const store = useSaveEditorStore();
const activeView = ref('item-browser'); // 默认显示物品查看器
const activeTarget = ref(null); // null | 'player' | 宠物名称
const currentDifficulty = computed(() => store.activeMode);

// 宠物列表（包含解锁状态）
const petList = computed(() => {
  const pets = [
    'Drako', 'Arachy', 'Gontar', 'Slinki', 'Perseus',
    'Mech', 'Snowman', 'BabyAshkore', 'RainbowBasilisk',
    'Mati', 'Onyx', 'Daithir', 'Vairmut', 'Xordaraxus', 'Eldriar'
  ];

  return pets.map(name => ({
    name,
    displayName: name, // 可以从本地化文件读取中文名
    unlocked: isPetUnlocked(name, currentDifficulty.value)
  }));
});

function switchToPlayer() {
  activeView.value = 'attribute-editor';
  activeTarget.value = 'player';
}

function switchToPet(petName) {
  activeView.value = 'attribute-editor';
  activeTarget.value = petName;
}

function isPetUnlocked(petName, difficulty) {
  const suffix = difficultyToSuffix(difficulty);
  const key = `${petName}_name_0${suffix}`;
  return store.decryptedData?.hasOwnProperty(key) ?? false;
}

function difficultyToSuffix(difficulty) {
  const map = {
    creative: '_creative',
    hardcore: '_hardcore',
    survival: '_survival',
    story: ''
  };
  return map[difficulty] || '';
}
</script>

<style scoped>
.middle-editor-container {
  display: flex;
  height: 100%;
}

.left-function-buttons {
  width: 80px;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 16px;
  padding: 16px 8px;
  background: #f5f7fa;
}

.function-btn {
  width: 48px;
  height: 48px;
  border: 2px solid transparent;
  border-radius: 8px;
  cursor: pointer;
  transition: all 0.3s;
}

.function-btn.active {
  border-color: #409eff;
  box-shadow: 0 0 8px rgba(64, 158, 255, 0.5);
}

.central-edit-area {
  flex: 1;
  padding: 16px;
  overflow-y: auto;
}

.right-switch-buttons {
  width: 80px;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 12px;
  padding: 16px 8px;
  background: #f5f7fa;
  overflow-y: auto;
}

.switch-btn {
  width: 48px;
  height: 48px;
  border: 2px solid transparent;
  border-radius: 8px;
  cursor: pointer;
  transition: all 0.3s;
}

.switch-btn.active {
  border-color: #67c23a;
  box-shadow: 0 0 8px rgba(103, 194, 58, 0.5);
}

.switch-btn.disabled {
  opacity: 0.4;
  cursor: not-allowed;
  pointer-events: none;
}

.switch-btn:not(.disabled):hover {
  border-color: #dcdfe6;
}
</style>
```

#### 1.7.6 属性编辑器

**玩家属性编辑器:**

显示当前难度下玩家的属性数据:

```vue
<template>
  <el-form :model="playerData" label-width="150px">
    <el-form-item label="当前等级">
      <el-input-number
        v-model="playerData.currentLevel"
        :min="1"
        :max="999"
      />
    </el-form-item>

    <el-form-item label="当前经验">
      <el-input-number
        v-model="playerData.currentExperience"
        :min="0"
      />
    </el-form-item>

    <el-form-item label="技能点">
      <el-input-number
        v-model="playerData.skillPoints"
        :min="0"
      />
    </el-form-item>

    <!-- 更多属性... -->
  </el-form>
</template>
```

**可编辑属性列表:**

```javascript
const editableAttributes = [
  { key: 'Current Level', label: '当前等级', type: 'number', min: 1, max: 999 },
  { key: 'Current Experience', label: '当前经验', type: 'number', min: 0 },
  { key: 'Skill Points', label: '技能点', type: 'number', min: 0 },
  { key: 'Purchased Skill Points', label: '已购买技能点', type: 'number', min: 0 },
  { key: 'Max Magic Damage', label: '最大魔法伤害', type: 'float', min: 0 },
  { key: 'Max Dig Speed', label: '最大挖掘速度', type: 'float', min: 0, step: 0.01 },
  { key: 'Max Loot Distance', label: '最大拾取距离', type: 'float', min: 0 },
];
```

**宠物属性编辑器:**

显示当前难度下选中宠物的属性数据:

```vue
<template>
  <div v-if="selectedPet">
    <h3>{{ selectedPet.displayName }}</h3>
    <el-form :model="petData" label-width="150px">
      <el-form-item label="等级">
        <el-input-number v-model="petData.level" :min="1" :max="999" />
      </el-form-item>

      <el-form-item label="经验">
        <el-input-number v-model="petData.experience" :min="0" />
      </el-form-item>

      <el-form-item label="攻击力">
        <el-input-number v-model="petData.attack" :min="0" :step="0.1" />
      </el-form-item>

      <el-form-item label="最大生命值">
        <el-input-number v-model="petData.maxHealth" :min="0" :step="0.1" />
      </el-form-item>

      <el-form-item label="当前生命值">
        <el-input-number v-model="petData.curHealth" :min="0" :step="0.1" />
      </el-form-item>

      <el-form-item label="饥饿度">
        <el-input-number v-model="petData.hunger" :min="0" :step="0.1" />
      </el-form-item>

      <!-- 更多宠物属性... -->
    </el-form>
  </div>
</template>
```

#### 1.7.7 成就进度编辑器

**触发方式:**

点击中间编辑区域左侧的**成就编辑器按钮**（位于刷怪箱编辑器按钮下方）

**功能概述:**

成就编辑器允许用户修改当前难度下所有需要累积进度的成就（`count > 1`）的完成进度。

**成就数据结构:**

存档中的成就数据格式：
```json
{
  "Achieve: Legendary Miner break _survival": 100000,
  "Achieve: Dragon Slayer kill 48_survival": 25
}
```

**数据模式:**
```
"Achieve: {title} {type} {string}_{难度}": 进度值
```

其中 `{string}` 可能为数字或空字符串，不需要特殊处理。

**成就数据库结构 (`achievements_database.json`):**

```json
[
  {
    "id": 1,
    "title": "Legendary Miner",
    "type": "break",
    "count": 100000,
    "requirement": "Break 100,000 blocks",
    "description": "You've broken an incredible amount of blocks!"
  },
  {
    "title": "Dragon Slayer",
    "type": "kill",
    "targetId": 48,
    "count": 25,
    "requirement": "Kill 25 Dragons",
    "description": "Defeat 25 powerful dragons"
  }
]
```

**后端实现逻辑:**

```rust
use serde::{Serialize, Deserialize};
use serde_json::Value;
use std::collections::HashMap;

#[derive(Serialize, Deserialize, Clone)]
pub struct Achievement {
    pub id: Option<i32>,
    pub title: String,
    #[serde(rename = "type")]
    pub achievement_type: String,
    pub count: i32,
    pub requirement: String,
    pub description: String,
}

#[derive(Serialize)]
pub struct EditableAchievement {
    pub title: String,
    pub key: String,           // 存档中的完整键名
    pub current_value: i32,    // 当前进度
    pub max_value: i32,        // 最大值 (来自数据库的 count)
    pub requirement: String,   // 成就需求描述
    pub description: String,   // 成就详细说明
}

#[tauri::command]
pub async fn load_editable_achievements(
    data: Value,
    suffix: String
) -> Result<Vec<EditableAchievement>, String> {
    // 1. 读取成就数据库
    let db_content = std::fs::read_to_string("src-tauri/database/achievements_database.json")
        .map_err(|e| format!("读取成就数据库失败: {}", e))?;

    let achievements: Vec<Achievement> = serde_json::from_str(&db_content)
        .map_err(|e| format!("解析成就数据库失败: {}", e))?;

    // 2. 筛选 count > 1 的成就
    let progressive_achievements: Vec<Achievement> = achievements.into_iter()
        .filter(|a| a.count > 1)
        .collect();

    // 3. 从存档中查找对应的成就进度
    let save_obj = data.as_object()
        .ok_or("无效的存档数据格式")?;

    let mut editable_list = Vec::new();

    for achievement in progressive_achievements {
        // 在存档中查找匹配的键
        // 键格式: "Achieve: {title} {type} {optional_string}_{suffix}"
        let key_prefix = format!("Achieve: {} ", achievement.title);

        for (key, value) in save_obj.iter() {
            if key.starts_with(&key_prefix) && key.ends_with(&suffix) {
                let current_value = value.as_i64().unwrap_or(0) as i32;

                editable_list.push(EditableAchievement {
                    title: achievement.title.clone(),
                    key: key.clone(),
                    current_value,
                    max_value: achievement.count,
                    requirement: achievement.requirement.clone(),
                    description: achievement.description.clone(),
                });

                break; // 找到匹配的键后跳出
            }
        }
    }

    Ok(editable_list)
}
```

**前端 UI 实现:**

```vue
<template>
  <div class="achievement-editor">
    <h2>成就进度编辑器</h2>

    <div class="achievement-list">
      <div
        v-for="achievement in achievements"
        :key="achievement.key"
        class="achievement-row"
      >
        <!-- 左侧 1/3：成就名称 -->
        <div
          class="achievement-name"
          :title="`${achievement.requirement}\n${achievement.description}`"
        >
          {{ achievement.title }}
        </div>

        <!-- 右侧 2/3：进度滑块 -->
        <div class="achievement-progress">
          <el-slider
            v-model="achievement.current_value"
            :min="1"
            :max="achievement.max_value"
            :format-tooltip="val => `${val} / ${achievement.max_value}`"
            show-input
            @input="handleProgressChange(achievement)"
          />

          <div class="progress-text">
            {{ achievement.current_value }} / {{ achievement.max_value }}
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup>
import { ref, onMounted, watch } from 'vue';
import { invoke } from '@tauri-apps/api/tauri';
import { useSaveEditorStore } from '@/stores/saveEditor';
import { ElMessage } from 'element-plus';

const store = useSaveEditorStore();
const achievements = ref([]);

// 监听难度切换
watch(() => store.activeMode, async (newMode) => {
  await loadAchievements(newMode);
});

onMounted(async () => {
  await loadAchievements(store.activeMode);
});

async function loadAchievements(difficulty) {
  const suffix = difficultyToSuffix(difficulty);

  try {
    achievements.value = await invoke('load_editable_achievements', {
      data: store.decryptedData,
      suffix
    });
  } catch (error) {
    ElMessage.error(`加载成就数据失败: ${error}`);
  }
}

function handleProgressChange(achievement) {
  // 验证输入范围
  if (achievement.current_value < 1) {
    achievement.current_value = 1;
  } else if (achievement.current_value > achievement.max_value) {
    achievement.current_value = achievement.max_value;
  }

  // 更新存档数据
  store.decryptedData[achievement.key] = achievement.current_value;
}

function difficultyToSuffix(difficulty) {
  const map = {
    creative: '_creative',
    hardcore: '_hardcore',
    survival: '_survival',
    story: ''
  };
  return map[difficulty] || '';
}
</script>

<style scoped>
.achievement-editor {
  width: 100%;
  height: 100%;
  padding: 20px;
  overflow-y: auto;
  background: url('@/assets/ui/Background.png') center/cover;
}

h2 {
  color: white;
  text-align: center;
  margin-bottom: 20px;
  font-size: 32px;
  text-shadow: 2px 2px 4px black;
}

.achievement-list {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.achievement-row {
  display: flex;
  align-items: center;
  gap: 16px;
  padding: 4px 6px;
  background: url('@/assets/ui/InventorySlot.png') center/cover;
  border-radius: 8px;
  min-height: 80px;
}

.achievement-name {
  flex: 0 0 33.33%;
  color: white;
  font-size: 18px;
  font-weight: bold;
  padding: 0 8px;
  cursor: help;
  text-shadow: 1px 1px 2px black;
}

.achievement-name:hover {
  color: #ffd700;
}

.achievement-progress {
  flex: 1;
  display: flex;
  align-items: center;
  gap: 12px;
  padding-right: 6px;
}

.progress-text {
  min-width: 120px;
  text-align: right;
  color: white;
  font-size: 16px;
  font-weight: bold;
  text-shadow: 1px 1px 2px black;
}

/* 自定义滑块样式 */
:deep(.el-slider__bar) {
  background-color: #67c23a;
}

:deep(.el-slider__button) {
  width: 20px;
  height: 20px;
  border: 2px solid #67c23a;
}

:deep(.el-input-number) {
  width: 120px;
}

:deep(.el-input-number__increase),
:deep(.el-input-number__decrease) {
  background-color: rgba(103, 194, 58, 0.1);
}
</style>
```

**UI 设计要点:**

1. **背景**: 使用游戏关联的 UI 背景资源
2. **表格行**:
   - 左侧 1/3 显示成就名称
   - 距离上下边界 4px，左边界 6px
   - 鼠标悬停显示 `requirement` 和 `description`
3. **滑块区域**:
   - 右侧 2/3 区域
   - 滑动条长度为区域的 3/4
   - 距离右边界 6px，上下边界 4px
   - 滑块宽度 10px，高度为表格宽度 - 4px
4. **进度显示**:
   - 格式：`当前值 / 最大值`
   - 位于滑动条右侧
   - 字体白色，背景绿色（滑动条底色）
5. **输入验证**:
   - 只接受数字输入
   - 自动限制在 `[1, max_value]` 范围内

---

### 1.8 数据流管理 (Pinia Store)

#### Store 结构

```javascript
// stores/saveEditor.js
import { defineStore } from 'pinia';

export const useSaveEditorStore = defineStore('saveEditor', {
  state: () => ({
    // 存档列表
    saveList: [],
    currentSaveFile: null,

    // 解密后的存档数据
    decryptedData: null,
    gameModes: [],
    activeMode: 'survival',

    // 各难度模式的数据
    playerData: {
      creative: {},
      hardcore: {},
      survival: {},
      story: {}
    },

    // 物品数据库
    itemDatabase: [],

    // UI 状态
    isLoading: false,
    activeRightPanel: 'inventory' // 'inventory' | 'equipment' | 'quickslot' | 'pet'
  }),

  actions: {
    // 加载存档列表
    async loadSaveList() {
      this.saveList = await invoke('scan_encrypted_folder');
    },

    // 解密存档
    async decryptSave(filename) {
      this.isLoading = true;
      try {
        const data = await invoke('decrypt_save_file', { filename });
        this.decryptedData = data;
        this.parseGameModes(data);
      } catch (error) {
        ElMessage.error(`解密失败: ${error}`);
      } finally {
        this.isLoading = false;
      }
    },

    // 保存修改
    async saveSave() {
      this.isLoading = true;
      try {
        await invoke('encrypt_and_save', {
          data: this.decryptedData,
          filename: this.currentSaveFile
        });
        ElMessage.success('保存成功');
      } catch (error) {
        ElMessage.error(`保存失败: ${error}`);
      } finally {
        this.isLoading = false;
      }
    },

    // 解析游戏模式
    parseGameModes(data) {
      // 检测存在哪些难度的数据
      // ...
    }
  }
});
```

---

## 二、后端架构设计 (Rust/Tauri)

### 2.1 项目结构

```
src-tauri/
├── src/
│   ├── main.rs              # Tauri 应用入口
│   ├── lib.rs               # Tauri 命令导出
│   ├── crypto/              # 加密模块
│   │   ├── mod.rs
│   │   ├── aes.rs           # AES-256-CBC 实现
│   │   └── base64.rs        # Base64 编解码
│   ├── save_parser/         # 存档解析模块
│   │   ├── mod.rs
│   │   ├── inventory.rs     # 物品栏解析与补全
│   │   ├── player.rs        # 玩家属性解析
│   │   └── pet.rs           # 宠物数据解析
│   ├── file_handler/        # 文件操作模块
│   │   ├── mod.rs
│   │   ├── scanner.rs       # 扫描 .chr 文件
│   │   └── importer.rs      # 导入存档文件
│   └── utils/
│       └── paths.rs         # 路径工具函数
├── EncryptedFile/           # 加密存档存储目录
├── DecryptedFile/           # 解密存档缓存目录
└── Cargo.toml
```

---

### 2.2 加密模块实现

#### 从 Python 移植到 Rust

**Python 原实现 (crypto_tool.py):**

```python
from Crypto.Cipher import AES
from Crypto.Util.Padding import pad, unpad
import base64

KEY = bytes([...])  # 32 字节密钥
IV = bytes([...])   # 16 字节 IV

def decrypt(ciphertext_base64):
    cipher = AES.new(KEY, AES.MODE_CBC, IV)
    ciphertext = base64.b64decode(ciphertext_base64)
    plaintext = unpad(cipher.decrypt(ciphertext), AES.block_size)
    return plaintext.decode('utf-8')
```

**Rust 实现 (crypto/aes.rs):**

```rust
use aes::Aes256;
use block_modes::{BlockMode, Cbc};
use block_modes::block_padding::Pkcs7;
use base64::{Engine as _, engine::general_purpose};

type Aes256Cbc = Cbc<Aes256, Pkcs7>;

// 从 Python crypto_tool.py 提取的密钥和 IV (保持不变!)
const KEY: [u8; 32] = [
    // 实际值从 crypto_tool.py:16-21 复制
    // ...
];

const IV: [u8; 16] = [
    // 实际值从 crypto_tool.py:24-27 复制
    // ...
];

pub fn decrypt_save(ciphertext_base64: &str) -> Result<String, String> {
    // Base64 解码
    let ciphertext = general_purpose::STANDARD
        .decode(ciphertext_base64)
        .map_err(|e| format!("Base64 解码失败: {}", e))?;

    // AES-256-CBC 解密
    let cipher = Aes256Cbc::new_from_slices(&KEY, &IV)
        .map_err(|e| format!("初始化加密器失败: {}", e))?;

    let mut buffer = ciphertext.clone();
    let plaintext = cipher.decrypt(&mut buffer)
        .map_err(|e| format!("解密失败: {}", e))?;

    // UTF-8 解码
    String::from_utf8(plaintext.to_vec())
        .map_err(|e| format!("UTF-8 解码失败: {}", e))
}

pub fn encrypt_save(plaintext: &str) -> Result<String, String> {
    let cipher = Aes256Cbc::new_from_slices(&KEY, &IV)
        .map_err(|e| format!("初始化加密器失败: {}", e))?;

    let ciphertext = cipher.encrypt_vec(plaintext.as_bytes());

    Ok(general_purpose::STANDARD.encode(&ciphertext))
}
```

**依赖配置 (Cargo.toml):**

```toml
[dependencies]
aes = "0.8"
block-modes = "0.9"
base64 = "0.21"
```

---

### 2.3 存档解析模块

#### 2.3.1 JSON 数据结构

**存档 JSON 示例:**

```json
{
  "Current Level": 120,
  "Current Experience": 37023,
  "Skill Points": 0,
  "Inventory_name_4": "Iron Ore",
  "Inventory_count_4": 128,
  "Inventory_name_5": "",
  "Inventory_count_5": 0,
  "QuickSlot_name_0": "Iron Hammer",
  "QuickSlot_count_0": 1,
  "Drako(Clone) Current Level": 50,
  "Drako_name_0": "Health Potion",
  "Drako_count_0": 5
}
```

#### 2.3.2 物品栏数据补全逻辑

**问题:** 存档 JSON 中可能缺少某些槽位的数据 (如 `Inventory_name_10` 不存在)

**解决方案:** 自动补全缺失的槽位数据

```rust
// save_parser/inventory.rs
use serde_json::{Value, Map};

pub fn ensure_inventory_slots(data: &mut Map<String, Value>, suffix: &str) {
    const INVENTORY_RANGE: std::ops::Range<i32> = 4..64; // 物品栏 ID 区间

    for slot_id in INVENTORY_RANGE {
        let name_key = format!("Inventory_name_{}{}", slot_id, suffix);
        let count_key = format!("Inventory_count_{}{}", slot_id, suffix);

        // 如果不存在,插入空槽位
        data.entry(name_key.clone())
            .or_insert(Value::String("".to_string()));
        data.entry(count_key.clone())
            .or_insert(Value::Number(0.into()));
    }
}

pub fn ensure_quickslot_slots(data: &mut Map<String, Value>, suffix: &str) {
    const QUICKSLOT_RANGE: std::ops::Range<i32> = 0..10; // 快捷栏 ID 区间

    for slot_id in QUICKSLOT_RANGE {
        let name_key = format!("QuickSlot_name_{}{}", slot_id, suffix);
        let count_key = format!("QuickSlot_count_{}{}", slot_id, suffix);

        data.entry(name_key.clone())
            .or_insert(Value::String("".to_string()));
        data.entry(count_key.clone())
            .or_insert(Value::Number(0.into()));
    }
}
```

#### 2.3.3 宠物数据检测

**宠物列表:**

```rust
const PET_NAMES: [&str; 15] = [
    "Drako",
    "Arachy",
    "Gontar",
    "Slinki",
    "Perseus",
    "Mech",
    "Snowman",
    "BabyAshkore",
    "RainbowBasilisk",
    "Mati",
    "Onyx",
    "Daithir",
    "Vairmut",
    "Xordaraxus",
    "Eldriar",
];
```

**检测逻辑:**

```rust
// save_parser/pet.rs
pub fn detect_unlocked_pets(data: &Map<String, Value>, suffix: &str) -> Vec<String> {
    let mut unlocked_pets = Vec::new();

    for pet_name in PET_NAMES.iter() {
        // 检测是否存在宠物物品栏数据
        let inventory_key = format!("{}_name_0{}", pet_name, suffix);

        if data.contains_key(&inventory_key) {
            unlocked_pets.push(pet_name.to_string());
        }
    }

    unlocked_pets
}

pub fn ensure_pet_inventory(data: &mut Map<String, Value>, pet_name: &str, suffix: &str) {
    const PET_INVENTORY_RANGE: std::ops::Range<i32> = 0..16;

    for slot_id in PET_INVENTORY_RANGE {
        let name_key = format!("{}_name_{}{}", pet_name, slot_id, suffix);
        let count_key = format!("{}_count_{}{}", pet_name, slot_id, suffix);

        data.entry(name_key.clone())
            .or_insert(Value::String("".to_string()));
        data.entry(count_key.clone())
            .or_insert(Value::Number(0.into()));
    }
}
```

---

### 2.4 成就与任务模块

#### 2.4.1 成就数据库文件

**路径**: `src-tauri/database/achievements_database.json`

**结构示例**:

```json
[
  {
    "id": 1,
    "title": "Legendary Miner",
    "type": "break",
    "count": 100000,
    "requirement": "Break 100,000 blocks",
    "description": "You've broken an incredible amount of blocks!"
  },
  {
    "title": "Dragon Slayer",
    "type": "kill",
    "targetId": 48,
    "count": 25,
    "requirement": "Kill 25 Dragons",
    "description": "Defeat 25 powerful dragons"
  },
  {
    "title": "First Steps",
    "type": "story",
    "count": 1,
    "requirement": "Complete tutorial",
    "description": "Begin your adventure"
  }
]
```

**字段说明**:

- `id` (可选): 成就唯一标识
- `title`: 成就标题（用于匹配存档键名）
- `type`: 成就类型（`break`, `kill`, `craft`, `story` 等）
- `count`: 完成所需次数（count > 1 表示需要累积进度）
- `targetId` (可选): 目标物品/怪物 ID
- `requirement`: 成就要求描述（简短版）
- `description`: 成就详细说明

#### 2.4.2 每日任务检测逻辑

**任务数据模式**:

存档中每日任务由三个关联的键组成：

```json
{
  "Daily: {任务名}_{难度}": "时间戳",
  "Quest: {任务名}_{难度}": "状态",
  "Quest Complete: {任务名}_{难度}": 完成次数
}
```

**后端检测函数**:

```rust
#[tauri::command]
pub async fn check_daily_quest_count(
    data: Value,
    suffix: String
) -> Result<i32, String> {
    let obj = data.as_object()
        .ok_or("无效的存档数据格式")?;

    let mut total_completed = 0;

    // 统计所有 "Quest Complete: **_{suffix}" 的值
    for (key, value) in obj.iter() {
        if key.starts_with("Quest Complete: ") && key.ends_with(&suffix) {
            if let Some(count) = value.as_i64() {
                total_completed += count as i32;
            }
        }
    }

    Ok(total_completed)
}
```

---

### 2.5 Tauri 命令接口

#### 命令列表

```rust
// lib.rs
#[tauri::command]
async fn scan_encrypted_folder() -> Result<Vec<SaveFileInfo>, String> {
    file_handler::scanner::scan_chr_files()
}

#[tauri::command]
async fn import_save_file(source_path: String) -> Result<(), String> {
    file_handler::importer::copy_chr_to_encrypted_folder(&source_path)
}

// 每日任务相关命令
#[tauri::command]
async fn check_daily_quest_count(
    data: serde_json::Value,
    suffix: String
) -> Result<i32, String> {
    // 实现见 2.4.2 节
}

// 成就编辑相关命令
#[tauri::command]
async fn load_editable_achievements(
    data: serde_json::Value,
    suffix: String
) -> Result<Vec<EditableAchievement>, String> {
    // 实现见 1.7.7 节
}

#[tauri::command]
async fn decrypt_save_file(filename: String) -> Result<serde_json::Value, String> {
    // 1. 读取 EncryptedFile/{filename}
    let encrypted_content = std::fs::read_to_string(
        format!("EncryptedFile/{}", filename)
    ).map_err(|e| format!("读取文件失败: {}", e))?;

    // 2. 解密
    let decrypted_json = crypto::aes::decrypt_save(&encrypted_content)?;

    // 3. 解析 JSON
    let mut data: serde_json::Value = serde_json::from_str(&decrypted_json)
        .map_err(|e| format!("JSON 解析失败: {}", e))?;

    // 4. 数据补全 (针对所有难度后缀)
    for suffix in ["_creative", "_hardcore", "_survival", ""] {
        if let Some(obj) = data.as_object_mut() {
            save_parser::inventory::ensure_inventory_slots(obj, suffix);
            save_parser::inventory::ensure_quickslot_slots(obj, suffix);

            for pet in PET_NAMES.iter() {
                if save_parser::pet::is_pet_unlocked(obj, pet, suffix) {
                    save_parser::pet::ensure_pet_inventory(obj, pet, suffix);
                }
            }
        }
    }

    Ok(data)
}

#[tauri::command]
async fn encrypt_and_save(
    data: serde_json::Value,
    filename: String
) -> Result<(), String> {
    // 1. 序列化为 JSON 字符串
    let json_str = serde_json::to_string(&data)
        .map_err(|e| format!("JSON 序列化失败: {}", e))?;

    // 2. 加密
    let encrypted = crypto::aes::encrypt_save(&json_str)?;

    // 3. 写入文件
    std::fs::write(
        format!("EncryptedFile/{}", filename),
        encrypted
    ).map_err(|e| format!("写入文件失败: {}", e))?;

    Ok(())
}

#[tauri::command]
async fn get_default_save_path() -> Result<String, String> {
    // Windows: %USERPROFILE%\AppData\LocalLow\Mindblocks\Block Story\characters
    let home = std::env::var("USERPROFILE")
        .map_err(|_| "无法获取用户目录".to_string())?;

    let path = format!(
        r"{}\AppData\LocalLow\Mindblocks\Block Story\characters",
        home
    );

    if std::path::Path::new(&path).exists() {
        Ok(path)
    } else {
        Err("游戏存档目录不存在".to_string())
    }
}
```

#### 数据结构定义

```rust
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize)]
pub struct SaveFileInfo {
    pub filename: String,
    pub path: String,
    pub last_modified: u64, // Unix 时间戳
    pub file_size: u64,
}
```

---

### 2.6 错误处理策略

#### 错误类型定义

```rust
use thiserror::Error;

#[derive(Error, Debug)]
pub enum SaveEditorError {
    #[error("文件读取失败: {0}")]
    FileReadError(#[from] std::io::Error),

    #[error("解密失败: {0}")]
    DecryptionError(String),

    #[error("JSON 解析失败: {0}")]
    JsonParseError(#[from] serde_json::Error),

    #[error("Base64 解码失败: {0}")]
    Base64DecodeError(String),

    #[error("存档格式错误: {0}")]
    InvalidSaveFormat(String),
}

impl From<SaveEditorError> for String {
    fn from(err: SaveEditorError) -> Self {
        err.to_string()
    }
}
```

#### 错误传递到前端

```rust
#[tauri::command]
async fn decrypt_save_file(filename: String) -> Result<serde_json::Value, String> {
    decrypt_save_internal(filename)
        .map_err(|e| e.to_string()) // 转换为字符串返回给前端
}
```

---

## 三、数据交互流程

### 3.1 存档加载流程

```
用户双击存档列表中的存档
    ↓
前端调用: invoke('decrypt_save_file', { filename: 'save.chr' })
    ↓
后端读取 EncryptedFile/save.chr
    ↓
Base64 解码 → AES-256-CBC 解密 → JSON 解析
    ↓
数据补全 (物品栏/快捷栏/宠物物品栏)
    ↓
返回完整的 JSON 数据到前端
    ↓
前端解析 JSON:
  - 检测存在的难度模式
  - 渲染分页标签
  - 加载物品栏数据
  - 填充属性编辑器
```

### 3.2 存档保存流程

```
用户点击[保存]按钮
    ↓
前端从 Pinia Store 读取修改后的数据
    ↓
调用: invoke('encrypt_and_save', { data: modifiedData, filename: 'save.chr' })
    ↓
后端序列化 JSON → AES-256-CBC 加密 → Base64 编码
    ↓
覆盖写入 EncryptedFile/save.chr
    ↓
返回成功/失败消息到前端
    ↓
前端显示保存结果提示
```

### 3.3 物品修改流程

```
用户点击物品栏中的某个物品
    ↓
弹出编辑对话框 (显示物品名称、ID、数量)
    ↓
用户修改数量 → 点击[确认]
    ↓
前端更新 Pinia Store 中对应的数据:
  store.decryptedData[`Inventory_count_${slotId}${suffix}`] = newCount
    ↓
重新渲染物品栏表格
    ↓
(数据暂存在内存,直到用户点击[保存]才写入磁盘)
```

---

## 四、关键技术细节

### 4.1 物品 ID 编码规则

**32 位整数结构:**

```
┌─────────────────┬──────────────────┐
│   高 16 位       │    低 16 位       │
│  数据库类型      │    物品索引       │
└─────────────────┴──────────────────┘

数据库类型:
  0 = 方块 (blocks)
  1 = 工具/武器 (tools)
  2 = 消耗品 (consumables)
  4 = 其他 (other)

示例:
  65539 (0x00010003) = 数据库 1 (工具), 索引 3
```

**解析实现:**

```rust
pub fn decode_item_id(id: i32) -> (u16, u16) {
    let database_type = ((id >> 16) & 0xFFFF) as u16;
    let item_index = (id & 0xFFFF) as u16;
    (database_type, item_index)
}

pub fn encode_item_id(database_type: u16, item_index: u16) -> i32 {
    ((database_type as i32) << 16) | (item_index as i32)
}
```

### 4.2 物品数据库查询

**items_database.json 结构:**

```json
[
  {
    "id": 65539,
    "name": "Iron Hammer",
    "displayName": "铁锤",
    "type": "tool",
    "icon": "split_icons/Iron_Hammer.png"
  },
  {
    "id": 256,
    "name": "Stone",
    "displayName": "石头",
    "type": "block",
    "icon": "split_blocks_transparent/Stone.png"
  }
]
```

**前端查询逻辑:**

```javascript
// 从物品名称获取物品信息
function getItemByName(name) {
  return itemDatabase.find(item => item.name === name);
}

// 从物品 ID 获取物品信息
function getItemById(id) {
  return itemDatabase.find(item => item.id === id);
}
```

### 4.3 装备栏特殊布局

**装备栏槽位映射:**

装备栏共有 **7 个槽位**，ID 分别为 `0, 1, 2, 3, 4, 5, 7`（**注意：缺失第 6 位**）

```json
{
  "_name_0":"Amber Helmet",
  "_count_0":4180,
  "_data_0":0,
  "_name_1":"Amber Armor",
  "_count_1":5052,
  "_data_1":0,
  "_name_2":"Amber Pants",
  "_count_2":4552,
  "_data_2":0,
  "_name_3":"Aragog Eye",
  "_count_3":1,
  "_data_3":0,
  "_name_4":"My Precious",
  "_count_4":1117,
  "_data_4":0,
  "_name_5":"Angel Wings",
  "_count_5":1,
  "_data_5":0,
  "_name_7":"Amber Boots",
  "_count_7":3552,
  "_data_7":0
}
```

**槽位对应关系:**

| 槽位 ID | 装备类型   | 说明           |
| ------- | ---------- | -------------- |
| 0       | 头盔       | Helmet         |
| 1       | 胸甲       | Chestplate     |
| 2       | 护腿       | Leggings       |
| 3       | 项链       | Necklace       |
| 4       | 戒指       | Ring           |
| 5       | 交通工具   | Vehicle        |
| **7**   | **靴子**   | **Boots**      |

**重要说明:**

- 装备栏数据**不需要补全第 6 位**,这是游戏原始设计
- 在解析和保存时，跳过 ID=6 的槽位处理
- **JSON 序列化时必须保持紧凑格式**（冒号后无空格）：`"key":value` 而非 `"key": value`

**布局组件:**

```vue
<template>
  <div class="equipment-grid">
    <!-- 上排 4 个 -->
    <div class="equipment-row">
      <EquipmentSlot :slotId="0" label="头盔" />
      <EquipmentSlot :slotId="1" label="胸甲" />
      <EquipmentSlot :slotId="2" label="护腿" />
      <EquipmentSlot :slotId="7" label="靴子" />
    </div>

    <!-- 下排 3 个 -->
    <div class="equipment-row">
      <EquipmentSlot :slotId="4" label="戒指" />
      <EquipmentSlot :slotId="5" label="交通工具" />
      <EquipmentSlot :slotId="3" label="项链" />
    </div>
  </div>
</template>

<script setup>
// 装备栏槽位 ID 数组（不包含第 6 位）
const EQUIPMENT_SLOT_IDS = [0, 1, 2, 3, 4, 5, 7];

function getEquipmentData(slotId, difficulty) {
  const suffix = difficultyToSuffix(difficulty);
  const nameKey = `_name_${slotId}${suffix}`;
  const countKey = `_count_${slotId}${suffix}`;
  const dataKey = `_data_${slotId}${suffix}`;

  return {
    name: store.decryptedData[nameKey] || '',
    count: store.decryptedData[countKey] || 0,
    data: store.decryptedData[dataKey] || 0
  };
}
</script>

<style scoped>
.equipment-grid {
  display: flex;
  flex-direction: column;
  gap: 16px;
  align-items: center;
}

.equipment-row {
  display: flex;
  gap: 8px;
}
</style>
```

**装备栏数据补全逻辑（后端）:**

```rust
// save_parser/equipment.rs
pub fn ensure_equipment_slots(data: &mut Map<String, Value>, suffix: &str) {
    // 装备栏槽位 ID (不包含第 6 位)
    const EQUIPMENT_SLOT_IDS: [i32; 7] = [0, 1, 2, 3, 4, 5, 7];

    for slot_id in EQUIPMENT_SLOT_IDS {
        let name_key = format!("_name_{}{}", slot_id, suffix);
        let count_key = format!("_count_{}{}", slot_id, suffix);
        let data_key = format!("_data_{}{}", slot_id, suffix);

        // 如果不存在，插入空槽位
        data.entry(name_key.clone())
            .or_insert(Value::String("".to_string()));
        data.entry(count_key.clone())
            .or_insert(Value::Number(0.into()));
        data.entry(data_key.clone())
            .or_insert(Value::Number(0.into()));
    }
}
```

**JSON 序列化配置（后端）:**

```rust
// 确保 JSON 序列化时冒号后无空格（紧凑格式）
use serde_json::ser::{Formatter, CompactFormatter};

#[tauri::command]
async fn encrypt_and_save(
    data: serde_json::Value,
    filename: String
) -> Result<(), String> {
    // 使用紧凑格式序列化 JSON (无空格)
    let mut buf = Vec::new();
    let formatter = CompactFormatter;
    let mut ser = serde_json::Serializer::with_formatter(&mut buf, formatter);
    data.serialize(&mut ser)
        .map_err(|e| format!("JSON 序列化失败: {}", e))?;

    let json_str = String::from_utf8(buf)
        .map_err(|e| format!("UTF-8 编码失败: {}", e))?;

    // 加密
    let encrypted = crypto::aes::encrypt_save(&json_str)?;

    // 写入文件
    std::fs::write(
        format!("EncryptedFile/{}", filename),
        encrypted
    ).map_err(|e| format!("写入文件失败: {}", e))?;

    Ok(())
}
```

---

## 五、开发优先级与里程碑

### 阶段 1: 核心功能 (MVP)

- [ ] 后端加密模块移植 (AES-256-CBC)
- [ ] 存档扫描与导入功能
- [ ] 存档解密与 JSON 解析
- [ ] 物品栏数据补全逻辑
- [ ] 前端物品栏表格显示
- [ ] 基本属性编辑器

### 阶段 2: 增强功能

- [ ] 快捷栏与装备栏显示
- [ ] 宠物数据检测与编辑
- [ ] 物品查看器 (浏览所有物品)
- [ ] 拖拽导入存档
- [ ] 难度模式分页
- [ ] 每日任务一键重置功能
- [ ] 成就进度编辑器

### 阶段 3: 高级功能

- [ ] 刷怪箱编辑器
- [ ] 批量物品添加
- [ ] 存档备份与恢复
- [ ] 物品搜索与过滤
- [ ] 自定义 UI 主题

---

## 六、注意事项与安全提醒

### 6.1 加密密钥保护

⚠️ **绝对禁止修改** `KEY` 和 `IV` 常量值,这些值从游戏中提取,修改后将无法正常加密存档!

### 6.2 存档备份策略

在每次保存修改前,建议自动创建备份:

```rust
#[tauri::command]
async fn backup_save(filename: String) -> Result<(), String> {
    let source = format!("EncryptedFile/{}", filename);
    let backup = format!("EncryptedFile/{}.backup", filename);

    std::fs::copy(source, backup)
        .map_err(|e| format!("备份失败: {}", e))?;

    Ok(())
}
```

### 6.3 数据验证

在保存前验证关键数据的有效性:

```rust
pub fn validate_inventory_data(data: &Map<String, Value>) -> Result<(), String> {
    // 检查物品 ID 是否存在于数据库
    // 检查物品数量是否在合理范围 (0-9999)
    // 检查等级是否合法 (1-999)
    // ...
}
```

---

## 七、性能优化建议

### 7.1 物品贴图懒加载

```javascript
// 使用 Intersection Observer 实现可视区域懒加载
const observer = new IntersectionObserver((entries) => {
  entries.forEach(entry => {
    if (entry.isIntersecting) {
      const img = entry.target;
      img.src = img.dataset.src;
      observer.unobserve(img);
    }
  });
});
```

### 7.2 虚拟滚动

对于物品栏等长列表,使用虚拟滚动优化性能:

```vue
<template>
  <RecycleScroller
    :items="inventoryItems"
    :item-size="96"
    key-field="id"
  >
    <template #default="{ item }">
      <InventorySlot :item="item" />
    </template>
  </RecycleScroller>
</template>
```

---

## 八、测试策略

### 8.1 加密解密测试

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_decrypt_and_encrypt_round_trip() {
        let original = r#"{"Current Level": 120}"#;
        let encrypted = encrypt_save(original).unwrap();
        let decrypted = decrypt_save(&encrypted).unwrap();
        assert_eq!(original, decrypted);
    }
}
```

### 8.2 数据补全测试

```rust
#[test]
fn test_inventory_slot_completion() {
    let mut data = Map::new();
    ensure_inventory_slots(&mut data, "_survival");

    // 应该有 60 个槽位 (ID 4-63)
    assert_eq!(data.len(), 60 * 2); // name + count
    assert!(data.contains_key("Inventory_name_4_survival"));
}
```

---

## 附录: 开发环境配置

### 前端依赖

```json
{
  "dependencies": {
    "vue": "^3.3.0",
    "pinia": "^2.1.0",
    "element-plus": "^2.4.0",
    "@tauri-apps/api": "^2.0.0"
  },
  "devDependencies": {
    "@vitejs/plugin-vue": "^4.0.0",
    "vite": "^5.0.0"
  }
}
```

### 后端依赖

```toml
[dependencies]
tauri = { version = "2.0", features = ["shell-open"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
aes = "0.8"
block-modes = "0.9"
base64 = "0.21"
thiserror = "1.0"
```

---

本架构设计方案由本龙精心撰写,涵盖了从前端 UI 布局到后端加密实现的所有核心细节。如有疑问或需要进一步细化某个模块,请随时告知本龙! 🐉
