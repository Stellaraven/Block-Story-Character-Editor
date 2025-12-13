<template>
  <div class="player-inventory">
    <h3 class="inventory-title">人物物品栏</h3>

    <div class="inventory-grid">
      <InventorySlot
        v-for="slotId in inventorySlots"
        :key="`inventory_${slotId}`"
        :slot-key="`Inventory_${slotId}`"
        :item-name="getItemName(slotId)"
        :item-count="getItemCount(slotId)"
        @update-count="handleUpdateCount"
        @swap-items="handleSwapItems"
      />
    </div>

    <div class="inventory-info">
      <span>槽位: {{ inventorySlots.length }}</span>
      <span>|</span>
      <span>已使用: {{ usedSlots }}</span>
    </div>
  </div>
</template>

<script setup>
import { computed } from 'vue';
import { useSaveEditorStore } from '../../stores/saveEditor';
import InventorySlot from './InventorySlot.vue';

const store = useSaveEditorStore();

// 物品栏槽位 ID 范围: 4-63 (共60个槽位)
const inventorySlots = Array.from({ length: 60 }, (_, i) => i + 4);

// 获取物品名称
function getItemName(slotId) {
  if (!store.decryptedData) return '';

  const suffix = store.currentSuffix;
  const key = `Inventory_name_${slotId}${suffix}`;

  return store.decryptedData[key] || '';
}

// 获取物品数量
function getItemCount(slotId) {
  if (!store.decryptedData) return 0;

  const suffix = store.currentSuffix;
  const key = `Inventory_count_${slotId}${suffix}`;

  return parseInt(store.decryptedData[key]) || 0;
}

// 统计已使用的槽位数量
const usedSlots = computed(() => {
  return inventorySlots.filter(slotId => {
    const name = getItemName(slotId);
    return name && name.trim() !== '';
  }).length;
});

// 处理数量更新
function handleUpdateCount({ slotKey, newCount }) {
  if (!store.decryptedData) return;

  const suffix = store.currentSuffix;
  // slotKey 格式: "Inventory_4"
  const slotId = slotKey.split('_')[1];
  const countKey = `Inventory_count_${slotId}${suffix}`;

  // 更新存档数据
  store.decryptedData[countKey] = newCount;
}

// 处理物品交换
function handleSwapItems({ sourceSlotKey, targetSlotKey }) {
  if (!store.decryptedData) return;

  const suffix = store.currentSuffix;

  // 解析槽位 ID
  const sourceSlotId = sourceSlotKey.split('_')[1];
  const targetSlotId = targetSlotKey.split('_')[1];

  // 构建键名
  const sourceNameKey = `Inventory_name_${sourceSlotId}${suffix}`;
  const sourceCountKey = `Inventory_count_${sourceSlotId}${suffix}`;
  const targetNameKey = `Inventory_name_${targetSlotId}${suffix}`;
  const targetCountKey = `Inventory_count_${targetSlotId}${suffix}`;

  // 交换数据
  const tempName = store.decryptedData[sourceNameKey];
  const tempCount = store.decryptedData[sourceCountKey];

  store.decryptedData[sourceNameKey] = store.decryptedData[targetNameKey] || '';
  store.decryptedData[sourceCountKey] = store.decryptedData[targetCountKey] || 0;
  store.decryptedData[targetNameKey] = tempName || '';
  store.decryptedData[targetCountKey] = tempCount || 0;
}
</script>

<style scoped>
.player-inventory {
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
  background: url('./src/assets/ui/txtbox.png') center/cover;
  border-radius: 12px;
  border: 3px solid rgba(43, 35, 3, 0.781);
}

.inventory-grid {
  display: grid;
  grid-template-columns: repeat(5, 96px);
  grid-template-rows: repeat(12, 96px);
  gap: 8px;
  padding: 16px;
  background: url('./src/assets/ui/BasicUI.png') center/cover;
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
