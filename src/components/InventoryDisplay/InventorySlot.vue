<template>
  <div
    class="inventory-slot"
    :class="{ 'has-item': hasItem, 'disabled': disabled }"
    @mouseenter="handleMouseEnter"
    @mouseleave="handleMouseLeave"
  >
    <!-- 物品图标 -->
    <img
      v-if="itemIcon && !imageError"
      :src="itemIcon"
      class="item-icon"
      alt=""
      @error="handleImageError"
    />

    <!-- 缺失图标占位符 -->
    <div v-else-if="hasItem && imageError" class="item-placeholder">
      <div class="placeholder-text">?</div>
    </div>

    <!-- 物品数量 -->
    <span v-if="itemCount > 1" class="item-count">
      {{ itemCount }}
    </span>

    <!-- Tooltip 提示 -->
    <div v-if="showTooltip && hasItem" class="tooltip">
      <div class="tooltip-name">{{ itemDisplayName }}</div>
      <div class="tooltip-info">ID: {{ itemId }}</div>
      <div class="tooltip-info" v-if="itemType">类型: {{ itemType }}</div>
      <div v-if="imageError" class="tooltip-warning">⚠️ 图标缺失</div>
    </div>
  </div>
</template>

<script setup>
import { ref, computed } from 'vue';
import { useSaveEditorStore } from '../../stores/saveEditor';

const props = defineProps({
  // 物品名称(存档中的英文名)
  itemName: {
    type: String,
    default: ''
  },
  // 物品数量
  itemCount: {
    type: Number,
    default: 0
  },
  // 是否禁用
  disabled: {
    type: Boolean,
    default: false
  }
});

const store = useSaveEditorStore();
const showTooltip = ref(false);
const imageError = ref(false);

// 判断是否有物品
const hasItem = computed(() => {
  return props.itemName && props.itemName.trim() !== '';
});

// 从物品数据库查找物品信息
const itemInfo = computed(() => {
  if (!hasItem.value || !store.itemDatabase || store.itemDatabase.length === 0) {
    return null;
  }

  // 在物品数据库中查找匹配的物品(根据英文名)
  return store.itemDatabase.find(item =>
    item.name_en === props.itemName
  );
});

// 物品贴图路径
const itemIcon = computed(() => {
  if (!itemInfo.value || imageError.value) return null;

  // 优先使用数据库中的 icon_path
  if (itemInfo.value.icon_path) {
    // 处理相对路径,转换为实际资源路径
    const iconPath = itemInfo.value.icon_path
      .replace('../split_blocks/', '/src/assets/Items/split_blocks/')
      .replace('../split_blocks_transparent/', '/src/assets/Items/split_blocks_transparent/')
      .replace('../split_icons/', '/src/assets/Items/split_icons/');

    return iconPath;
  }

  // 回退方案:根据 databaseID 和物品名称构建路径
  const databaseId = itemInfo.value.databaseID;

  if (databaseId === 0) {
    // 方块: 优先使用透明背景
    return `/src/assets/Items/split_blocks_transparent/${props.itemName}.png`;
  } else {
    // 工具/武器/消耗品: 使用 split_icons
    return `/src/assets/Items/split_icons/${props.itemName}.png`;
  }
});

// 物品显示名称(中文)
const itemDisplayName = computed(() => {
  return itemInfo.value?.name_zh || props.itemName || '未知物品';
});

// 物品 ID
const itemId = computed(() => {
  return itemInfo.value?.id ?? '未知';
});

// 物品类型
const itemType = computed(() => {
  if (!itemInfo.value) return '';

  const typeMap = {
    0: '方块',
    1: '工具/武器',
    2: '消耗品',
    4: '其他'
  };

  return typeMap[itemInfo.value.databaseID] || '未知';
});

function handleMouseEnter() {
  if (hasItem.value) {
    showTooltip.value = true;
  }
}

function handleMouseLeave() {
  showTooltip.value = false;
}

function handleImageError(event) {
  // 尝试第二次加载(如果是透明方块,尝试普通方块)
  const currentSrc = event.target.src;

  if (currentSrc.includes('split_blocks_transparent') && !imageError.value) {
    // 尝试使用非透明版本
    event.target.src = currentSrc.replace('split_blocks_transparent', 'split_blocks');
    return;
  }

  // 完全失败,不再显示图标
  imageError.value = true;

  // 只在开发环境输出警告,避免生产环境控制台刷屏
  if (import.meta.env.DEV) {
    console.warn(`物品图标缺失: ${props.itemName}`);
  }
}
</script>

<style scoped>
.inventory-slot {
  width: 96px;
  height: 96px;
  background: url('@/assets/ui/InventorySlot.png') center/contain no-repeat;
  position: relative;
  display: flex;
  align-items: center;
  justify-content: center;
  box-sizing: border-box;
  cursor: default;
  transition: all 0.2s;
  flex-shrink: 0;
}

.inventory-slot.has-item {
  cursor: pointer;
}

.inventory-slot.has-item:hover {
  filter: brightness(1.2);
  transform: scale(1.05);
}

.inventory-slot.disabled {
  opacity: 0.5;
  cursor: not-allowed;
  pointer-events: none;
}

.item-icon {
  position: absolute;
  top: 50%;
  left: 50%;
  transform: translate(-50%, -50%);
  width: 64px;
  height: 64px;
  object-fit: contain;
  z-index: 3;
  pointer-events: none;
}

.item-count {
  position: absolute;
  bottom: 6px;
  right: 8px;
  color: white;
  font-weight: bold;
  font-size: 16px;
  text-shadow:
    2px 2px 2px black,
    -1px -1px 1px black,
    1px -1px 1px black,
    -1px 1px 1px black;
  z-index: 4;
  pointer-events: none;
  line-height: 1;
}

/* Tooltip 样式 */
.tooltip {
  position: absolute;
  top: -10px;
  left: 50%;
  transform: translate(-50%, -100%);
  background: rgba(0, 0, 0, 0.9);
  border: 2px solid #666;
  border-radius: 8px;
  padding: 8px 12px;
  min-width: 150px;
  white-space: nowrap;
  z-index: 1000;
  pointer-events: none;
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.5);
}

.tooltip-name {
  color: #ffd700;
  font-weight: bold;
  font-size: 16px;
  margin-bottom: 4px;
  text-align: center;
}

.tooltip-info {
  color: #aaa;
  font-size: 13px;
  text-align: center;
  line-height: 1.4;
}

.tooltip-warning {
  color: #ff9800;
  font-size: 12px;
  text-align: center;
  margin-top: 4px;
  font-style: italic;
}

/* 缺失图标占位符 */
.item-placeholder {
  position: absolute;
  top: 50%;
  left: 50%;
  transform: translate(-50%, -50%);
  width: 64px;
  height: 64px;
  display: flex;
  align-items: center;
  justify-content: center;
  background: rgba(200, 200, 200, 0.2);
  border: 2px dashed rgba(200, 200, 200, 0.4);
  border-radius: 8px;
  z-index: 3;
}

.placeholder-text {
  font-size: 32px;
  font-weight: bold;
  color: rgba(200, 200, 200, 0.6);
  user-select: none;
}
</style>
