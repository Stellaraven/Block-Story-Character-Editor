<template>
  <div class="player-inventory">
    <h3 class="inventory-title">人物物品栏</h3>

    <div class="inventory-grid">
      <InventorySlot
        v-for="slotId in inventorySlots"
        :key="`inventory_${slotId}`"
        :item-name="getItemName(slotId)"
        :item-count="getItemCount(slotId)"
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
  background: linear-gradient(135deg, rgba(103, 194, 58, 0.3), rgba(67, 160, 71, 0.3));
  border-radius: 12px;
  border: 2px solid rgba(103, 194, 58, 0.5);
}

.inventory-grid {
  display: grid;
  grid-template-columns: repeat(5, 96px);
  grid-template-rows: repeat(12, 96px);
  gap: 8px;
  padding: 16px;
  background: url('@/assets/ui/Background.png') center/cover;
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
