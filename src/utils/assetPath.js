/**
 * 资源路径工具函数
 * 用于在开发和生产环境中正确加载静态资源
 *
 * 使用 import.meta.glob 预加载所有资源，解决 Vite 构建时的动态路径问题
 */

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
 * @param {{ silent?: boolean }} [options]
 * @returns {string} UI资源URL
 */
export function getUIAssetPath(filename, { silent = false } = {}) {
  const url = uiMap[filename];
  if (url) return url;
  if (!silent) {
    console.warn('未找到UI资源:', filename);
  }
  return '';
}

/**
 * 解析宠物图标路径：
 * 1. 优先使用 src/assets/ui/{petName}.png（保留已有高清 UI 头像）
 * 2. 自动回退到原始物品表导出的 split_icons 图标（新宠物无需手动拷贝图标到 ui/）
 * 3. 再按精灵名或宠物名在 split_icons 中查找
 * 4. 最终回退到默认玩家属性图标
 *
 * @param {string} petName - 宠物存档键名（如 "Drako", "Narwhal"）
 * @param {string} [fallbackIconPath] - 原始数据表中的 icon_path（如 "../split_icons/Narwhal.png"）
 * @param {string} [fallbackSpriteName] - 原始数据表中的 icon_sprite（如 "Undead Dragon"）
 * @returns {string} 图标 URL
 */
export function resolvePetIconPath(petName, fallbackIconPath = '', fallbackSpriteName = '') {
  if (petName && uiMap[`${petName}.png`]) {
    return uiMap[`${petName}.png`];
  }

  if (fallbackIconPath) {
    const resolved = convertIconPath(fallbackIconPath);
    if (resolved) return resolved;
  }

  if (fallbackSpriteName && iconMap[`${fallbackSpriteName}.png`]) {
    return iconMap[`${fallbackSpriteName}.png`];
  }

  if (petName && iconMap[`${petName}.png`]) {
    return iconMap[`${petName}.png`];
  }

  return uiMap['PlayerProperties.png'] || '';
}
