<template>
  <div class="inventory-display-container">
    <!-- 主显示区域 -->
    <div class="main-display-area">
      <!-- 未加载存档时的提示 -->
      <div v-if="!store.decryptedData" class="empty-state">
        <el-empty :description="t('inventory.emptyTitle')">
          <template #image>
            <div class="empty-icon">📦</div>
          </template>
          <template #description>
            <p class="empty-text">{{ t('inventory.emptyText') }}</p>
            <p class="empty-hint">{{ t('inventory.emptyHint') }}</p>
          </template>
        </el-empty>
      </div>

      <!-- 已加载存档时显示对应面板 -->
      <template v-else>
        <!-- 人物物品栏 -->
        <PlayerInventory v-if="store.activeRightPanel === 'inventory'" />

        <!-- 装备栏 -->
        <EquipmentSlot v-else-if="store.activeRightPanel === 'equipment'" />

        <!-- 快捷栏 -->
        <QuickSlot v-else-if="store.activeRightPanel === 'quickslot'" />

        <!-- 宠物物品栏 -->
        <PetInventory
          v-else-if="store.activeRightPanel === 'pet' && store.activePet"
          :pet-name="store.activePet"
          :pet-display-name="getPetDisplayName(store.activePet)"
        />
      </template>
    </div>

    <!-- 右侧切换按钮 -->
    <PanelSwitcher />
  </div>
</template>

<script setup>
import { onMounted } from 'vue';
import { useSaveEditorStore } from '../../stores/saveEditor';
import { useI18n } from '../../i18n';
import { getPetDisplayName } from '../../utils/pets';
import PlayerInventory from './PlayerInventory.vue';
import EquipmentSlot from './EquipmentSlot.vue';
import QuickSlot from './QuickSlot.vue';
import PetInventory from './PetInventory.vue';
import PanelSwitcher from './PanelSwitcher.vue';

const store = useSaveEditorStore();
const { t } = useI18n();

// 组件挂载时加载物品数据库
onMounted(async () => {
  await store.loadItemDatabase();
});
</script>

<style scoped>
.inventory-display-container {
  display: flex;
  height: 100%;
  width: 100%;
  background: url('../../assets/ui/Background.png') center/cover;
  overflow: hidden;
}

.main-display-area {
  flex: 1;
  overflow-y: auto;
  overflow-x: hidden;
  padding: 16px;
}

/* 空状态样式 */
.empty-state {
  display: flex;
  align-items: center;
  justify-content: center;
  height: 100%;
  width: 100%;
}

.empty-icon {
  font-size: 120px;
  line-height: 1;
  opacity: 0.5;
}

.empty-text {
  font-size: 18px;
  color: #bbb;
  margin: 8px 0;
}

.empty-hint {
  font-size: 14px;
  color: #888;
  margin: 4px 0;
}

/* 滚动条样式 */
.main-display-area::-webkit-scrollbar {
  width: 10px;
}

.main-display-area::-webkit-scrollbar-track {
  background: rgba(0, 0, 0, 0.2);
  border-radius: 5px;
}

.main-display-area::-webkit-scrollbar-thumb {
  background: rgba(255, 255, 255, 0.2);
  border-radius: 5px;
  transition: background 0.3s;
}

.main-display-area::-webkit-scrollbar-thumb:hover {
  background: rgba(255, 255, 255, 0.3);
}
</style>
