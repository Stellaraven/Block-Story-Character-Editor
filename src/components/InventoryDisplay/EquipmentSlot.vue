<template>
  <div class="equipment-slot">
    <h3 class="slot-title">{{ t('inventory.equipment') }}</h3>

    <div class="equipment-layout">
      <!-- 上排: 头盔、胸甲、护腿、靴子 -->
      <div class="equipment-row">
        <div
          v-for="item in topRowSlots"
          :key="item.slotId"
          class="equipment-item"
        >
          <div class="equipment-label">{{ item.label }}</div>
          <InventorySlot
            :slot-key="`Equipment_${item.slotId}`"
            :item-name="getSlot(item.slotId).itemName"
            :item-count="getSlot(item.slotId).itemCount"
            :item-data="getSlot(item.slotId).itemData"
            @update-count="handleUpdateCount"
          />
        </div>
      </div>

      <!-- 下排: 戒指、交通工具、项链 -->
      <div class="equipment-row">
        <div
          v-for="item in bottomRowSlots"
          :key="item.slotId"
          class="equipment-item"
        >
          <div class="equipment-label">{{ item.label }}</div>
          <InventorySlot
            :slot-key="`Equipment_${item.slotId}`"
            :item-name="getSlot(item.slotId).itemName"
            :item-count="getSlot(item.slotId).itemCount"
            :item-data="getSlot(item.slotId).itemData"
            @update-count="handleUpdateCount"
          />
        </div>
      </div>
    </div>

    <div class="equipment-note">
      {{ t('inventory.equipmentNote') }}
    </div>
  </div>
</template>

<script setup>
import { computed } from 'vue';
import { useSaveEditorStore } from '../../stores/saveEditor';
import { useI18n } from '../../i18n';
import {
  readSlotFromSave,
  updateSlotCountInSave
} from '../../composables/useInventoryDrag';
import InventorySlot from './InventorySlot.vue';

const PANEL_ID = 'Equipment';
const store = useSaveEditorStore();
const { t } = useI18n();

// 装备栏槽位映射 (不包含第6位)
// 键名格式: Equipment_name_{slotId}{suffix} / Equipment_count_{slotId}{suffix} / Equipment_data_{slotId}{suffix}
const topRowSlots = computed(() => [
  { slotId: 0, label: t('inventory.equipmentSlots.helmet') },
  { slotId: 1, label: t('inventory.equipmentSlots.chestplate') },
  { slotId: 2, label: t('inventory.equipmentSlots.leggings') },
  { slotId: 7, label: t('inventory.equipmentSlots.boots') }
]);

const bottomRowSlots = computed(() => [
  { slotId: 4, label: t('inventory.equipmentSlots.ring') },
  { slotId: 5, label: t('inventory.equipmentSlots.vehicle') },
  { slotId: 3, label: t('inventory.equipmentSlots.necklace') }
]);

// 读取装备槽位数据（名称、耐久/数量、附加数据）
function getSlot(slotId) {
  return readSlotFromSave(store, PANEL_ID, slotId);
}

// 处理耐久度/数量更新
function handleUpdateCount({ slotKey, newCount }) {
  const slotId = Number(slotKey.split('_')[1]);
  updateSlotCountInSave(store, PANEL_ID, slotId, newCount);
}
</script>

<style scoped>
.equipment-slot {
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
  border: 3px solid rgba(153, 92, 1, 0.788);
}

.equipment-layout {
  display: flex;
  flex-direction: column;
  gap: 16px;
  padding: 20px;
  background: url('../../assets/ui/Background.png') center/cover;
  border-radius: 12px;
  box-shadow: 0 4px 16px rgba(250, 246, 246, 0);
}

.equipment-row {
  display: flex;
  flex-wrap: wrap;
  gap: 16px;
  justify-content: center;
  align-items: flex-start;
}

.equipment-item {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 8px;
}

.equipment-label {
  font-size: 14px;
  font-weight: bold;
  color: #ffd700;
  text-shadow: 1px 1px 2px rgba(0, 0, 0, 0.8);
  text-align: center;
  padding: 4px 10px;
  background: rgba(0, 0, 0, 0.5);
  border-radius: 6px;
  min-width: 80px;
  width: max-content;
  max-width: 148px;
  word-break: break-word;
}

.equipment-note {
  font-size: 13px;
  color: #ffae00;
  text-align: center;
  font-style: italic;
  line-height: 1.5;
  max-width: 100%;
  padding: 8px 14px;
  background: rgba(0, 0, 0, 0.3);
  border-radius: 6px;
}
</style>
