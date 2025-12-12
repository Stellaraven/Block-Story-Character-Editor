<template>
  <div class="quick-slot">
    <h3 class="slot-title">快捷栏</h3>

    <div class="slot-grid">
      <InventorySlot
        v-for="slotId in quickSlots"
        :key="`quickslot_${slotId}`"
        :item-name="getItemName(slotId)"
        :item-count="getItemCount(slotId)"
      />
    </div>
  </div>
</template>

<script setup>
import { useSaveEditorStore } from '../../stores/saveEditor';
import InventorySlot from './InventorySlot.vue';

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
  background: linear-gradient(135deg, rgba(64, 158, 255, 0.3), rgba(33, 150, 243, 0.3));
  border-radius: 12px;
  border: 2px solid rgba(64, 158, 255, 0.5);
}

.slot-grid {
  display: grid;
  grid-template-columns: repeat(5, 96px);
  grid-template-rows: repeat(2, 96px);
  gap: 8px;
  padding: 16px;
  background: url('@/assets/ui/Background.png') center/cover;
  border-radius: 12px;
  box-shadow: 0 4px 16px rgba(0, 0, 0, 0.5);
}
</style>
