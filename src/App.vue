<template>
  <div class="app-container">
    <!-- 顶部操作栏 -->
    <div class="top-bar">
      <el-button type="primary" @click="importSave">
        导入存档
      </el-button>

      <el-button
        type="warning"
        :disabled="!store.currentSaveFile"
        @click="handleResetDaily"
      >
        重置每日任务
      </el-button>

      <el-button
        type="success"
        :disabled="!store.currentSaveFile"
        @click="handleSave"
      >
        保存修改
      </el-button>

      <span v-if="store.currentSaveFile" class="current-file">
        当前存档: {{ store.currentSaveFile }}
      </span>
    </div>

    <!-- 主内容区域 -->
    <div class="main-content">
      <!-- 左侧存档列表 -->
      <div class="left-sidebar">
        <save-list />
      </div>

      <!-- 中间和右侧区域 -->
      <div class="content-wrapper">
        <!-- 难度选项卡 -->
        <div class="difficulty-tabs-bar">
          <difficulty-tabs />
        </div>

        <!-- 下方内容区 -->
        <div class="content-areas">
          <!-- 中间编辑区域 -->
          <div class="middle-editor-area">
            <middle-editor />
          </div>

          <!-- 右侧数据显示区域 -->
          <div class="right-data-display-area">
            <inventory-display />
          </div>
        </div>
      </div>
    </div>

    <!-- 加载遮罩 -->
    <div v-if="store.isLoading" class="loading-overlay">
      <el-icon class="is-loading" :size="60">
        <Loading />
      </el-icon>
      <p>加载中...</p>
    </div>
  </div>
</template>

<script setup>
import { onMounted } from 'vue';
import { ElMessage } from 'element-plus';
import { Loading } from '@element-plus/icons-vue';
import { useSaveEditorStore } from './stores/saveEditor';
import SaveList from './components/SaveList/SaveList.vue';
import DifficultyTabs from './components/DifficultyTabs/DifficultyTabs.vue';
import MiddleEditor from './components/MiddleEditor/MiddleEditor.vue';
import InventoryDisplay from './components/InventoryDisplay/InventoryDisplay.vue';

const store = useSaveEditorStore();

onMounted(async () => {
  // 启动时加载存档列表
  await store.loadSaveList();
});

// 导入存档
async function importSave() {
  ElMessage.info('导入功能尚未实现');
  // TODO: 实现导入逻辑
}

// 重置每日任务
async function handleResetDaily() {
  await store.resetDailyQuests();
}

// 保存修改
async function handleSave() {
  await store.saveSave();
}
</script>

<style scoped>
.app-container {
  width: 100vw;
  height: 100vh;
  display: flex;
  flex-direction: column;
  overflow: hidden;
  background-color: #f5f7fa;
}

.top-bar {
  height: 80px;
  display: flex;
  align-items: center;
  gap: 16px;
  padding: 0 20px;
  background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.1);
}

.current-file {
  color: white;
  font-weight: bold;
  margin-left: auto;
}

.main-content {
  flex: 1;
  display: flex;
  overflow: hidden;
}

.left-sidebar {
  width: 300px;
  min-width: 250px;
  background: white;
  border-right: 1px solid #dcdfe6;
  overflow-y: auto;
}

.content-wrapper {
  flex: 1;
  display: flex;
  flex-direction: column;
  overflow: hidden;
}

.difficulty-tabs-bar {
  height: 48px;
  background: white;
  border-bottom: 1px solid #dcdfe6;
}

.content-areas {
  flex: 1;
  display: flex;
  overflow: hidden;
}

.middle-editor-area {
  flex: 1;
  background: #f5f7fa;
  overflow-y: auto;
}

.right-data-display-area {
  flex: 1;
  background: white;
  border-left: 1px solid #dcdfe6;
  overflow-y: auto;
}

.loading-overlay {
  position: fixed;
  top: 0;
  left: 0;
  right: 0;
  bottom: 0;
  background: rgba(0, 0, 0, 0.7);
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  z-index: 9999;
  color: white;
  font-size: 18px;
}

.loading-overlay .is-loading {
  animation: rotating 2s linear infinite;
  margin-bottom: 20px;
}

@keyframes rotating {
  from {
    transform: rotate(0deg);
  }
  to {
    transform: rotate(360deg);
  }
}
</style>
