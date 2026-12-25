<template>
  <div class="middle-editor-container">
    <!-- 左侧功能切换按钮 -->
    <div class="left-function-buttons">
      <el-tooltip :content="t('middleEditor.itemBrowser')" placement="right">
        <button
          class="function-btn"
          :class="{ active: activeView === 'item-browser' }"
          @click="switchView('item-browser')"
        >
          <div class="btn-icon">
            <img
              src="../../assets/ui/Creative.png"
              class="icon-img"
              @error="handleIconError"
            />
          </div>
        </button>
      </el-tooltip>

      <el-tooltip :content="t('middleEditor.spawnerEditor')" placement="right">
        <button
          class="function-btn"
          :class="{ active: activeView === 'spawner-editor' }"
          @click="switchView('spawner-editor')"
        >
          <div class="btn-icon">
            <img
              src="../../assets/Items/split_blocks/AntiqueSpawner.png"
              class="icon-img"
              @error="handleIconError"
            />
          </div>
        </button>
      </el-tooltip>

      <el-tooltip
        :content="
          isCreativeMode
            ? t('middleEditor.achievementEditorCreativeDisabled')
            : t('middleEditor.achievementEditor')
        "
        placement="right"
      >
        <span class="tooltip-anchor" :class="{ 'is-disabled': isCreativeMode }">
          <button
            class="function-btn"
            :class="{
              active: activeView === 'achievement-editor' && !isCreativeMode,
              disabled: isCreativeMode
            }"
            :disabled="isCreativeMode"
            @click="switchView('achievement-editor')"
          >
            <div class="btn-icon">
              <img
                src="../../assets/ui/Achievements.png"
                class="icon-img"
                @error="handleIconError"
              />
            </div>
          </button>
        </span>
      </el-tooltip>
    </div>

    <!-- 中央编辑区域（支持拖入背包物品以删除，且不改变中间栏任何格子布局） -->
    <div
      class="central-edit-area"
      @dragover="hoverDeleteZone"
      @dragleave="leaveDeleteZone"
      @drop="dropOnDeleteZone($event, store)"
    >
      <!-- 物品查看器 -->
      <item-browser v-if="activeView === 'item-browser'" />

      <!-- 刷怪箱编辑器 -->
      <spawner-editor v-else-if="activeView === 'spawner-editor'" />

      <!-- 成就编辑器 -->
      <achievement-editor v-else-if="activeView === 'achievement-editor'" />

      <!-- 玩家属性编辑器 -->
      <player-attribute-editor v-else-if="activeView === 'attribute-editor' && activeTarget === 'player'" />

      <!-- 宠物属性编辑器 -->
      <pet-attribute-editor
        v-else-if="activeView === 'attribute-editor' && activeTarget && activeTarget !== 'player'"
        :pet-name="activeTarget"
        :pet-display-name="getPetDisplayName(activeTarget)"
      />

      <!-- 拖入删除视觉提示层（纯覆盖层，pointer-events: none，不引起任何布局偏移） -->
      <div v-if="isHoveringDeleteZone" class="delete-drop-overlay">
        <div class="delete-drop-badge">{{ t('middleEditor.deleteDropBadge') }}</div>
      </div>
    </div>

    <!-- 右侧切换按钮 -->
    <div class="right-switch-buttons">
      <!-- 玩家属性按钮 -->
      <el-tooltip :content="t('middleEditor.playerAttributesTooltip')" placement="left">
        <button
          class="switch-btn"
          :class="{ active: activeTarget === 'player' }"
          @click="switchToPlayer"
        >
          <div class="btn-icon">
            <img
              :src="getUIAssetPath('PlayerProperties.png')"
              class="icon-img"
              @error="handleIconError"
            />
          </div>
          <span class="btn-label">{{ t('middleEditor.player') }}</span>
        </button>
      </el-tooltip>

      <div class="divider"></div>

      <!-- 宠物按钮标题 -->
      <div class="pet-section-title">{{ t('middleEditor.pets') }}</div>

      <!-- 宠物按钮列表 -->
      <div class="pet-buttons">
        <el-tooltip
          v-for="pet in petList"
          :key="pet.name"
          :content="
            pet.unlocked
              ? t('middleEditor.petAttributesTooltip', { pet: pet.displayName })
              : t('middleEditor.petLockedTooltip', { pet: pet.displayName })
          "
          placement="left"
        >
          <span class="tooltip-anchor" :class="{ 'is-disabled': !pet.unlocked }">
            <button
              class="switch-btn pet-btn"
              :class="{
                active: activeTarget === pet.name,
                disabled: !pet.unlocked
              }"
              :disabled="!pet.unlocked"
              @click="switchToPet(pet.name)"
            >
              <img
                :src="pet.iconUrl"
                :alt="pet.displayName"
                class="pet-icon"
                @error="handleIconError"
              />
            </button>
          </span>
        </el-tooltip>
      </div>
    </div>
  </div>
</template>

<script setup>
import { ref, computed, watch } from 'vue';
import { useSaveEditorStore } from '../../stores/saveEditor';
import { useInventoryDrag } from '../../composables/useInventoryDrag';
import { useI18n } from '../../i18n';
import { difficultyToSuffix } from '../../utils/difficulty';
import { getUIAssetPath } from '../../utils/assetPath';
import { buildPetList, getPetDisplayName, isPetUnlocked as checkPetUnlocked } from '../../utils/pets';
import AchievementEditor from '../Achievements/AchievementEditor.vue';
import ItemBrowser from './ItemBrowser.vue';
import SpawnerEditor from './SpawnerEditor.vue';
import PlayerAttributeEditor from '../Attributes/PlayerAttributeEditor.vue';
import PetAttributeEditor from '../Attributes/PetAttributeEditor.vue';

const store = useSaveEditorStore();
const { t } = useI18n();
const {
  isHoveringDeleteZone,
  hoverDeleteZone,
  leaveDeleteZone,
  dropOnDeleteZone
} = useInventoryDrag();
const activeView = ref('item-browser'); // 默认显示物品查看器
const activeTarget = ref(null); // null | 'player' | 宠物名称

// 创造模式没有成就系统
const isCreativeMode = computed(() => store.activeMode === 'creative');

const petList = computed(() => {
  const suffix = difficultyToSuffix(store.activeMode);
  return buildPetList(store.decryptedData, suffix);
});

// 切换难度或重新加载存档时，若当前停留在已禁用的成就页或未解锁宠物页，自动切回物品查看器
watch(
  [() => store.activeMode, () => store.decryptedData],
  () => {
    if (isCreativeMode.value && activeView.value === 'achievement-editor') {
      activeView.value = 'item-browser';
      activeTarget.value = null;
      return;
    }

    if (
      activeView.value === 'attribute-editor' &&
      activeTarget.value &&
      activeTarget.value !== 'player'
    ) {
      const suffix = difficultyToSuffix(store.activeMode);
      if (!checkPetUnlocked(store.decryptedData, activeTarget.value, suffix)) {
        activeView.value = 'item-browser';
        activeTarget.value = null;
      }
    }
  }
);

function switchView(view) {
  if (view === 'achievement-editor' && isCreativeMode.value) {
    return;
  }
  activeView.value = view;
  activeTarget.value = null;
}

function switchToPlayer() {
  activeView.value = 'attribute-editor';
  activeTarget.value = 'player';
}

function switchToPet(petName) {
  activeView.value = 'attribute-editor';
  activeTarget.value = petName;
}

function handleIconError(event) {
  console.warn('无法加载图标:', event.target.src);
}
</script>

<style scoped>
.middle-editor-container {
  display: flex;
  height: 100%;
  background: #f5f7fa;
}

.left-function-buttons {
  width: 70px;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 16px;
  padding: 20px 0;
  background: url('../../assets/ui/BasicUI.png') center/cover;
}

.function-btn {
  width: 64px;
  height: 56px;
  border: 2px solid #e4e7ed;
  background: url('../../assets/ui/Button.png') center/cover;
  cursor: pointer;
  transition: all 0.3s;
  display: flex;
  align-items: center;
  justify-content: center;
}

.tooltip-anchor {
  display: inline-flex;
}

.tooltip-anchor.is-disabled {
  cursor: not-allowed;
}

.function-btn:hover:not(.disabled) {
  border-color: #409eff;
  color: #409eff;
  transform: translateX(4px);
}

.function-btn.active {
  border-color: #409eff;
  background: url('../../assets/ui/ButtonClicked.png') center/cover;
  color: white;
  box-shadow: 0 4px 12px rgba(102, 126, 234, 0.4);
}

/* 与未解锁宠物按钮保持一致的禁用视觉效果 */
.function-btn.disabled {
  opacity: 0.3;
  cursor: not-allowed;
  pointer-events: none;
}

.function-btn.disabled .icon-img {
  filter: grayscale(100%) brightness(0.5);
}

.central-edit-area {
  flex: 1;
  overflow-y: auto;
  position: relative;
}

/* 拖入中间栏删除时的覆盖层：不占位、不触发子元素位移 */
.delete-drop-overlay {
  position: absolute;
  inset: 0;
  pointer-events: none;
  z-index: 50;
  border: 3px dashed rgba(255, 77, 79, 0.9);
  background: rgba(255, 77, 79, 0.14);
  display: flex;
  align-items: flex-start;
  justify-content: center;
  padding-top: 24px;
  box-sizing: border-box;
}

.delete-drop-badge {
  padding: 10px 22px;
  border-radius: 999px;
  background: rgba(220, 38, 38, 0.92);
  color: #ffffff;
  font-size: 15px;
  font-weight: 600;
  letter-spacing: 0.5px;
  box-shadow: 0 4px 16px rgba(0, 0, 0, 0.45);
}

.view-content {
  display: flex;
  align-items: center;
  justify-content: center;
  height: 100%;
  padding: 40px;
}

.right-switch-buttons {
  width: max-content;
  min-width: 84px;
  max-width: 132px;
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

.switch-btn {
  width: 100%;
  min-width: 64px;
  min-height: 64px;
  height: auto;
  border: 2px solid transparent;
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

.icon-img {
  width: 100%;
  height: 100%;
  object-fit: contain;
  filter: drop-shadow(0 2px 4px rgba(0, 0, 0, 0.3));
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
.right-switch-buttons::-webkit-scrollbar {
  width: 6px;
}

.right-switch-buttons::-webkit-scrollbar-track {
  background: rgba(0, 0, 0, 0.1);
}

.right-switch-buttons::-webkit-scrollbar-thumb {
  background: rgba(255, 255, 255, 0.2);
  border-radius: 3px;
}

.right-switch-buttons::-webkit-scrollbar-thumb:hover {
  background: rgba(255, 255, 255, 0.3);
}
</style>
