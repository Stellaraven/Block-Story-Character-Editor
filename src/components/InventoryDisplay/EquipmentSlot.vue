<template>
  <div class="equipment-slot">
    <h3 class="slot-title">装备栏</h3>

    <div class="equipment-layout">
      <!-- 上排: 头盔、胸甲、护腿、靴子 -->
      <div class="equipment-row">
        <div class="equipment-item">
          <div class="equipment-label">头盔</div>
          <InventorySlot
            slot-key="Equipment_0"
            :item-name="getItemName(0)"
            :item-count="getItemCount(0)"
            @update-count="handleUpdateCount"
            @swap-items="handleSwapItems"
          />
        </div>

        <div class="equipment-item">
          <div class="equipment-label">胸甲</div>
          <InventorySlot
            slot-key="Equipment_1"
            :item-name="getItemName(1)"
            :item-count="getItemCount(1)"
            @update-count="handleUpdateCount"
            @swap-items="handleSwapItems"
          />
        </div>

        <div class="equipment-item">
          <div class="equipment-label">护腿</div>
          <InventorySlot
            slot-key="Equipment_2"
            :item-name="getItemName(2)"
            :item-count="getItemCount(2)"
            @update-count="handleUpdateCount"
            @swap-items="handleSwapItems"
          />
        </div>

        <div class="equipment-item">
          <div class="equipment-label">靴子</div>
          <InventorySlot
            slot-key="Equipment_7"
            :item-name="getItemName(7)"
            :item-count="getItemCount(7)"
            @update-count="handleUpdateCount"
            @swap-items="handleSwapItems"
          />
        </div>
      </div>

      <!-- 下排: 戒指、交通工具、项链 -->
      <div class="equipment-row">
        <div class="equipment-item">
          <div class="equipment-label">戒指</div>
          <InventorySlot
            slot-key="Equipment_4"
            :item-name="getItemName(4)"
            :item-count="getItemCount(4)"
            @update-count="handleUpdateCount"
            @swap-items="handleSwapItems"
          />
        </div>

        <div class="equipment-item">
          <div class="equipment-label">交通工具</div>
          <InventorySlot
            slot-key="Equipment_5"
            :item-name="getItemName(5)"
            :item-count="getItemCount(5)"
            @update-count="handleUpdateCount"
            @swap-items="handleSwapItems"
          />
        </div>

        <div class="equipment-item">
          <div class="equipment-label">项链</div>
          <InventorySlot
            slot-key="Equipment_3"
            :item-name="getItemName(3)"
            :item-count="getItemCount(3)"
            @update-count="handleUpdateCount"
            @swap-items="handleSwapItems"
          />
        </div>
      </div>
    </div>

    <div class="equipment-note">
      注意:装备栏不允许随便拖放物品来修改，请往其他栏位（如物品栏，宠物栏等）放入要穿的装备，进入游戏后穿上。
    </div>
  </div>
</template>

<script setup>
import { useSaveEditorStore } from '../../stores/saveEditor';
import InventorySlot from './InventorySlot.vue';

const store = useSaveEditorStore();

// 装备栏槽位 ID (不包含第6位)
// 0=头盔, 1=胸甲, 2=护腿, 3=项链, 4=戒指, 5=交通工具, 7=靴子
const EQUIPMENT_SLOT_IDS = [0, 1, 2, 3, 4, 5, 7];

// 获取装备名称
function getItemName(slotId) {
  if (!store.decryptedData) return '';

  const suffix = store.currentSuffix;
  const key = `_name_${slotId}${suffix}`;

  return store.decryptedData[key] || '';
}

// 获取装备数量(耐久度)
function getItemCount(slotId) {
  if (!store.decryptedData) return 0;

  const suffix = store.currentSuffix;
  const key = `_count_${slotId}${suffix}`;

  return parseInt(store.decryptedData[key]) || 0;
}

// 处理数量更新
function handleUpdateCount({ slotKey, newCount }) {
  if (!store.decryptedData) return;

  const suffix = store.currentSuffix;
  const slotId = slotKey.split('_')[1];
  const countKey = `_count_${slotId}${suffix}`;

  store.decryptedData[countKey] = newCount;
}

// 处理物品交换
function handleSwapItems({ sourceSlotKey, targetSlotKey }) {
  if (!store.decryptedData) return;

  const suffix = store.currentSuffix;

  const sourceSlotId = sourceSlotKey.split('_')[1];
  const targetSlotId = targetSlotKey.split('_')[1];

  const sourceNameKey = `_name_${sourceSlotId}${suffix}`;
  const sourceCountKey = `_count_${sourceSlotId}${suffix}`;
  const targetNameKey = `_name_${targetSlotId}${suffix}`;
  const targetCountKey = `_count_${targetSlotId}${suffix}`;

  const tempName = store.decryptedData[sourceNameKey];
  const tempCount = store.decryptedData[sourceCountKey];

  store.decryptedData[sourceNameKey] = store.decryptedData[targetNameKey] || '';
  store.decryptedData[sourceCountKey] = store.decryptedData[targetCountKey] || 0;
  store.decryptedData[targetNameKey] = tempName || '';
  store.decryptedData[targetCountKey] = tempCount || 0;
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
  background: url('./src/assets/ui/txtbox.png') center/cover;
  border-radius: 12px;
  border: 3px solid rgba(153, 92, 1, 0.788);
}

.equipment-layout {
  display: flex;
  flex-direction: column;
  gap: 16px;
  padding: 20px;
  background: url('./src/assets/ui/Background.png') center/cover;
  border-radius: 12px;
  box-shadow: 0 4px 16px rgba(250, 246, 246, 0);
}

.equipment-row {
  display: flex;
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
  padding: 4px 8px;
  background: rgba(0, 0, 0, 0.5);
  border-radius: 6px;
  min-width: 80px;
}

.equipment-note {
  font-size: 13px;
  color: #ffae00;
  text-align: center;
  font-style: italic;
  padding: 6px 12px;
  background: rgba(0, 0, 0, 0.3);
  border-radius: 6px;
}
</style>
