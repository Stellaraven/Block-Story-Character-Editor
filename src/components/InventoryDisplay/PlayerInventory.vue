<template>
  <div class="player-inventory">
    <h3 class="inventory-title">{{ t('inventory.playerInventory') }}</h3>

    <div class="inventory-grid">
      <InventorySlot
        v-for="slot in previewSlots"
        :key="slot.slotId"
        :slot-key="`Inventory_${slot.slotId}`"
        :item-name="slot.itemName"
        :item-count="slot.itemCount"
        :item-data="slot.itemData"
        :draggable="true"
        :preview-mode="slot.previewMode"
        @update-count="handleUpdateCount"
        @dragstart="handleDragStart($event, slot.slotId)"
        @dragover="hoverSlot($event, PANEL_ID, slot.slotId)"
        @dragleave="leaveSlot($event, PANEL_ID, slot.slotId)"
        @drop="dropOnSlot($event, store, PANEL_ID, slot.slotId)"
        @dragend="endDrag"
      />
    </div>

    <div class="inventory-info">
      <span>{{ t('inventory.deleteHint') }}</span>
    </div>
  </div>
</template>

<script setup>
import { computed, onUnmounted } from 'vue';
import { useSaveEditorStore } from '../../stores/saveEditor';
import { useI18n } from '../../i18n';
import {
  useInventoryDrag,
  readSlotFromSave,
  updateSlotCountInSave
} from '../../composables/useInventoryDrag';
import InventorySlot from './InventorySlot.vue';

const PANEL_ID = 'Inventory';
const store = useSaveEditorStore();
const { t } = useI18n();
const {
  dragState,
  startInventoryDrag,
  hoverSlot,
  leaveSlot,
  dropOnSlot,
  endDrag,
  buildPreviewSlots
} = useInventoryDrag();

// 物品栏槽位 ID 范围: 4-63 (固定 60 个槽位，绝不增减)
const inventorySlots = Array.from({ length: 60 }, (_, i) => i + 4);

// 原始存档槽位列表
const rawSlots = computed(() =>
  inventorySlots.map(slotId => readSlotFromSave(store, PANEL_ID, slotId))
);

// 结合拖拽状态的展示槽位列表（两格交换预览 / 替换预览 / 删除预览）
const previewSlots = computed(() => buildPreviewSlots(PANEL_ID, rawSlots.value));

// 处理数量更新
function handleUpdateCount({ slotKey, newCount }) {
  const slotId = Number(slotKey.split('_')[1]);
  updateSlotCountInSave(store, PANEL_ID, slotId, newCount);
}

// 开始拖拽槽位物品
function handleDragStart(event, slotId) {
  const rawSlot = readSlotFromSave(store, PANEL_ID, slotId);
  startInventoryDrag(event, {
    panelId: PANEL_ID,
    slotId,
    itemName: rawSlot.itemName,
    itemCount: rawSlot.itemCount,
    itemData: rawSlot.itemData
  });
}

onUnmounted(() => {
  if (dragState.sourcePanel === PANEL_ID) {
    endDrag();
  }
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
  background: url('../../assets/ui/txtbox.png') center/cover;
  border-radius: 12px;
  border: 3px solid rgba(43, 35, 3, 0.781);
}

.inventory-grid {
  display: grid;
  grid-template-columns: repeat(5, 96px);
  grid-template-rows: repeat(12, 96px);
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
