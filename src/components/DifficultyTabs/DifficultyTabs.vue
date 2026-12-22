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
      请先加载存档
    </div>
  </div>
</template>

<script setup>
import { computed } from 'vue';
import { useSaveEditorStore } from '../../stores/saveEditor';

const store = useSaveEditorStore();

// 所有可能的难度模式
const allModes = computed(() => {
  if (!store.decryptedData) {
    return [
      { key: 'creative', label: '创造', enabled: false },
      { key: 'hardcore', label: '硬核', enabled: false },
      { key: 'survival', label: '生存', enabled: false },
      { key: 'story', label: '故事', enabled: false }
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
  height: 100%;
  padding: 0 16px;
  display: flex;
  align-items: center;
  gap: 16px;
}

.empty-hint {
  color: #909399;
  font-size: 14px;
  white-space: nowrap;
}

:deep(.el-tabs) {
  flex: 0 0 auto;
}

:deep(.el-tabs__header) {
  margin: 0;
  border-bottom: none;
}

:deep(.el-tabs__item) {
  height: 40px;
  line-height: 40px;
  font-weight: 500;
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
