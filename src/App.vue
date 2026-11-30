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

      <div
        v-if="ENCRYPTION_ENABLED"
        class="save-mode"
        :class="{ disabled: !store.currentSaveFile }"
      >
        <el-switch
          v-model="saveEncrypted"
          :disabled="!store.currentSaveFile"
        />
        <span>{{ saveEncrypted ? '加密保存' : '明文保存' }}</span>
      </div>

      <el-button
        type="success"
        :disabled="!store.currentSaveFile"
        @click="handleSave"
      >
        保存修改
      </el-button>

      <el-button
        @click="openGitHub"
        circle
        title="访问 GitHub 仓库"
      >
        <svg height="20" width="20" viewBox="0 0 16 16" fill="currentColor">
          <path d="M8 0C3.58 0 0 3.58 0 8c0 3.54 2.29 6.53 5.47 7.59.4.07.55-.17.55-.38 0-.19-.01-.82-.01-1.49-2.01.37-2.53-.49-2.69-.94-.09-.23-.48-.94-.82-1.13-.28-.15-.68-.52-.01-.53.63-.01 1.08.58 1.23.82.72 1.21 1.87.87 2.33.66.07-.52.28-.87.51-1.07-1.78-.2-3.64-.89-3.64-3.95 0-.87.31-1.59.82-2.15-.08-.2-.36-1.02.08-2.12 0 0 .67-.21 2.2.82.64-.18 1.32-.27 2-.27.68 0 1.36.09 2 .27 1.53-1.04 2.2-.82 2.2-.82.44 1.1.16 1.92.08 2.12.51.56.82 1.27.82 2.15 0 3.07-1.87 3.75-3.65 3.95.29.25.54.73.54 1.48 0 1.07-.01 1.93-.01 2.2 0 .21.15.46.55.38A8.013 8.013 0 0016 8c0-4.42-3.58-8-8-8z"/>
        </svg>
      </el-button>

      <span v-if="store.currentSaveFile" class="current-file">
        当前存档: {{ store.currentSaveFile }}
        <el-tag
          v-if="ENCRYPTION_ENABLED"
          size="small"
          effect="dark"
          :type="store.currentSaveEncrypted ? 'success' : 'warning'"
        >
          {{ store.currentSaveEncrypted ? '加密' : '明文' }}
        </el-tag>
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
import { ref, watch, onMounted } from 'vue';
import { ElMessage, ElMessageBox } from 'element-plus';
import { Loading } from '@element-plus/icons-vue';
import { invoke } from '@tauri-apps/api/core';
import { open } from '@tauri-apps/plugin-dialog';
import { openUrl } from '@tauri-apps/plugin-opener';
import { useSaveEditorStore, ENCRYPTION_ENABLED } from './stores/saveEditor';
import SaveList from './components/SaveList/SaveList.vue';
import DifficultyTabs from './components/DifficultyTabs/DifficultyTabs.vue';
import MiddleEditor from './components/MiddleEditor/MiddleEditor.vue';
import InventoryDisplay from './components/InventoryDisplay/InventoryDisplay.vue';

const store = useSaveEditorStore();

// 保存时是否加密：加解密禁用期间恒为 false；重新启用后自动跟随存档格式
const saveEncrypted = ref(ENCRYPTION_ENABLED);

watch(
  () => store.currentSaveEncrypted,
  (value) => {
    if (ENCRYPTION_ENABLED && typeof value === 'boolean') {
      saveEncrypted.value = value;
    }
  }
);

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
  await store.saveSave({ encrypt: saveEncrypted.value });
}

// 打开GitHub仓库
async function openGitHub() {
  try {
    await openUrl('https://github.com/Stellaraven/Block-Story-Character-Editor');
  } catch (error) {
    console.error('打开GitHub仓库失败:', error);
    ElMessage.error('无法打开浏览器');
  }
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
  display: flex;
  align-items: center;
  gap: 8px;
}

.save-mode {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 6px 14px;
  border-radius: 18px;
  background: rgba(255, 255, 255, 0.18);
  color: white;
  font-size: 14px;
  white-space: nowrap;
}

.save-mode.disabled {
  opacity: 0.6;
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
