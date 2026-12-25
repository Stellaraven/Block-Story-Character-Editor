<template>
  <div
    class="inventory-slot"
    :class="[
      {
        'has-item': hasItem,
        'disabled': disabled,
        'is-drag-active': isDragging
      },
      previewMode ? `preview-${previewMode}` : ''
    ]"
    :draggable="canDrag"
    @mouseenter="handleMouseEnter"
    @mouseleave="handleMouseLeave"
  >
    <!-- 物品图标 -->
    <img
      v-if="itemIcon && !imageError"
      :src="itemIcon"
      class="item-icon"
      alt=""
      draggable="false"
      @error="handleImageError"
    />

    <!-- 缺失图标占位符 -->
    <div v-else-if="hasItem && imageError" class="item-placeholder">
      <div class="placeholder-text">?</div>
    </div>

    <!-- 物品数量 - 支持双击编辑 -->
    <span
      v-if="itemCount > 0"
      ref="countInputRef"
      class="item-count"
      :contenteditable="isEditingCount"
      @dblclick="startEditCount"
      @blur="saveCount"
      @keydown.enter.prevent="saveCount"
      @keydown.esc.prevent="cancelEdit"
      @input="handleCountInput"
    >{{ itemCount }}</span>

    <!-- Tooltip 提示 - 使用 Teleport 传送到 body 并自动适配视口边界与文本宽度 -->
    <Teleport to="body">
      <div
        v-if="showTooltip && hasItem"
        ref="tooltipRef"
        class="tooltip"
        :style="tooltipPosition"
      >
        <div class="tooltip-name">{{ itemDisplayName }}</div>
        <div class="tooltip-info">{{ t('inventory.slotTooltip.id', { id: itemId }) }}</div>
        <div class="tooltip-info" v-if="itemType">
          {{ t('inventory.slotTooltip.type', { type: itemType }) }}
        </div>
        <div class="tooltip-info" v-if="shouldShowData">
          {{ t('inventory.slotTooltip.data', { data: itemData }) }}
          <span v-if="mobDisplayName" class="tooltip-mob-info">({{ mobDisplayName }})</span>
        </div>
        <div v-if="imageError" class="tooltip-warning">
          {{ t('inventory.slotTooltip.missingIcon') }}
        </div>
      </div>
    </Teleport>
  </div>
</template>

<script setup>
import { ref, computed, reactive, watch, nextTick } from 'vue';
import { useInventoryDrag } from '../../composables/useInventoryDrag';
import { useI18n } from '../../i18n';
import { convertIconPath, getItemIconPath } from '../../utils/assetPath';
import { getItemByName, getMobById, isSpawnerItem } from '../../data/gameData';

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
  // 物品数据（如刷怪箱的怪物 ID）
  itemData: {
    type: Number,
    default: null
  },
  // 是否禁用
  disabled: {
    type: Boolean,
    default: false
  },
  // 是否允许拖出该槽位（装备栏保持禁用）
  draggable: {
    type: Boolean,
    default: false
  },
  // 拖拽预览状态: null | 'dragging-source' | 'swap-source' | 'swap-target' | 'replace-target' | 'delete-source'
  previewMode: {
    type: String,
    default: null
  },
  // 槽位标识符 (用于拖拽交换)
  slotKey: {
    type: String,
    default: ''
  }
});

const emit = defineEmits(['update-count']);

const { isDragging } = useInventoryDrag();
const { t, isEn, pickFromLocaleMap } = useI18n();
const showTooltip = ref(false);
const tooltipRef = ref(null);
const imageError = ref(false);
const tooltipPosition = reactive({
  position: 'fixed',
  left: '0px',
  top: '0px'
});

// 数量编辑相关
const isEditingCount = ref(false);
const countInputRef = ref(null);

// 判断是否有物品
const hasItem = computed(() => {
  return props.itemName && props.itemName.trim() !== '';
});

// 仅当槽位允许拖拽、存在物品且未处于编辑数量状态时才允许开始拖拽；
// 拖拽进行中保持源槽位的 draggable 属性稳定，避免预览目标为空格时翻转属性
const canDrag = computed(() => {
  if (!props.draggable || props.disabled || isEditingCount.value) return false;
  if (
    props.previewMode === 'dragging-source' ||
    props.previewMode === 'swap-source' ||
    props.previewMode === 'delete-source'
  ) {
    return true;
  }
  return hasItem.value;
});

// 槽位物品变化（含交换预览切换）时重置图标加载错误状态
watch(
  () => props.itemName,
  () => {
    imageError.value = false;
  }
);

// 拖拽期间自动隐藏 Tooltip，避免悬浮窗遮挡交换预览
watch(isDragging, (active) => {
  if (active) {
    showTooltip.value = false;
  }
});

// 从编译期物品索引按 O(1) 查找物品信息
const itemInfo = computed(() => {
  if (!hasItem.value) {
    return null;
  }
  return getItemByName(props.itemName);
});

// 物品贴图路径 - 使用统一的资源路径工具函数
const itemIcon = computed(() => {
  if (!itemInfo.value || imageError.value) return null;

  // 优先使用数据库中的 icon_path
  if (itemInfo.value.icon_path) {
    return convertIconPath(itemInfo.value.icon_path);
  }

  // 回退方案：根据 databaseID 和物品名称构建路径
  const databaseId = itemInfo.value.databaseID;
  return getItemIconPath(props.itemName, databaseId);
});

// 物品显示名称（优先读取游戏导出的五语言 names 字典）
const itemDisplayName = computed(() => {
  if (!itemInfo.value) {
    return props.itemName || t('inventory.slotTooltip.unknownItem');
  }
  return pickFromLocaleMap(
    itemInfo.value.names,
    itemInfo.value.name_zh,
    itemInfo.value.name_en
  );
});

// 物品 ID
const itemId = computed(() => {
  return itemInfo.value?.id ?? t('inventory.slotTooltip.unknown');
});

// 物品类型
const itemType = computed(() => {
  if (!itemInfo.value) return '';

  const typeKeyMap = {
    0: 'inventory.itemTypes.block',
    1: 'inventory.itemTypes.tool',
    2: 'inventory.itemTypes.consumable',
    4: 'inventory.itemTypes.other'
  };

  return t(typeKeyMap[itemInfo.value.databaseID] || 'inventory.itemTypes.unknown');
});

// 怪物信息（如果物品是刷怪箱且有 data 字段，按 O(1) 索引查找）
const mobInfo = computed(() => {
  if (props.itemData === null || props.itemData === undefined) return null;
  return getMobById(props.itemData);
});

const mobDisplayName = computed(() => {
  if (!mobInfo.value) return '';
  const localized = pickFromLocaleMap(
    mobInfo.value.display_names,
    mobInfo.value.display_name_zh,
    mobInfo.value.display_name_en
  );
  if (!isEn.value && localized && localized !== mobInfo.value.display_name_en) {
    return `${localized} / ${mobInfo.value.display_name_en}`;
  }
  return localized || mobInfo.value.display_name_en;
});

// 判断是否应该显示 data 字段（只有刷怪箱物品才显示）
const shouldShowData = computed(() => {
  if (props.itemData === null || props.itemData === undefined) return false;
  if (!props.itemName) return false;
  return isSpawnerItem(props.itemName);
});

function positionTooltipNearSlot(rect) {
  const margin = 12;
  const gap = 10;
  const el = tooltipRef.value;
  const width = el?.offsetWidth || 180;
  const height = el?.offsetHeight || 90;

  let left = rect.left + rect.width / 2 - width / 2;
  left = Math.max(margin, Math.min(left, window.innerWidth - width - margin));

  let top = rect.top - height - gap;
  if (top < margin) {
    top = Math.min(rect.bottom + gap, window.innerHeight - height - margin);
  }

  tooltipPosition.left = `${Math.round(left)}px`;
  tooltipPosition.top = `${Math.round(top)}px`;
}

function handleMouseEnter(event) {
  if (hasItem.value && !isDragging.value) {
    const rect = event.currentTarget.getBoundingClientRect();
    showTooltip.value = true;
    positionTooltipNearSlot(rect);
    nextTick(() => {
      if (showTooltip.value) {
        positionTooltipNearSlot(rect);
      }
    });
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

// ========== 数量编辑功能 ==========

// 开始编辑数量
function startEditCount() {
  if (!hasItem.value || props.disabled) return;

  isEditingCount.value = true;
  showTooltip.value = false; // 编辑时隐藏 tooltip

  // 等待 DOM 更新后聚焦输入框
  setTimeout(() => {
    if (countInputRef.value) {
      countInputRef.value.focus();
      countInputRef.value.select(); // 选中全部文本
    }
  }, 50);
}

// 保存数量
function saveCount(event) {
  const newValue = parseInt(event.target.textContent);

  // 验证输入
  if (isNaN(newValue) || newValue < 1) {
    // 无效输入，恢复原值
    event.target.textContent = props.itemCount;
  } else {
    // 通知父组件更新数量
    emit('update-count', {
      slotKey: props.slotKey,
      newCount: newValue
    });
  }

  isEditingCount.value = false;
}

// 取消编辑
function cancelEdit(event) {
  event.target.textContent = props.itemCount;
  isEditingCount.value = false;
}

// 限制只能输入数字
function handleCountInput(event) {
  const text = event.target.textContent;
  // 移除所有非数字字符
  const numbersOnly = text.replace(/\D/g, '');

  if (text !== numbersOnly) {
    event.target.textContent = numbersOnly;
    // 将光标移到末尾
    const range = document.createRange();
    const sel = window.getSelection();
    range.selectNodeContents(event.target);
    range.collapse(false);
    sel.removeAllRanges();
    sel.addRange(range);
  }
}

</script>

<style scoped>
.inventory-slot {
  width: 96px;
  height: 96px;
  background: url('../../assets/ui/InventorySlot.png') center/contain no-repeat;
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

/* 拖拽进行中禁用数量文本的指针响应，避免悬停经过子节点时触发 dragleave 闪烁 */
.inventory-slot.is-drag-active .item-count {
  pointer-events: none;
}

/* 拖拽中但尚未悬停到目标格：原格子半透明提示 */
.inventory-slot.preview-dragging-source {
  opacity: 0.45;
  outline: 2px dashed rgba(255, 255, 255, 0.7);
  outline-offset: -3px;
}

/* 两格交换预览：原格子（展示目标格子的物品） */
.inventory-slot.preview-swap-source {
  outline: 3px dashed #ffd700;
  outline-offset: -3px;
  box-shadow: inset 0 0 14px rgba(255, 215, 0, 0.4), 0 0 10px rgba(255, 215, 0, 0.5);
  border-radius: 6px;
}

.inventory-slot.preview-swap-source .item-icon,
.inventory-slot.preview-swap-source .item-count {
  opacity: 0.85;
}

/* 两格交换预览：目标格子（展示被拖拽的物品） */
.inventory-slot.preview-swap-target {
  outline: 3px solid #2afc00;
  outline-offset: -3px;
  box-shadow: inset 0 0 14px rgba(42, 252, 0, 0.35), 0 0 14px rgba(42, 252, 0, 0.65);
  border-radius: 6px;
  transform: scale(1.04);
  z-index: 2;
}

.inventory-slot.preview-swap-target .item-icon,
.inventory-slot.preview-swap-target .item-count {
  opacity: 0.9;
}

/* 从中间栏拖入目录物品时的目标格替换预览 */
.inventory-slot.preview-replace-target {
  outline: 3px solid #409eff;
  outline-offset: -3px;
  box-shadow: inset 0 0 14px rgba(64, 158, 255, 0.4), 0 0 14px rgba(64, 158, 255, 0.7);
  border-radius: 6px;
  transform: scale(1.04);
  z-index: 2;
}

.inventory-slot.preview-replace-target .item-icon,
.inventory-slot.preview-replace-target .item-count {
  opacity: 0.88;
}

/* 拖入中间栏删除区时的源格子待删除提示 */
.inventory-slot.preview-delete-source {
  opacity: 0.45;
  outline: 3px dashed #ff4d4f;
  outline-offset: -3px;
  box-shadow: inset 0 0 16px rgba(255, 77, 79, 0.45);
  border-radius: 6px;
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
  pointer-events: auto;
  line-height: 1;
  cursor: text;
  user-select: none;
  min-width: 20px;
  text-align: right;
  padding: 2px 4px;
  border-radius: 4px;
  transition: background-color 0.2s;
}

/* 编辑模式下的样式 */
.item-count[contenteditable="true"] {
  background-color: rgba(255, 255, 255, 0.2);
  outline: 2px solid #ffd700;
  user-select: text;
  caret-color: white;
}

/* Tooltip 样式 - 通过 Teleport 渲染到 body，按各语言文本自动伸缩宽度并防裁剪 */
.tooltip {
  background: url('../../assets/ui/semiop.png') center/cover;
  border: 2px solid #666;
  border-radius: 8px;
  padding: 8px 12px;
  width: max-content;
  min-width: 150px;
  max-width: min(360px, calc(100vw - 24px));
  white-space: normal;
  word-break: break-word;
  overflow-wrap: break-word;
  z-index: 9999;
  pointer-events: none;
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.5);
}

.tooltip-name {
  color: #09ff00;
  font-weight: bold;
  font-size: 16px;
  margin-bottom: 4px;
  text-align: center;
}

.tooltip-info {
  color: #ffffff;
  font-size: 13px;
  text-align: center;
  line-height: 1.4;
}

.tooltip-mob-info {
  color: #ffd700;
  font-weight: bold;
  margin-left: 4px;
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
