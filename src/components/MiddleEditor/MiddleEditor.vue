<template>
  <div class="middle-editor-container">
    <!-- 左侧功能切换按钮 -->
    <div class="left-function-buttons">
      <el-tooltip content="物品查看器" placement="right">
        <button
          class="function-btn"
          :class="{ active: activeView === 'item-browser' }"
          @click="switchView('item-browser')"
        >
          <el-icon :size="24"><Box /></el-icon>
        </button>
      </el-tooltip>

      <el-tooltip content="刷怪箱编辑器" placement="right">
        <button
          class="function-btn"
          :class="{ active: activeView === 'spawner-editor' }"
          @click="switchView('spawner-editor')"
        >
          <el-icon :size="24"><Grid /></el-icon>
        </button>
      </el-tooltip>

      <el-tooltip content="成就编辑器" placement="right">
        <button
          class="function-btn"
          :class="{ active: activeView === 'achievement-editor' }"
          @click="switchView('achievement-editor')"
        >
          <el-icon :size="24"><TrophyBase /></el-icon>
        </button>
      </el-tooltip>
    </div>

    <!-- 中央编辑区域 -->
    <div class="central-edit-area">
      <!-- 物品查看器 -->
      <div v-if="activeView === 'item-browser'" class="view-content">
        <el-empty description="物品查看器功能开发中" />
      </div>

      <!-- 刷怪箱编辑器 -->
      <div v-else-if="activeView === 'spawner-editor'" class="view-content">
        <el-empty description="刷怪箱编辑器功能开发中" />
      </div>

      <!-- 成就编辑器 -->
      <achievement-editor v-else-if="activeView === 'achievement-editor'" />

      <!-- 属性编辑器 -->
      <div v-else-if="activeTarget" class="view-content">
        <el-empty :description="`${activeTarget} 属性编辑器开发中`" />
      </div>
    </div>

    <!-- 右侧切换按钮 -->
    <div class="right-switch-buttons">
      <el-tooltip content="玩家属性" placement="left">
        <button
          class="switch-btn"
          :class="{ active: activeTarget === 'player' }"
          @click="switchToPlayer"
        >
          <el-icon :size="24"><User /></el-icon>
        </button>
      </el-tooltip>

      <el-divider style="margin: 8px 0" />

      <!-- 宠物按钮列表 -->
      <el-tooltip
        v-for="pet in petList"
        :key="pet.name"
        :content="pet.unlocked ? pet.displayName : `${pet.displayName} (未解锁)`"
        placement="left"
      >
        <button
          class="switch-btn"
          :class="{ active: activeTarget === pet.name, disabled: !pet.unlocked }"
          :disabled="!pet.unlocked"
          @click="switchToPet(pet.name)"
        >
          {{ pet.name.charAt(0) }}
        </button>
      </el-tooltip>
    </div>
  </div>
</template>

<script setup>
import { ref, computed } from 'vue';
import { Box, Grid, TrophyBase, User } from '@element-plus/icons-vue';
import { useSaveEditorStore } from '../../stores/saveEditor';
import { difficultyToSuffix } from '../../utils/difficulty';
import AchievementEditor from '../Achievements/AchievementEditor.vue';

const store = useSaveEditorStore();
const activeView = ref('achievement-editor'); // 默认显示成就编辑器
const activeTarget = ref(null); // null | 'player' | 宠物名称

// 宠物列表
const PET_NAMES = [
  'Drako', 'Arachy', 'Gontar', 'Slinki', 'Perseus',
  'Mech', 'Snowman', 'BabyAshkore', 'RainbowBasilisk',
  'Mati', 'Onyx', 'Daithir', 'Vairmut', 'Xordaraxus', 'Eldriar'
];

const petList = computed(() => {
  if (!store.decryptedData) {
    return PET_NAMES.map(name => ({
      name,
      displayName: name,
      unlocked: false
    }));
  }

  return PET_NAMES.map(name => ({
    name,
    displayName: name,
    unlocked: isPetUnlocked(name)
  }));
});

function isPetUnlocked(petName) {
  if (!store.decryptedData) return false;

  const suffix = difficultyToSuffix(store.activeMode);
  const inventoryKey = `${petName}_name_0${suffix}`;

  return store.decryptedData.hasOwnProperty(inventoryKey);
}

function switchView(view) {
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
</script>

<style scoped>
.middle-editor-container {
  display: flex;
  height: 100%;
  background: #f5f7fa;
}

.left-function-buttons {
  width: 80px;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 16px;
  padding: 20px 0;
  background: white;
  border-right: 1px solid #e4e7ed;
}

.function-btn {
  width: 48px;
  height: 48px;
  border: 2px solid #e4e7ed;
  border-radius: 12px;
  background: white;
  cursor: pointer;
  transition: all 0.3s;
  display: flex;
  align-items: center;
  justify-content: center;
  color: #606266;
}

.function-btn:hover {
  border-color: #409eff;
  color: #409eff;
  transform: translateX(4px);
}

.function-btn.active {
  border-color: #409eff;
  background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
  color: white;
  box-shadow: 0 4px 12px rgba(102, 126, 234, 0.4);
}

.central-edit-area {
  flex: 1;
  overflow-y: auto;
}

.view-content {
  display: flex;
  align-items: center;
  justify-content: center;
  height: 100%;
  padding: 40px;
}

.right-switch-buttons {
  width: 80px;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 8px;
  padding: 20px 0;
  background: white;
  border-left: 1px solid #e4e7ed;
  overflow-y: auto;
}

.switch-btn {
  width: 48px;
  height: 48px;
  border: 2px solid #e4e7ed;
  border-radius: 50%;
  background: white;
  cursor: pointer;
  transition: all 0.3s;
  display: flex;
  align-items: center;
  justify-content: center;
  color: #606266;
  font-weight: bold;
  font-size: 14px;
}

.switch-btn:hover:not(.disabled) {
  border-color: #67c23a;
  color: #67c23a;
  transform: scale(1.1);
}

.switch-btn.active {
  border-color: #67c23a;
  background: linear-gradient(135deg, #67c23a 0%, #85ce61 100%);
  color: white;
  box-shadow: 0 4px 12px rgba(103, 194, 58, 0.4);
}

.switch-btn.disabled {
  opacity: 0.3;
  cursor: not-allowed;
  pointer-events: none;
}
</style>
