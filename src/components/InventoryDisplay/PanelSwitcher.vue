<template>
  <div class="panel-switcher">
    <!-- 物品栏按钮 -->
    <button
      class="switch-btn"
      :class="{ active: activePanel === 'inventory' }"
      @click="switchPanel('inventory')"
      title="人物物品栏"
    >
      <div class="btn-icon">
        <img
          :src="getUIAssetPath('PlayerProperties.png')"
          class="pet-icon"
          @error="handlePetIconError"
        />
      </div>
      <span class="btn-label">物品栏</span>
    </button>

    <!-- 装备栏按钮 -->
    <button
      class="switch-btn"
      :class="{ active: activePanel === 'equipment' }"
      @click="switchPanel('equipment')"
      title="装备栏"
    >
      <div class="btn-icon">
        <img
          :src="getUIAssetPath('Equip.png')"
          class="pet-icon"
          @error="handlePetIconError"
        />
      </div>
      <span class="btn-label">装备</span>
    </button>

    <!-- 快捷栏 / 制作栏按钮 -->
    <button
      class="switch-btn"
      :class="{ active: activePanel === 'quickslot' }"
      @click="switchPanel('quickslot')"
      title="快捷栏 / 制作栏"
    >
      <div class="btn-icon">
        <img
          :src="getUIAssetPath('Quickslot.png')"
          class="pet-icon"
          @error="handlePetIconError"
        />
      </div>
      <span class="btn-label">快捷栏</span>
    </button>

    <div class="divider"></div>

    <!-- 宠物按钮标题 -->
    <div class="pet-section-title">宠物
    </div>

    <!-- 宠物按钮列表 -->
    <div class="pet-buttons">
      <button
        v-for="pet in petList"
        :key="pet.name"
        class="switch-btn pet-btn"
        :class="{
          active: activePanel === 'pet' && activePet === pet.name,
          disabled: !pet.unlocked
        }"
        :disabled="!pet.unlocked"
        @click="switchToPet(pet.name)"
        :title="pet.unlocked ? `${pet.displayName} 物品栏` : `${pet.displayName} (未解锁)`"
      >
        <img
          :src="getUIAssetPath(`${pet.name}.png`)"
          :alt="pet.displayName"
          class="pet-icon"
          @error="handlePetIconError"
        />
      </button>
    </div>
  </div>
</template>

<script setup>
import { computed } from 'vue';
import { useSaveEditorStore } from '../../stores/saveEditor';
import { getUIAssetPath } from '../../utils/assetPath';

const store = useSaveEditorStore();

// 当前激活的面板
const activePanel = computed(() => store.activeRightPanel);

// 当前激活的宠物
const activePet = computed(() => store.activePet);

// 宠物列表(15只)
const PET_NAMES = [
  'Drako', 'Arachy', 'Gontar', 'Slinki', 'Perseus',
  'Mech', 'Snowman', 'BabyAshkore', 'RainbowBasilisk',
  'Mati', 'Onyx', 'Daithir', 'Vairmut', 'Xordaraxus', 'Eldriar'
];

// 宠物显示名称映射(可以后续改为从本地化文件读取)
const PET_DISPLAY_NAMES = {
  'Drako': '小黑龙',
  'Arachy': '蜘蛛',
  'Gontar': '外星狗',
  'Slinki': '狗',
  'Perseus': '猫',
  'Mech': '机甲',
  'Snowman': '雪人',
  'BabyAshkore': '电龙',
  'RainbowBasilisk': '彩虹蛇怪',
  'Mati': '马蒂',
  'Onyx': '不死鸟',
  'Daithir': '冰龙',
  'Vairmut': '火龙',
  'Xordaraxus': '龙主的座龙',
  'Eldriar': '陨石龙'
};

// 宠物列表(包含解锁状态)
const petList = computed(() => {
  return PET_NAMES.map(name => ({
    name,
    displayName: PET_DISPLAY_NAMES[name] || name,
    unlocked: isPetUnlocked(name)
  }));
});

// 检测宠物是否解锁
function isPetUnlocked(petName) {
  if (!store.decryptedData) return false;

  const suffix = store.currentSuffix;
  const inventoryKey = `${petName}_name_0${suffix}`;

  return store.decryptedData.hasOwnProperty(inventoryKey);
}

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
  width: 80px;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 8px;
  padding: 12px 4px;
  background: url('../../assets/ui/txtbox.png') center/cover;
  border-left: 2px solid rgba(255, 255, 255, 0.1);
  overflow-y: auto;
  overflow-x: hidden;
  box-shadow: inset 2px 0 8px rgba(0, 0, 0, 0.3);
}

.switch-btn {
  width: 64px;
  height: 64px;
  border: 2px solid transparent;
  border-radius: 8px;
  background: url('../../assets/ui/Button.png') center/cover;
  cursor: pointer;
  transition: all 0.3s;
  padding: 6px;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 2px;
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
  line-height: 1;
  white-space: nowrap;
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
  text-transform: uppercase;
  letter-spacing: 1px;
}

.pet-buttons {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 8px;
  width: 100%;
}

.pet-btn {
  padding: 4px;
  height: 56px;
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
