<template>
  <div
    class="inventory-slot"
    :class="{ 'has-item': hasItem, 'disabled': disabled, 'dragging': isDragging }"
    :draggable="hasItem && !disabled"
    @mouseenter="handleMouseEnter"
    @mouseleave="handleMouseLeave"
    @dragstart="handleDragStart"
    @dragend="handleDragEnd"
    @dragover.prevent="handleDragOver"
    @drop="handleDrop"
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

    <!-- Tooltip 提示 - 使用 Teleport 传送到 body -->
    <Teleport to="body">
      <div
        v-if="showTooltip && hasItem"
        class="tooltip"
        :style="tooltipPosition"
      >
        <div class="tooltip-name">{{ itemDisplayName }}</div>
        <div class="tooltip-info">ID: {{ itemId }}</div>
        <div class="tooltip-info" v-if="itemType">类型: {{ itemType }}</div>
        <div v-if="imageError" class="tooltip-warning">⚠️ 图标缺失</div>
      </div>
    </Teleport>

    <!-- 拖拽时跟随鼠标的虚化图标 - 使用 Teleport 传送到 body -->
    <Teleport to="body">
      <div
        v-if="isDragging && dragFollowIcon.show"
        class="drag-follow-icon"
        :style="dragFollowIcon.position"
      >
        <img
          v-if="itemIcon && !imageError"
          :src="itemIcon"
          class="drag-icon-image"
          alt=""
        />
        <div v-else class="drag-icon-placeholder">?</div>
        <span v-if="itemCount > 0" class="drag-icon-count">{{ itemCount }}</span>
      </div>
    </Teleport>
  </div>
</template>

<script setup>
import { ref, computed, reactive } from 'vue';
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
  },
  // 槽位标识符 (用于拖拽交换)
  slotKey: {
    type: String,
    default: ''
  }
});

const emit = defineEmits(['update-count', 'swap-items']);

const store = useSaveEditorStore();
const showTooltip = ref(false);
const imageError = ref(false);
const tooltipPosition = reactive({
  position: 'fixed',
  left: '0px',
  top: '0px',
  transform: 'translate(-50%, -100%)'
});

// 数量编辑相关
const isEditingCount = ref(false);
const countInputRef = ref(null);

// 拖拽相关
const isDragging = ref(false);
const dragFollowIcon = reactive({
  show: false,
  position: {
    position: 'fixed',
    left: '0px',
    top: '0px',
    pointerEvents: 'none',
    transform: 'translate(-50%, -50%)',
    zIndex: 10000
  }
});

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

function handleMouseEnter(event) {
  if (hasItem.value) {
    // 计算 tooltip 的绝对位置
    const rect = event.currentTarget.getBoundingClientRect();
    tooltipPosition.left = `${rect.left + rect.width / 2}px`;
    tooltipPosition.top = `${rect.top - 10}px`;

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

// ========== 拖拽功能 ==========

// 鼠标移动处理函数
function handleDragMove(event) {
  if (isDragging.value && dragFollowIcon.show) {
    dragFollowIcon.position.left = `${event.clientX}px`;
    dragFollowIcon.position.top = `${event.clientY}px`;
  }
}

// 开始拖拽
function handleDragStart(event) {
  if (!hasItem.value || props.disabled) {
    event.preventDefault();
    return;
  }

  isDragging.value = true;
  showTooltip.value = false; // 拖拽时隐藏 tooltip

  // 设置拖拽数据
  event.dataTransfer.effectAllowed = 'move';
  event.dataTransfer.setData('slotKey', props.slotKey);
  event.dataTransfer.setData('itemName', props.itemName);
  event.dataTransfer.setData('itemCount', props.itemCount.toString());

  // 隐藏原生拖拽图像（使用透明 1x1 像素图片）
  const emptyImage = new Image();
  emptyImage.src = 'data:image/gif;base64,R0lGODlhAQABAIAAAAAAAP///yH5BAEAAAAALAAAAAABAAEAAAIBRAA7';
  event.dataTransfer.setDragImage(emptyImage, 0, 0);

  // 显示跟随鼠标的图标
  dragFollowIcon.show = true;
  dragFollowIcon.position.left = `${event.clientX}px`;
  dragFollowIcon.position.top = `${event.clientY}px`;

  // 添加全局鼠标移动监听
  document.addEventListener('dragover', handleDragMove);

  // 设置拖拽时的半透明效果
  if (event.target) {
    event.target.style.opacity = '0.5';
  }
}

// 拖拽结束
function handleDragEnd(event) {
  isDragging.value = false;
  dragFollowIcon.show = false;

  // 移除全局鼠标移动监听
  document.removeEventListener('dragover', handleDragMove);

  // 恢复透明度
  if (event.target) {
    event.target.style.opacity = '1';
  }
}

// 拖拽经过
function handleDragOver(event) {
  if (props.disabled) return;

  event.preventDefault();
  event.dataTransfer.dropEffect = 'move';
}

// 放置
function handleDrop(event) {
  if (props.disabled) return;

  event.preventDefault();

  const sourceSlotKey = event.dataTransfer.getData('slotKey');
  const targetSlotKey = props.slotKey;

  // 不能自己拖到自己
  if (sourceSlotKey === targetSlotKey) return;

  // 通知父组件交换物品
  emit('swap-items', {
    sourceSlotKey,
    targetSlotKey
  });
}
</script>

<style scoped>
.inventory-slot {
  width: 96px;
  height: 96px;
  background: url('./src/assets/ui/InventorySlot.png') center/contain no-repeat;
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

/* 拖拽状态 */
.inventory-slot.dragging {
  opacity: 0.5;
  cursor: grabbing;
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

/* Tooltip 样式 - 通过 Teleport 渲染到 body，使用绝对定位 */
.tooltip {
  background: rgba(0, 0, 0, 0.9);
  border: 2px solid #666;
  border-radius: 8px;
  padding: 8px 12px;
  min-width: 150px;
  white-space: nowrap;
  z-index: 9999;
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

/* 拖拽跟随图标 */
.drag-follow-icon {
  position: fixed;
  width: 64px;
  height: 64px;
  pointer-events: none;
  opacity: 0.6;
  filter: brightness(1.2);
  z-index: 10000;
  transition: none;
}

.drag-icon-image {
  width: 100%;
  height: 100%;
  object-fit: contain;
  filter: drop-shadow(0 0 8px rgba(255, 255, 255, 0.5));
}

.drag-icon-placeholder {
  width: 100%;
  height: 100%;
  display: flex;
  align-items: center;
  justify-content: center;
  background: rgba(200, 200, 200, 0.3);
  border: 2px dashed rgba(200, 200, 200, 0.5);
  border-radius: 8px;
  font-size: 32px;
  font-weight: bold;
  color: rgba(200, 200, 200, 0.7);
  filter: drop-shadow(0 0 8px rgba(255, 255, 255, 0.5));
}

.drag-icon-count {
  position: absolute;
  bottom: -4px;
  right: -4px;
  color: white;
  font-weight: bold;
  font-size: 14px;
  text-shadow:
    2px 2px 2px black,
    -1px -1px 1px black,
    1px -1px 1px black,
    -1px 1px 1px black;
  z-index: 10001;
  background: rgba(0, 0, 0, 0.4);
  padding: 2px 6px;
  border-radius: 4px;
  min-width: 20px;
  text-align: center;
}
</style>
