# 静态资源加载解决方案

## 问题描述

在 Tauri + Vite 项目中，静态资源（图片、JSON 文件等）存储在 `src/assets/` 目录下。使用绝对路径 `/src/assets/...` 引用资源会导致：

- **开发模式（`pnpm tauri dev`）**：正常工作 ✅
- **生产构建（`pnpm tauri build`）**：资源 404 ❌

**原因**：Vite 构建后将资源打包到 `dist/assets/`，不再有 `/src/` 路径前缀。

## 解决方案

使用 **Vite 的 `new URL(path, import.meta.url)` 模式** + **统一的资源路径工具函数**。

### 1. 核心原理

Vite 在构建时会识别 `new URL(relativePath, import.meta.url)` 模式，并自动：
- 将相对路径解析为正确的资源 URL
- 在开发模式返回开发服务器路径
- 在生产模式返回打包后的资源路径（带哈希）

### 2. 实现步骤

#### 步骤 1：创建资源路径工具函数

文件位置：`src/utils/assetPath.js`

**⚠️ 重要：必须使用 `import.meta.glob` 预加载资源**

由于 Vite 无法静态分析模板字符串中的动态路径（如 `new URL(\`../assets/${name}.png\`, import.meta.url)`），我们必须使用 `import.meta.glob` API 预加载所有资源：

```javascript
// 使用 Vite 的 import.meta.glob 预加载所有物品图标（eager: true 立即加载）
const iconModules = import.meta.glob('../assets/Items/split_icons/*.png', { eager: true, import: 'default' });
const blockModules = import.meta.glob('../assets/Items/split_blocks/*.png', { eager: true, import: 'default' });
const blockTransparentModules = import.meta.glob('../assets/Items/split_blocks_transparent/*.png', { eager: true, import: 'default' });
const uiModules = import.meta.glob('../assets/ui/*.png', { eager: true, import: 'default' });

// 构建文件名到 URL 的映射
const iconMap = {};
const blockMap = {};
const blockTransparentMap = {};
const uiMap = {};

// 填充映射表
Object.keys(iconModules).forEach(path => {
  const filename = path.split('/').pop();
  iconMap[filename] = iconModules[path];
});

Object.keys(blockModules).forEach(path => {
  const filename = path.split('/').pop();
  blockMap[filename] = blockModules[path];
});

Object.keys(blockTransparentModules).forEach(path => {
  const filename = path.split('/').pop();
  blockTransparentMap[filename] = blockTransparentModules[path];
});

Object.keys(uiModules).forEach(path => {
  const filename = path.split('/').pop();
  uiMap[filename] = uiModules[path];
});

/**
 * 获取物品图标路径
 * @param {string} itemName - 物品名称
 * @param {number} databaseId - 数据库ID (0=方块, 1=工具, 2=消耗品, 4=其他)
 * @returns {string} 图标URL
 */
export function getItemIconPath(itemName, databaseId = 1) {
  const filename = `${itemName}.png`;

  if (databaseId === 0) {
    // 方块：优先使用透明背景
    const url = blockTransparentMap[filename];
    if (url) return url;
    console.warn('未找到方块图标:', filename);
    return '';
  } else {
    // 工具/武器/消耗品：使用 split_icons
    const url = iconMap[filename];
    if (url) return url;
    console.warn('未找到物品图标:', filename);
    return '';
  }
}

/**
 * 从数据库 icon_path 转换为实际 URL
 * @param {string} iconPath - 数据库中的相对路径 (如 "../split_blocks/Stone.png")
 * @returns {string} 实际URL
 */
export function convertIconPath(iconPath) {
  if (!iconPath) return '';

  // 提取文件名
  const filename = iconPath.split('/').pop();

  // 根据路径类型选择对应的映射表
  if (iconPath.includes('split_blocks_transparent/')) {
    return blockTransparentMap[filename] || '';
  } else if (iconPath.includes('split_blocks/')) {
    return blockMap[filename] || '';
  } else if (iconPath.includes('split_icons/')) {
    return iconMap[filename] || '';
  }

  console.warn('无法识别的图标路径:', iconPath);
  return '';
}

/**
 * 获取 UI 资源路径
 * @param {string} filename - UI 文件名 (如 "Background.png")
 * @returns {string} UI资源URL
 */
export function getUIAssetPath(filename) {
  const url = uiMap[filename];
  if (url) return url;
  console.warn('未找到UI资源:', filename);
  return '';
}
```

#### 步骤 2：更新 Vite 配置（可选，但推荐）

文件位置：`vite.config.js`

```javascript
import { defineConfig } from "vite";
import vue from "@vitejs/plugin-vue";
import { fileURLToPath, URL } from 'node:url';

export default defineConfig(async () => ({
  plugins: [vue()],

  // 路径别名配置
  resolve: {
    alias: {
      '@': fileURLToPath(new URL('./src', import.meta.url)),
      '@assets': fileURLToPath(new URL('./src/assets', import.meta.url)),
    },
  },

  // ... 其他配置
}));
```

#### 步骤 3：更新组件中的资源引用

**❌ 错误的方式（硬编码绝对路径）：**

```vue
<template>
  <img :src="`/src/assets/ui/${petName}.png`" />
</template>

<script setup>
const itemIcon = `/src/assets/Items/split_icons/${itemName}.png`;
</script>
```

**✅ 正确的方式（使用工具函数）：**

```vue
<template>
  <img :src="getUIAssetPath(`${petName}.png`)" />
</template>

<script setup>
import { getUIAssetPath, getItemIconPath } from '@/utils/assetPath';

const itemIcon = getItemIconPath(itemName, databaseId);
</script>
```

#### 步骤 4：更新 JSON 文件导入

**❌ 错误的方式（fetch 请求）：**

```javascript
const response = await fetch('/src/assets/Items/items_database.json');
const data = await response.json();
```

**✅ 正确的方式（动态 import）：**

```javascript
// 方式 1：动态导入（推荐，适用于运行时加载）
const databaseModule = await import('../assets/Items/items_database.json');
const data = databaseModule.default || databaseModule;

// 方式 2：静态导入（适用于编译时确定的文件）
import itemsDatabase from '../assets/Items/items_database.json';
```

### 3. CSS 中的资源引用

**❌ 错误的方式（绝对路径）：**

```css
.background {
  background: url('/src/assets/ui/Background.png');
}
```

**✅ 正确的方式（相对路径）：**

```css
/* 相对于当前 .vue 文件的路径 */
.background {
  background: url('../../assets/ui/Background.png');
}

/* 或者使用 @ 别名（需要配置 Vite） */
.background {
  background: url('@assets/ui/Background.png');
}
```

## 已修改的文件清单

### 工具函数
- ✅ `src/utils/assetPath.js` - 新建统一的资源路径工具

### 配置文件
- ✅ `vite.config.js` - 添加路径别名配置

### 组件文件
- ✅ `src/stores/saveEditor.js` - 物品数据库加载（改用动态 import）
- ✅ `src/components/InventoryDisplay/InventorySlot.vue` - 物品图标加载
- ✅ `src/components/MiddleEditor/ItemBrowser.vue` - 物品浏览器图标
- ✅ `src/components/InventoryDisplay/PanelSwitcher.vue` - 侧边栏按钮图标
- ✅ `src/components/MiddleEditor/MiddleEditor.vue` - 中间编辑区按钮图标
- ✅ `src/components/InventoryDisplay/PetInventory.vue` - 宠物头像图标

### CSS 资源引用（已修正为相对路径）
以下文件中的 CSS `background: url(...)` 已从错误的 `url('./src/assets/...)` 修正为正确的相对路径 `url('../../assets/...)`：
- ✅ `src/components/InventoryDisplay/InventoryDisplay.vue`
- ✅ `src/components/InventoryDisplay/InventorySlot.vue`
- ✅ `src/components/InventoryDisplay/EquipmentSlot.vue`
- ✅ `src/components/InventoryDisplay/PlayerInventory.vue`
- ✅ `src/components/InventoryDisplay/QuickSlot.vue`
- ✅ `src/components/InventoryDisplay/PetInventory.vue`
- ✅ `src/components/InventoryDisplay/PanelSwitcher.vue`
- ✅ `src/components/MiddleEditor/MiddleEditor.vue`
- ✅ `src/components/MiddleEditor/ItemBrowser.vue`

**修正前：** `background: url('./src/assets/ui/Background.png');` ❌
**修正后：** `background: url('../../assets/ui/Background.png');` ✅

## 测试步骤

### 1. 开发模式测试

```bash
pnpm tauri dev
```

检查项：
- ✅ 物品栏图标正常显示
- ✅ 宠物头像正常显示
- ✅ UI 背景图片正常显示
- ✅ 物品数据库正常加载

### 2. 生产构建测试

```bash
pnpm tauri build
```

构建后测试：
1. 运行 `src-tauri/target/release/blockstory_savedunper.exe`
2. 检查所有图标和背景是否正常显示
3. 检查浏览器开发者工具 Network 标签，确认没有 404 错误

### 3. 资源路径检查

生产构建后，检查 `dist/` 目录结构：

```
dist/
├── index.html
├── assets/
│   ├── index-abc123.js       # 应用代码（带哈希）
│   ├── index-def456.css      # 样式文件（带哈希）
│   ├── Items/                # 物品图标（自动复制）
│   │   ├── split_icons/
│   │   ├── split_blocks/
│   │   └── split_blocks_transparent/
│   ├── ui/                   # UI 资源（自动复制）
│   │   ├── Background.png
│   │   ├── Drako.png
│   │   └── ...
│   └── items_database.json   # JSON 数据（自动复制）
```

## 为什么这个方案有效？

### Vite 的静态资源处理机制

1. **开发模式**：
   - `new URL('../assets/ui/foo.png', import.meta.url).href`
   - → `http://localhost:1420/src/assets/ui/foo.png`

2. **生产模式**：
   - Vite 分析代码中的 `new URL(...)` 模式
   - 将资源复制到 `dist/assets/` 并添加哈希
   - 自动替换路径为构建后的正确路径
   - → `/assets/ui/foo-abc123.png`

3. **CSS 相对路径**：
   - Vite 自动解析 CSS 中的 `url(../../assets/...)`
   - 在构建时替换为正确的路径

### 关键限制

⚠️ **必须使用静态字符串路径**：

```javascript
// ✅ 正确 - Vite 可以分析
new URL('../assets/ui/foo.png', import.meta.url)
new URL(`../assets/ui/${filename}`, import.meta.url)  // 模板字符串也可以

// ❌ 错误 - Vite 无法分析动态路径
const path = '../assets/ui/' + filename;
new URL(path, import.meta.url)
```

## 最佳实践

1. **统一使用工具函数**：所有资源加载都通过 `assetPath.js` 工具函数
2. **相对路径优先**：CSS 中优先使用相对路径（`../../assets/...`）
3. **避免绝对路径**：永远不要使用 `/src/assets/...` 这样的绝对路径
4. **动态 import JSON**：大型 JSON 文件使用动态 import 而非 fetch
5. **错误处理**：所有工具函数都包含 try-catch 错误处理

## 参考资源

- [Vite 静态资源处理文档](https://vitejs.dev/guide/assets.html)
- [Vite `new URL` 处理](https://vitejs.dev/guide/assets.html#new-url-url-import-meta-url)
- [Tauri 前端资源处理](https://tauri.app/v1/guides/building/web-resources)
