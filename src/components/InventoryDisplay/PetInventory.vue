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

    <div class="inventory-grid">
      <InventorySlot
        v-for="slotId in petSlots"
        :key="`pet_${petName}_${slotId}`"
        :slot-key="`${petName}_${slotId}`"
        :item-name="getItemName(slotId)"
        :item-count="getItemCount(slotId)"
        @update-count="handleUpdateCount"
        @swap-items="handleSwapItems"
      />
    </div>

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
import InventorySlot from './InventorySlot.vue';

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
  return `/src/assets/ui/${props.petName}.png`;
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

// 处理物品交换
function handleSwapItems({ sourceSlotKey, targetSlotKey }) {
  if (!store.decryptedData) return;

  const suffix = store.currentSuffix;

  const sourceParts = sourceSlotKey.split('_');
  const targetParts = targetSlotKey.split('_');

  const sourcePetName = sourceParts[0];
  const sourceSlotId = sourceParts[1];
  const targetPetName = targetParts[0];
  const targetSlotId = targetParts[1];

  const sourceNameKey = `${sourcePetName}_name_${sourceSlotId}${suffix}`;
  const sourceCountKey = `${sourcePetName}_count_${sourceSlotId}${suffix}`;
  const targetNameKey = `${targetPetName}_name_${targetSlotId}${suffix}`;
  const targetCountKey = `${targetPetName}_count_${targetSlotId}${suffix}`;

  const tempName = store.decryptedData[sourceNameKey];
  const tempCount = store.decryptedData[sourceCountKey];

  store.decryptedData[sourceNameKey] = store.decryptedData[targetNameKey] || '';
  store.decryptedData[sourceCountKey] = store.decryptedData[targetCountKey] || 0;
  store.decryptedData[targetNameKey] = tempName || '';
  store.decryptedData[targetCountKey] = tempCount || 0;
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
  background: url('./src/assets/ui/txtbox.png') center/cover;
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
