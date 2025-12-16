<template>
  <div class="app-container">
    <!-- 顶部操作栏 -->
    <div class="top-bar">
      <el-button type="primary" @click="importSave">
        导入存档
      </el-button>

      <el-button
        type="info"
        :disabled="!store.currentSaveFile"
        @click="handleExportJson"
      >
        导出JSON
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
  </div>
</template>

<script setup>
import { onMounted } from 'vue';
import { ElMessage, ElMessageBox } from 'element-plus';
import { Loading } from '@element-plus/icons-vue';
import { invoke } from '@tauri-apps/api/core';
import { open } from '@tauri-apps/plugin-dialog';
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
  try {
    // 获取默认存档路径
    let defaultPath;
    try {
      defaultPath = await invoke('get_default_save_path');
    } catch (err) {
      console.log('无法获取默认存档路径:', err);
      defaultPath = null;
    }

    // 弹出文件夹选择对话框
    const folderPath = await open({
      directory: true,
      multiple: false,
      defaultPath: defaultPath,
      title: '选择存档文件夹'
    });

    if (!folderPath) {
      return; // 用户取消
    }

    // 显示加载状态
    store.isLoading = true;

    try {
      // 先尝试不覆盖导入
      let importedFiles;
      try {
        importedFiles = await invoke('import_saves_from_folder', {
          folderPath: folderPath,
          overwrite: false
        });
      } catch (error) {
        // 如果有文件冲突,询问用户是否覆盖
        if (error.toString().includes('已存在')) {
          try {
            await ElMessageBox.confirm(
              '检测到存档文件夹中有与现有存档同名的文件。是否覆盖已存在的存档？',
              '文件冲突',
              {
                confirmButtonText: '覆盖',
                cancelButtonText: '取消',
                type: 'warning',
              }
            );

            // 用户确认覆盖,重新导入
            importedFiles = await invoke('import_saves_from_folder', {
              folderPath: folderPath,
              overwrite: true
            });
          } catch {
            // 用户取消
            ElMessage.info('已取消导入');
            return;
          }
        } else {
          // 其他错误,直接抛出
          throw error;
        }
      }

      if (importedFiles && importedFiles.length > 0) {
        ElMessage.success(`成功导入 ${importedFiles.length} 个存档文件`);

        // 刷新存档列表
        await store.loadSaveList();
      } else {
        ElMessage.warning('未找到可导入的存档文件');
      }
    } catch (error) {
      ElMessage.error(`导入失败: ${error}`);
    } finally {
      store.isLoading = false;
    }
  } catch (error) {
    console.error('导入存档错误:', error);
    ElMessage.error(`导入存档失败: ${error}`);
  }
}

// 导出JSON
async function handleExportJson() {
  await store.exportDecryptedJson();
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
