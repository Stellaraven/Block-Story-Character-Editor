<template>
  <div class="quick-slot">
    <!-- 快捷栏区域 -->
    <div class="slot-section">
      <h3 class="slot-title">{{ t('inventory.quickSlot') }}</h3>

      <div class="slot-grid">
        <InventorySlot
          v-for="slot in previewQuickSlots"
          :key="slot.slotId"
          :slot-key="`QuickSlot_${slot.slotId}`"
          :item-name="slot.itemName"
          :item-count="slot.itemCount"
          :item-data="slot.itemData"
          :draggable="true"
          :preview-mode="slot.previewMode"
          @update-count="handleUpdateCount"
          @dragstart="handleDragStart($event, QUICK_PANEL_ID, slot.slotId)"
          @dragover="handleDragOver($event, QUICK_PANEL_ID, slot.slotId)"
          @dragleave="leaveSlot($event, QUICK_PANEL_ID, slot.slotId)"
          @drop="dropOnSlot($event, store, QUICK_PANEL_ID, slot.slotId)"
          @dragend="endDrag"
        />
      </div>
    </div>

    <!-- 制作栏区域（2×2 方形，位于快捷栏下方中央） -->
    <div class="slot-section craft-section">
      <h3 class="slot-title">{{ t('inventory.craftTable') }}</h3>

      <div class="craft-grid">
        <InventorySlot
          v-for="slot in previewCraftSlots"
          :key="slot.slotId"
          :slot-key="`CraftTable2x2_${slot.slotId}`"
          :item-name="slot.itemName"
          :item-count="slot.itemCount"
          :item-data="slot.itemData"
          :draggable="true"
          :preview-mode="slot.previewMode"
          @update-count="handleUpdateCount"
          @dragstart="handleDragStart($event, CRAFT_PANEL_ID, slot.slotId)"
          @dragover="handleDragOver($event, CRAFT_PANEL_ID, slot.slotId)"
          @dragleave="leaveSlot($event, CRAFT_PANEL_ID, slot.slotId)"
          @drop="dropOnSlot($event, store, CRAFT_PANEL_ID, slot.slotId)"
          @dragend="endDrag"
        />
      </div>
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

const QUICK_PANEL_ID = 'QuickSlot';
const CRAFT_PANEL_ID = 'CraftTable2x2';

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

// 快捷栏槽位 ID 范围: 0-9 (固定 10 个槽位，绝不增减)
const quickSlots = Array.from({ length: 10 }, (_, i) => i);
// 制作栏槽位 ID 范围: 0-3 (固定 2×2 共 4 个槽位，绝不增减)
const craftSlots = Array.from({ length: 4 }, (_, i) => i);

// 快捷栏原始与预览槽位列表
const rawQuickSlots = computed(() =>
  quickSlots.map(slotId => readSlotFromSave(store, QUICK_PANEL_ID, slotId))
);
const previewQuickSlots = computed(() =>
  buildPreviewSlots(QUICK_PANEL_ID, rawQuickSlots.value)
);

// 制作栏原始与预览槽位列表
const rawCraftSlots = computed(() =>
  craftSlots.map(slotId => readSlotFromSave(store, CRAFT_PANEL_ID, slotId))
);
const previewCraftSlots = computed(() =>
  buildPreviewSlots(CRAFT_PANEL_ID, rawCraftSlots.value)
);

// 处理数量更新（根据 slotKey 前缀自动区分快捷栏与制作栏）
function handleUpdateCount({ slotKey, newCount }) {
  const splitIdx = slotKey.lastIndexOf('_');
  const panelId = slotKey.slice(0, splitIdx);
  const slotId = Number(slotKey.slice(splitIdx + 1));
  updateSlotCountInSave(store, panelId, slotId, newCount);
}

// 开始拖拽槽位物品
function handleDragStart(event, panelId, slotId) {
  const rawSlot = readSlotFromSave(store, panelId, slotId);
  startInventoryDrag(event, {
    panelId,
    slotId,
    itemName: rawSlot.itemName,
    itemCount: rawSlot.itemCount,
    itemData: rawSlot.itemData
  });
}

// 悬停到槽位时传入原始槽位快照，支持快捷栏与制作栏之间互相交换预览
function handleDragOver(event, panelId, slotId) {
  const rawSlot = readSlotFromSave(store, panelId, slotId);
  hoverSlot(event, panelId, slotId, rawSlot);
}

onUnmounted(() => {
  if (
    dragState.sourcePanel === QUICK_PANEL_ID ||
    dragState.sourcePanel === CRAFT_PANEL_ID
  ) {
    endDrag();
  }
});
</script>

<style scoped>
.quick-slot {
  display: flex;
  flex-direction: column;
  align-items: center;
  width: 100%;
  padding: 20px;
  gap: 28px;
}

.slot-section {
  display: flex;
  flex-direction: column;
  align-items: center;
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

.slot-grid,
.craft-grid {
  display: grid;
  gap: 8px;
  padding: 16px;
  background: url('../../assets/ui/BasicUI.png') center/cover;
  border-radius: 12px;
  box-shadow: 0 4px 16px rgba(0, 0, 0, 0.5);
}

.slot-grid {
  grid-template-columns: repeat(5, 96px);
  grid-template-rows: repeat(2, 96px);
}

.craft-grid {
  grid-template-columns: repeat(2, 96px);
  grid-template-rows: repeat(2, 96px);
}
</style>
