<template>
  <div class="difficulty-tabs">
    <el-tabs
      v-model="store.activeMode"
      type="card"
      @tab-change="handleTabChange"
    >
      <el-tab-pane
        v-for="mode in allModes"
        :key="mode.key"
        :label="mode.label"
        :name="mode.key"
        :disabled="!mode.enabled"
      >
      </el-tab-pane>
    </el-tabs>

    <div v-if="!store.decryptedData" class="empty-hint">
      {{ t('difficulty.loadSaveHint') }}
    </div>
  </div>
</template>

<script setup>
import { computed } from 'vue';
import { useSaveEditorStore } from '../../stores/saveEditor';
import { useI18n } from '../../i18n';

const store = useSaveEditorStore();
const { t } = useI18n();

// 所有可能的难度模式
const allModes = computed(() => {
  if (!store.decryptedData) {
    return [
      { key: 'creative', label: t('difficulty.creative'), enabled: false },
      { key: 'hardcore', label: t('difficulty.hardcore'), enabled: false },
      { key: 'survival', label: t('difficulty.survival'), enabled: false },
      { key: 'story', label: t('difficulty.story'), enabled: false }
    ];
  }

  return store.availableModes;
});

// 难度切换事件
function handleTabChange(newMode) {
  console.log(`切换到难度: ${newMode}`);
}
</script>

<style scoped>
.difficulty-tabs {
  min-height: 40px;
  padding: 0 16px;
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 8px 16px;
}

.empty-hint {
  color: #909399;
  font-size: 14px;
  white-space: nowrap;
}

:deep(.el-tabs) {
  flex: 0 1 auto;
  max-width: 100%;
}

:deep(.el-tabs__header) {
  margin: 0;
  border-bottom: none;
}

:deep(.el-tabs__item) {
  height: 40px;
  line-height: 40px;
  padding: 0 16px;
  font-weight: 500;
  white-space: nowrap;
}

:deep(.el-tabs__item.is-disabled) {
  opacity: 0.4;
  cursor: not-allowed;
  color: #c0c4cc;
}

:deep(.el-tabs__item.is-active) {
  color: #409eff;
  background-color: #ecf5ff;
}
</style>
