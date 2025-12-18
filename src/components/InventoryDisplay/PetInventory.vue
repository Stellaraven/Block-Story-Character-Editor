<template>
  <div class="pet-inventory">
    <h3 class="inventory-title">
      <img
        v-if="petIcon"
        :src="petIcon"
        class="pet-avatar"
        alt=""
        @error="handleIconError"
      />
      {{ petDisplayName }} 物品栏
    </h3>

    <draggable
      v-model="petInventoryList"
      class="inventory-grid"
      :group="{ name: 'inventory', put: ['inventory', 'items'] }"
      item-key="slotId"
      :animation="200"
      @change="onChange"
    >
      <template #item="{ element }">
        <InventorySlot
          :slot-key="`${petName}_${element.slotId}`"
          :item-name="element.itemName"
          :item-count="element.itemCount"
          :item-data="element.itemData"
          @update-count="handleUpdateCount"
        />
      </template>
    </draggable>

    <div class="inventory-info">
      <span>槽位: {{ petSlots.length }}</span>
      <span>|</span>
      <span>已使用: {{ usedSlots }}</span>
    </div>
  </div>
</template>

<script setup>
import { computed, ref } from 'vue';
import { useSaveEditorStore } from '../../stores/saveEditor';
import { getUIAssetPath } from '../../utils/assetPath';
import InventorySlot from './InventorySlot.vue';
import draggable from 'vuedraggable';

const props = defineProps({
  // 宠物名称(英文)
  petName: {
    type: String,
    required: true
  },
  // 宠物显示名称(中文)
  petDisplayName: {
    type: String,
    default: ''
  }
});

const store = useSaveEditorStore();
const iconError = ref(false);

// 宠物物品栏槽位 ID 范围: 0-15 (共16个槽位)
const petSlots = Array.from({ length: 16 }, (_, i) => i);

// 宠物图标路径
const petIcon = computed(() => {
  if (iconError.value) return null;
  return getUIAssetPath(`${props.petName}.png`);
});

// 获取物品名称
function getItemName(slotId) {
  if (!store.decryptedData) return '';

  const suffix = store.currentSuffix;
  const key = `${props.petName}_name_${slotId}${suffix}`;

  return store.decryptedData[key] || '';
}

// 获取物品数量
function getItemCount(slotId) {
  if (!store.decryptedData) return 0;

  const suffix = store.currentSuffix;
  const key = `${props.petName}_count_${slotId}${suffix}`;

  return parseInt(store.decryptedData[key]) || 0;
}

// 获取物品数据（如刷怪箱的怪物 ID）
function getItemData(slotId) {
  if (!store.decryptedData) return null;

  const suffix = store.currentSuffix;
  const key = `${props.petName}_data_${slotId}${suffix}`;

  const data = store.decryptedData[key];
  return data !== undefined && data !== null ? parseInt(data) : null;
}

// 构建拖拽列表（计算属性，自动响应数据变化）
const petInventoryList = computed({
  get() {
    return petSlots.map(slotId => ({
      slotId,
      itemName: getItemName(slotId),
      itemCount: getItemCount(slotId),
      itemData: getItemData(slotId)
    }));
  },
  set() {
    // 不允许直接设置，所有修改通过 onChange 处理
  }
});

// 统计已使用的槽位数量
const usedSlots = computed(() => {
  return petSlots.filter(slotId => {
    const name = getItemName(slotId);
    return name && name.trim() !== '';
  }).length;
});

function handleIconError() {
  iconError.value = true;
}

// 处理数量更新
function handleUpdateCount({ slotKey, newCount }) {
  if (!store.decryptedData) return;

  const suffix = store.currentSuffix;
  // slotKey 格式: "Drako_4"
  const parts = slotKey.split('_');
  const petName = parts[0];
  const slotId = parts[1];
  const countKey = `${petName}_count_${slotId}${suffix}`;

  store.decryptedData[countKey] = newCount;
}

// 拖拽完成事件（执行交换逻辑或替换逻辑）
function onChange(evt) {
  if (!store.decryptedData) return;

  const suffix = store.currentSuffix;

  // 处理从物品查看器添加的物品（added 事件）
  if (evt.added) {
    const { element, newIndex } = evt.added;

    // 获取目标槽位 ID
    const targetSlotId = petSlots[newIndex];

    // 构建键名
    const targetNameKey = `${props.petName}_name_${targetSlotId}${suffix}`;
    const targetCountKey = `${props.petName}_count_${targetSlotId}${suffix}`;
    const targetDataKey = `${props.petName}_data_${targetSlotId}${suffix}`;

    // 替换目标槽位的物品
    store.decryptedData[targetNameKey] = element.name_en;
    store.decryptedData[targetCountKey] = 1; // 默认数量为 1

    // 如果物品携带 data 字段（如刷怪箱的怪物 ID），也一并保存
    if (element.data !== undefined && element.data !== null) {
      store.decryptedData[targetDataKey] = element.data;
      console.log(`添加物品: ${element.name_zh} (${element.name_en}) 到宠物 ${props.petName} 槽位 ${targetSlotId}, data=${element.data}`);
    } else {
      // 清除旧的 data 字段（如果存在）
      delete store.decryptedData[targetDataKey];
      console.log(`添加物品: ${element.name_zh} (${element.name_en}) 到宠物 ${props.petName} 槽位 ${targetSlotId}`);
    }
  }

  // 处理拖拽到物品查看器（删除操作）
  if (evt.removed) {
    const { oldIndex } = evt.removed;

    // 获取被移除的槽位 ID
    const removedSlotId = petSlots[oldIndex];

    // 构建键名
    const nameKey = `${props.petName}_name_${removedSlotId}${suffix}`;
    const countKey = `${props.petName}_count_${removedSlotId}${suffix}`;

    // 清空该槽位
    store.decryptedData[nameKey] = '';
    store.decryptedData[countKey] = 0;

    console.log(`🗑️ 删除宠物 ${props.petName} 物品（槽位 ${removedSlotId}）`);
  }

  // 处理内部拖拽交换（moved 事件）
  if (evt.moved) {
    const { oldIndex, newIndex } = evt.moved;

    // 获取两个槽位的 ID
    const sourceSlotId = petSlots[oldIndex];
    const targetSlotId = petSlots[newIndex];

    // 构建键名
    const sourceNameKey = `${props.petName}_name_${sourceSlotId}${suffix}`;
    const sourceCountKey = `${props.petName}_count_${sourceSlotId}${suffix}`;
    const targetNameKey = `${props.petName}_name_${targetSlotId}${suffix}`;
    const targetCountKey = `${props.petName}_count_${targetSlotId}${suffix}`;

    // 交换数据
    const tempName = store.decryptedData[sourceNameKey];
    const tempCount = store.decryptedData[sourceCountKey];

    store.decryptedData[sourceNameKey] = store.decryptedData[targetNameKey] || '';
    store.decryptedData[sourceCountKey] = store.decryptedData[targetCountKey] || 0;
    store.decryptedData[targetNameKey] = tempName || '';
    store.decryptedData[targetCountKey] = tempCount || 0;
  }
}
</script>

<style scoped>
.pet-inventory {
  display: flex;
  flex-direction: column;
  align-items: center;
  width: 100%;
  padding: 20px;
  gap: 16px;
}

.inventory-title {
  color: white;
  font-size: 28px;
  font-weight: bold;
  text-align: center;
  margin: 0;
  text-shadow: 2px 2px 4px rgba(0, 0, 0, 0.8);
  padding: 8px 24px;
  background: url('../../assets/ui/txtbox.png') center/cover;
  border-radius: 12px;
  border: 3px solid rgb(69, 0, 82);
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 12px;
}

.pet-avatar {
  width: 40px;
  height: 40px;
  object-fit: contain;
  filter: drop-shadow(0 2px 4px rgba(0, 0, 0, 0.5));
}

.inventory-grid {
  display: grid;
  grid-template-columns: repeat(4, 96px);
  grid-template-rows: repeat(4, 96px);
  gap: 8px;
  padding: 16px;
  background: url('../../assets/ui/BasicUI.png') center/cover;
  border-radius: 12px;
  box-shadow: 0 4px 16px rgba(0, 0, 0, 0.5);
}

.inventory-info {
  display: flex;
  gap: 12px;
  align-items: center;
  font-size: 16px;
  color: #bbb;
  padding: 8px 16px;
  background: rgba(0, 0, 0, 0.5);
  border-radius: 8px;
}

.inventory-info span {
  font-weight: 500;
}
</style>
