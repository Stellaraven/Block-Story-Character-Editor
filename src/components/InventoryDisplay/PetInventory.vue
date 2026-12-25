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
      {{ t('inventory.petInventoryTitle', { pet: petDisplayName }) }}
    </h3>

    <div class="inventory-grid">
      <InventorySlot
        v-for="slot in previewSlots"
        :key="slot.slotId"
        :slot-key="`${petName}_${slot.slotId}`"
        :item-name="slot.itemName"
        :item-count="slot.itemCount"
        :item-data="slot.itemData"
        :draggable="true"
        :preview-mode="slot.previewMode"
        @update-count="handleUpdateCount"
        @dragstart="handleDragStart($event, slot.slotId)"
        @dragover="hoverSlot($event, petName, slot.slotId)"
        @dragleave="leaveSlot($event, petName, slot.slotId)"
        @drop="dropOnSlot($event, store, petName, slot.slotId)"
        @dragend="endDrag"
      />
    </div>

    <div class="inventory-info">
      <span>{{ t('inventory.slotCount', { count: petSlots.length }) }}</span>
      <span>|</span>
      <span>{{ t('inventory.usedSlots', { count: usedSlots }) }}</span>
    </div>
  </div>
</template>

<script setup>
import { computed, ref, watch, onUnmounted } from 'vue';
import { useSaveEditorStore } from '../../stores/saveEditor';
import { useI18n } from '../../i18n';
import { getPetIconPath } from '../../utils/pets';
import {
  useInventoryDrag,
  readSlotFromSave,
  updateSlotCountInSave
} from '../../composables/useInventoryDrag';
import InventorySlot from './InventorySlot.vue';

const props = defineProps({
  // 宠物名称(英文)
  petName: {
    type: String,
    required: true
  },
  // 宠物显示名称(本地化)
  petDisplayName: {
    type: String,
    default: ''
  }
});

const store = useSaveEditorStore();
const { t } = useI18n();
const iconError = ref(false);
const {
  dragState,
  startInventoryDrag,
  hoverSlot,
  leaveSlot,
  dropOnSlot,
  endDrag,
  buildPreviewSlots
} = useInventoryDrag();

// 宠物物品栏槽位 ID 范围: 0-15 (固定 16 个槽位，绝不增减)
const petSlots = Array.from({ length: 16 }, (_, i) => i);

// 切换宠物时重置图标错误标记与拖拽状态
watch(
  () => props.petName,
  () => {
    iconError.value = false;
    endDrag();
  }
);

// 宠物图标路径（自动支持 ui/ 头像与 split_icons/ 导出图标）
const petIcon = computed(() => {
  if (iconError.value) return null;
  return getPetIconPath(props.petName);
});

// 原始存档槽位列表
const rawSlots = computed(() =>
  petSlots.map(slotId => readSlotFromSave(store, props.petName, slotId))
);

// 结合拖拽状态的展示槽位列表
const previewSlots = computed(() => buildPreviewSlots(props.petName, rawSlots.value));

// 统计已使用的槽位数量
const usedSlots = computed(() => {
  return rawSlots.value.filter(slot => slot.itemName && slot.itemName.trim() !== '').length;
});

function handleIconError() {
  iconError.value = true;
}

// 处理数量更新
function handleUpdateCount({ slotKey, newCount }) {
  // slotKey 格式: "Drako_4"
  const parts = slotKey.split('_');
  const petName = parts[0];
  const slotId = Number(parts[1]);
  updateSlotCountInSave(store, petName, slotId, newCount);
}

// 开始拖拽槽位物品
function handleDragStart(event, slotId) {
  const rawSlot = readSlotFromSave(store, props.petName, slotId);
  startInventoryDrag(event, {
    panelId: props.petName,
    slotId,
    itemName: rawSlot.itemName,
    itemCount: rawSlot.itemCount,
    itemData: rawSlot.itemData
  });
}

onUnmounted(() => {
  if (dragState.sourcePanel === props.petName) {
    endDrag();
  }
});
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
