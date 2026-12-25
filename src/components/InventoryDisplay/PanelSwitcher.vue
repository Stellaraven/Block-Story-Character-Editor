<template>
  <div class="panel-switcher">
    <!-- 物品栏按钮 -->
    <el-tooltip :content="t('inventory.playerInventory')" placement="left">
      <button
        class="switch-btn"
        :class="{ active: activePanel === 'inventory' }"
        @click="switchPanel('inventory')"
      >
        <div class="btn-icon">
          <img
            :src="getUIAssetPath('PlayerProperties.png')"
            class="pet-icon"
            @error="handlePetIconError"
          />
        </div>
        <span class="btn-label">{{ t('inventory.playerInventoryShort') }}</span>
      </button>
    </el-tooltip>

    <!-- 装备栏按钮 -->
    <el-tooltip :content="t('inventory.equipment')" placement="left">
      <button
        class="switch-btn"
        :class="{ active: activePanel === 'equipment' }"
        @click="switchPanel('equipment')"
      >
        <div class="btn-icon">
          <img
            :src="getUIAssetPath('Equip.png')"
            class="pet-icon"
            @error="handlePetIconError"
          />
        </div>
        <span class="btn-label">{{ t('inventory.equipmentShort') }}</span>
      </button>
    </el-tooltip>

    <!-- 快捷栏 / 制作栏按钮 -->
    <el-tooltip :content="t('inventory.quickSlotAndCraftTooltip')" placement="left">
      <button
        class="switch-btn"
        :class="{ active: activePanel === 'quickslot' }"
        @click="switchPanel('quickslot')"
      >
        <div class="btn-icon">
          <img
            :src="getUIAssetPath('Quickslot.png')"
            class="pet-icon"
            @error="handlePetIconError"
          />
        </div>
        <span class="btn-label">{{ t('inventory.quickSlot') }}</span>
      </button>
    </el-tooltip>

    <div class="divider"></div>

    <!-- 宠物按钮标题 -->
    <div class="pet-section-title">{{ t('inventory.pets') }}</div>

    <!-- 宠物按钮列表 -->
    <div class="pet-buttons">
      <el-tooltip
        v-for="pet in petList"
        :key="pet.name"
        :content="
          pet.unlocked
            ? t('inventory.petInventoryTooltip', { pet: pet.displayName })
            : t('inventory.petLockedTooltip', { pet: pet.displayName })
        "
        placement="left"
      >
        <span class="tooltip-anchor" :class="{ 'is-disabled': !pet.unlocked }">
          <button
            class="switch-btn pet-btn"
            :class="{
              active: activePanel === 'pet' && activePet === pet.name,
              disabled: !pet.unlocked
            }"
            :disabled="!pet.unlocked"
            @click="switchToPet(pet.name)"
          >
            <img
              :src="pet.iconUrl"
              :alt="pet.displayName"
              class="pet-icon"
              @error="handlePetIconError"
            />
          </button>
        </span>
      </el-tooltip>
    </div>
  </div>
</template>

<script setup>
import { computed, watch } from 'vue';
import { useSaveEditorStore } from '../../stores/saveEditor';
import { useI18n } from '../../i18n';
import { getUIAssetPath } from '../../utils/assetPath';
import { buildPetList, isPetUnlocked as checkPetUnlocked } from '../../utils/pets';

const store = useSaveEditorStore();
const { t } = useI18n();

// 当前激活的面板
const activePanel = computed(() => store.activeRightPanel);

// 当前激活的宠物
const activePet = computed(() => store.activePet);

// 宠物列表(包含解锁状态与自动解析图标)
const petList = computed(() => {
  return buildPetList(store.decryptedData, store.currentSuffix);
});

// 切换难度或重新加载存档时，若当前宠物在该难度下未解锁，自动切回人物物品栏
watch(
  [() => store.activeMode, () => store.decryptedData],
  () => {
    if (
      store.activeRightPanel === 'pet' &&
      store.activePet &&
      !checkPetUnlocked(store.decryptedData, store.activePet, store.currentSuffix)
    ) {
      store.activeRightPanel = 'inventory';
      store.activePet = null;
    }
  }
);

// 切换面板
function switchPanel(panel) {
  store.activeRightPanel = panel;
  if (panel !== 'pet') {
    store.activePet = null;
  }
}

// 切换到宠物物品栏
function switchToPet(petName) {
  store.activeRightPanel = 'pet';
  store.activePet = petName;
}

// 处理宠物图标加载错误
function handlePetIconError(event) {
  console.warn('无法加载宠物图标:', event.target.src);
  // 可以设置一个默认图标
  // event.target.src = '/src/assets/ui/default_pet.png';
}
</script>

<style scoped>
.panel-switcher {
  width: max-content;
  min-width: 84px;
  max-width: 136px;
  flex-shrink: 0;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 8px;
  padding: 12px 8px;
  background: url('../../assets/ui/txtbox.png') center/cover;
  border-left: 2px solid rgba(255, 255, 255, 0.1);
  overflow-y: auto;
  overflow-x: hidden;
  box-shadow: inset 2px 0 8px rgba(0, 0, 0, 0.3);
}

.tooltip-anchor {
  display: inline-flex;
  justify-content: center;
}

.tooltip-anchor.is-disabled {
  cursor: not-allowed;
}

.switch-btn {
  width: 100%;
  min-width: 64px;
  min-height: 64px;
  height: auto;
  border: 2px solid transparent;
  border-radius: 8px;
  background: url('../../assets/ui/Button.png') center/cover;
  cursor: pointer;
  transition: all 0.3s;
  padding: 6px 8px;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 4px;
  color: #bbb;
}

.switch-btn:hover:not(.disabled) {
  background: url('../../assets/ui/ButtonSelected.png') center/cover;
  border-color: rgba(100, 103, 255, 0.5);
  transform: translateX(-2px);
}

.switch-btn.active {
  border-color: #c23a3a;
  background: url('../../assets/ui/ButtonClicked.png') center/cover;
  box-shadow: 0 0 12px rgba(194, 74, 58, 0.4);
  color: #67c23a;
}

.switch-btn.disabled {
  opacity: 0.3;
  cursor: not-allowed;
  pointer-events: none;
}

.btn-icon {
  width: 32px;
  height: 32px;
  flex-shrink: 0;
  display: flex;
  align-items: center;
  justify-content: center;
}

.btn-icon svg {
  width: 100%;
  height: 100%;
}

.btn-label {
  font-size: 11px;
  font-weight: 500;
  text-align: center;
  line-height: 1.2;
  white-space: normal;
  word-break: break-word;
  overflow-wrap: break-word;
}

.divider {
  width: 80%;
  height: 2px;
  background: linear-gradient(90deg, transparent, rgba(255, 255, 255, 0.2), transparent);
  margin: 4px 0;
}

.pet-section-title {
  font-size: 12px;
  color: #ffffff;
  text-align: center;
  margin: 4px 0;
  font-weight: bold;
  letter-spacing: 0.5px;
  word-break: break-word;
}

.pet-buttons {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 8px;
  width: 100%;
}

.pet-btn {
  width: 60px;
  min-width: 60px;
  height: 56px;
  min-height: 56px;
  padding: 4px;
}

.pet-icon {
  width: 100%;
  height: 100%;
  object-fit: contain;
  filter: drop-shadow(0 2px 4px rgba(0, 0, 0, 0.3));
}

.pet-btn.disabled .pet-icon {
  filter: grayscale(100%) brightness(0.5);
}

/* 滚动条样式 */
.panel-switcher::-webkit-scrollbar {
  width: 6px;
}

.panel-switcher::-webkit-scrollbar-track {
  background: rgba(0, 0, 0, 0.1);
}

.panel-switcher::-webkit-scrollbar-thumb {
  background: rgba(255, 255, 255, 0.2);
  border-radius: 3px;
}

.panel-switcher::-webkit-scrollbar-thumb:hover {
  background: rgba(255, 255, 255, 0.3);
}
</style>
