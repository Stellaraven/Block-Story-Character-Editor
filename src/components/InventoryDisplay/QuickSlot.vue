<template>
  <div class="quick-slot">
    <h3 class="slot-title">快捷栏</h3>

    <draggable
      v-model="quickSlotList"
      class="slot-grid"
      :group="{ name: 'inventory', put: ['inventory', 'items'] }"
      item-key="slotId"
      :animation="200"
      @change="onChange"
    >
      <template #item="{ element }">
        <InventorySlot
          :slot-key="`QuickSlot_${element.slotId}`"
          :item-name="element.itemName"
          :item-count="element.itemCount"
          :item-data="element.itemData"
          @update-count="handleUpdateCount"
        />
      </template>
    </draggable>
  </div>
</template>

<script setup>
import { computed } from 'vue';
import { useSaveEditorStore } from '../../stores/saveEditor';
import InventorySlot from './InventorySlot.vue';
import draggable from 'vuedraggable';

const store = useSaveEditorStore();

// 快捷栏槽位 ID 范围: 0-9 (共10个槽位)
const quickSlots = Array.from({ length: 10 }, (_, i) => i);

// 获取物品名称
function getItemName(slotId) {
  if (!store.decryptedData) return '';

  const suffix = store.currentSuffix;
  const key = `QuickSlot_name_${slotId}${suffix}`;

  return store.decryptedData[key] || '';
}

// 获取物品数量
function getItemCount(slotId) {
  if (!store.decryptedData) return 0;

  const suffix = store.currentSuffix;
  const key = `QuickSlot_count_${slotId}${suffix}`;

  return parseInt(store.decryptedData[key]) || 0;
}

// 获取物品数据（如刷怪箱的怪物 ID）
function getItemData(slotId) {
  if (!store.decryptedData) return null;

  const suffix = store.currentSuffix;
  const key = `QuickSlot_data_${slotId}${suffix}`;

  const data = store.decryptedData[key];
  return data !== undefined && data !== null ? parseInt(data) : null;
}

// 构建拖拽列表（计算属性，自动响应数据变化）
const quickSlotList = computed({
  get() {
    return quickSlots.map(slotId => ({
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

// 处理数量更新
function handleUpdateCount({ slotKey, newCount }) {
  if (!store.decryptedData) return;

  const suffix = store.currentSuffix;
  const slotId = slotKey.split('_')[1];
  const countKey = `QuickSlot_count_${slotId}${suffix}`;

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
    const targetSlotId = quickSlots[newIndex];

    // 构建键名
    const targetNameKey = `QuickSlot_name_${targetSlotId}${suffix}`;
    const targetCountKey = `QuickSlot_count_${targetSlotId}${suffix}`;
    const targetDataKey = `QuickSlot_data_${targetSlotId}${suffix}`;

    // 替换目标槽位的物品
    store.decryptedData[targetNameKey] = element.name_en;
    store.decryptedData[targetCountKey] = 1; // 默认数量为 1

    // 如果物品携带 data 字段（如刷怪箱的怪物 ID），也一并保存
    if (element.data !== undefined && element.data !== null) {
      store.decryptedData[targetDataKey] = element.data;
      console.log(`添加物品: ${element.name_zh} (${element.name_en}) 到快捷栏槽位 ${targetSlotId}, data=${element.data}`);
    } else {
      // 清除旧的 data 字段（如果存在）
      delete store.decryptedData[targetDataKey];
      console.log(`添加物品: ${element.name_zh} (${element.name_en}) 到快捷栏槽位 ${targetSlotId}`);
    }
  }

  // 处理拖拽到物品查看器（删除操作）
  if (evt.removed) {
    const { oldIndex } = evt.removed;

    // 获取被移除的槽位 ID
    const removedSlotId = quickSlots[oldIndex];

    // 构建键名
    const nameKey = `QuickSlot_name_${removedSlotId}${suffix}`;
    const countKey = `QuickSlot_count_${removedSlotId}${suffix}`;

    // 清空该槽位
    store.decryptedData[nameKey] = '';
    store.decryptedData[countKey] = 0;

    console.log(`🗑️ 删除快捷栏物品（槽位 ${removedSlotId}）`);
  }

  // 处理内部拖拽交换（moved 事件）
  if (evt.moved) {
    const { oldIndex, newIndex } = evt.moved;

    // 获取两个槽位的 ID
    const sourceSlotId = quickSlots[oldIndex];
    const targetSlotId = quickSlots[newIndex];

    // 构建键名
    const sourceNameKey = `QuickSlot_name_${sourceSlotId}${suffix}`;
    const sourceCountKey = `QuickSlot_count_${sourceSlotId}${suffix}`;
    const targetNameKey = `QuickSlot_name_${targetSlotId}${suffix}`;
    const targetCountKey = `QuickSlot_count_${targetSlotId}${suffix}`;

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
.quick-slot {
  display: flex;
  flex-direction: column;
  align-items: center;
  width: 100%;
  padding: 20px;
  gap: 16px;
}

.slot-title {
  color: white;
  font-size: 28px;
  font-weight: bold;
  text-align: center;
  margin: 0;
  text-shadow: 2px 2px 4px rgba(0, 0, 0, 0.8);
  padding: 8px 24px;
  background: url('../../assets/ui/txtbox.png') center/cover;
  border-radius: 12px;
  border: 3px solid rgba(76, 82, 2, 0.808);
}

.slot-grid {
  display: grid;
  grid-template-columns: repeat(5, 96px);
  grid-template-rows: repeat(2, 96px);
  gap: 8px;
  padding: 16px;
  background: url('../../assets/ui/BasicUI.png') center/cover;
  border-radius: 12px;
  box-shadow: 0 4px 16px rgba(0, 0, 0, 0.5);
}
</style>
