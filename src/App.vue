<template>
  <el-config-provider :locale="elementLocale">
    <div class="app-container">
      <!-- 顶部操作栏 -->
      <div class="top-bar">
        <div class="top-bar-actions">
          <el-button type="primary" @click="importSave">
            {{ t('topBar.importSave') }}
          </el-button>

          <el-tooltip
            :content="
              store.currentSaveFile
                ? t('topBar.exportSaveTooltip', { filename: store.currentSaveFile })
                : t('topBar.exportSaveDisabledTooltip')
            "
            placement="bottom"
          >
            <span class="btn-tooltip-wrap">
              <el-button
                type="primary"
                :disabled="!store.currentSaveFile"
                @click="exportCurrentSave"
              >
                {{ t('topBar.exportSave') }}
              </el-button>
            </span>
          </el-tooltip>

          <el-button
            type="info"
            :disabled="!store.currentSaveFile"
            @click="handleExportJson"
          >
            {{ t('topBar.exportJson') }}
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
            <span>{{ saveEncrypted ? t('topBar.saveEncrypted') : t('topBar.savePlain') }}</span>
          </div>

          <el-button
            type="primary"
            :disabled="store.saveList.length === 0"
            @click="exportAllSaves"
          >
            {{ t('topBar.exportAllSaves') }}
          </el-button>

          <el-tooltip :content="t('topBar.githubTooltip')" placement="bottom">
            <el-button @click="openGitHub" circle>
              <svg height="20" width="20" viewBox="0 0 16 16" fill="currentColor">
                <path d="M8 0C3.58 0 0 3.58 0 8c0 3.54 2.29 6.53 5.47 7.59.4.07.55-.17.55-.38 0-.19-.01-.82-.01-1.49-2.01.37-2.53-.49-2.69-.94-.09-.23-.48-.94-.82-1.13-.28-.15-.68-.52-.01-.53.63-.01 1.08.58 1.23.82.72 1.21 1.87.87 2.33.66.07-.52.28-.87.51-1.07-1.78-.2-3.64-.89-3.64-3.95 0-.87.31-1.59.82-2.15-.08-.2-.36-1.02.08-2.12 0 0 .67-.21 2.2.82.64-.18 1.32-.27 2-.27.68 0 1.36.09 2 .27 1.53-1.04 2.2-.82 2.2-.82.44 1.1.16 1.92.08 2.12.51.56.82 1.27.82 2.15 0 3.07-1.87 3.75-3.65 3.95.29.25.54.73.54 1.48 0 1.07-.01 1.93-.01 2.2 0 .21.15.46.55.38A8.013 8.013 0 0016 8c0-4.42-3.58-8-8-8z"/>
              </svg>
            </el-button>
          </el-tooltip>

          <!-- 语言切换下拉菜单 -->
          <el-tooltip :content="t('language.switchTooltip')" placement="bottom">
            <el-dropdown trigger="click" @command="handleLocaleChange">
              <el-button class="lang-switch-btn">
                <svg class="lang-icon" viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                  <circle cx="12" cy="12" r="10" />
                  <line x1="2" y1="12" x2="22" y2="12" />
                  <path d="M12 2a15.3 15.3 0 0 1 4 10 15.3 15.3 0 0 1-4 10 15.3 15.3 0 0 1-4-10 15.3 15.3 0 0 1 4-10z" />
                </svg>
                <span>{{ localeMeta.label }}</span>
              </el-button>
              <template #dropdown>
                <el-dropdown-menu>
                  <el-dropdown-item
                    v-for="item in availableLocales"
                    :key="item.code"
                    :command="item.code"
                    :class="{ 'is-active-locale': locale === item.code }"
                  >
                    <span class="locale-option-label">{{ item.label }}</span>
                    <span v-if="locale === item.code" class="locale-option-check">✓</span>
                  </el-dropdown-item>
                </el-dropdown-menu>
              </template>
            </el-dropdown>
          </el-tooltip>
        </div>

        <el-tooltip
          v-if="store.currentSaveFile"
          :content="t('topBar.currentSave', { filename: store.currentSaveFile })"
          placement="bottom"
        >
          <span class="current-file">
            <span class="current-file-text">
              {{ t('topBar.currentSave', { filename: store.currentSaveFile }) }}
            </span>
            <el-tag
              v-if="ENCRYPTION_ENABLED"
              size="small"
              effect="dark"
              :type="store.currentSaveEncrypted ? 'success' : 'warning'"
            >
              {{ store.currentSaveEncrypted ? t('topBar.tagEncrypted') : t('topBar.tagPlain') }}
            </el-tag>
          </span>
        </el-tooltip>
      </div>

      <!-- 主内容区域 -->
      <div class="main-content">
        <!-- 左侧存档列表 -->
        <div class="left-sidebar">
          <save-list />
        </div>

        <!-- 中间和右侧区域 -->
        <div class="content-wrapper">
          <!-- 难度选项卡与右侧操作按钮 -->
          <div class="difficulty-tabs-bar">
            <div class="difficulty-tabs-left">
              <difficulty-tabs />
            </div>

            <div class="difficulty-bar-actions">
              <el-button
                type="warning"
                :disabled="!store.currentSaveFile"
                @click="handleResetDaily"
              >
                {{ t('topBar.resetDailyQuests') }}
              </el-button>

              <el-button
                type="success"
                :disabled="!store.currentSaveFile"
                @click="handleSave"
              >
                {{ t('topBar.saveChanges') }}
              </el-button>
            </div>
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
  </el-config-provider>
</template>

<script setup>
import { ref, watch, onMounted } from 'vue';
import { ElMessage, ElMessageBox } from 'element-plus';
import { invoke } from '@tauri-apps/api/core';
import { open } from '@tauri-apps/plugin-dialog';
import { openUrl } from '@tauri-apps/plugin-opener';
import { useSaveEditorStore, ENCRYPTION_ENABLED } from './stores/saveEditor';
import { useI18n } from './i18n';
import SaveList from './components/SaveList/SaveList.vue';
import DifficultyTabs from './components/DifficultyTabs/DifficultyTabs.vue';
import MiddleEditor from './components/MiddleEditor/MiddleEditor.vue';
import InventoryDisplay from './components/InventoryDisplay/InventoryDisplay.vue';

const store = useSaveEditorStore();
const { locale, localeMeta, elementLocale, availableLocales, setLocale, t } = useI18n();

function handleLocaleChange(code) {
  setLocale(code);
}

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

// 弹出文件夹选择框（默认定位到游戏存档路径）
async function pickSaveFolder(title) {
  let defaultPath = null;
  try {
    defaultPath = await invoke('get_default_save_path');
  } catch (err) {
    console.log('无法获取默认存档路径:', err);
  }

  return await open({
    directory: true,
    multiple: false,
    defaultPath,
    title
  });
}

// 导入存档
async function importSave() {
  try {
    const folderPath = await pickSaveFolder(t('dialogs.selectImportFolder'));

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
              t('dialogs.importConflictMessage'),
              t('dialogs.fileConflictTitle'),
              {
                confirmButtonText: t('dialogs.overwrite'),
                cancelButtonText: t('dialogs.cancel'),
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
            ElMessage.info(t('messages.importCancelled'));
            return;
          }
        } else {
          // 其他错误,直接抛出
          throw error;
        }
      }

      if (importedFiles && importedFiles.length > 0) {
        ElMessage.success(t('messages.importSuccess', { count: importedFiles.length }));

        // 刷新存档列表
        await store.loadSaveList();
      } else {
        ElMessage.warning(t('messages.importEmpty'));
      }
    } catch (error) {
      ElMessage.error(t('messages.importFailed', { error }));
    } finally {
      store.isLoading = false;
    }
  } catch (error) {
    console.error('导入存档错误:', error);
    ElMessage.error(t('messages.importFailed', { error }));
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

// 单独导出当前已打开的 .chr 存档到目标文件夹
async function exportCurrentSave() {
  const targetFile = store.currentSaveFile;
  if (!targetFile) {
    ElMessage.warning(t('messages.selectSaveFirst'));
    return;
  }

  try {
    const folderPath = await pickSaveFolder(
      t('dialogs.selectExportSingleFolder', { filename: targetFile })
    );
    if (!folderPath) {
      return;
    }

    store.isLoading = true;
    try {
      try {
        await invoke('export_single_save_to_folder', {
          filename: targetFile,
          targetFolder: folderPath,
          overwrite: false
        });
      } catch (error) {
        if (error.toString().includes('已存在')) {
          try {
            await ElMessageBox.confirm(
              t('dialogs.exportConflictMessage', { detail: error }),
              t('dialogs.fileConflictTitle'),
              {
                confirmButtonText: t('dialogs.overwrite'),
                cancelButtonText: t('dialogs.cancel'),
                type: 'warning'
              }
            );

            await invoke('export_single_save_to_folder', {
              filename: targetFile,
              targetFolder: folderPath,
              overwrite: true
            });
          } catch {
            ElMessage.info(t('messages.exportCancelled'));
            return;
          }
        } else {
          throw error;
        }
      }

      ElMessage.success(
        t('messages.exportSingleSuccess', { filename: targetFile, folder: folderPath })
      );
    } catch (error) {
      ElMessage.error(t('messages.exportFailed', { error }));
    } finally {
      store.isLoading = false;
    }
  } catch (error) {
    console.error('单独导出存档错误:', error);
    ElMessage.error(t('messages.exportFailed', { error }));
  }
}

// 批量导出 Dumpedchr 内所有 .chr 存档到指定文件夹
async function exportAllSaves() {
  try {
    const folderPath = await pickSaveFolder(t('dialogs.selectExportAllFolder'));

    if (!folderPath) {
      return;
    }

    store.isLoading = true;
    try {
      let exportedFiles;
      try {
        exportedFiles = await invoke('export_saves_to_folder', {
          targetFolder: folderPath,
          overwrite: false
        });
      } catch (error) {
        if (error.toString().includes('已存在')) {
          try {
            await ElMessageBox.confirm(
              t('dialogs.exportConflictMessage', { detail: error }),
              t('dialogs.fileConflictTitle'),
              {
                confirmButtonText: t('dialogs.overwrite'),
                cancelButtonText: t('dialogs.cancel'),
                type: 'warning'
              }
            );

            exportedFiles = await invoke('export_saves_to_folder', {
              targetFolder: folderPath,
              overwrite: true
            });
          } catch {
            ElMessage.info(t('messages.exportCancelled'));
            return;
          }
        } else {
          throw error;
        }
      }

      if (exportedFiles && exportedFiles.length > 0) {
        ElMessage.success(
          t('messages.exportAllSuccess', { count: exportedFiles.length, folder: folderPath })
        );
      } else {
        ElMessage.warning(t('messages.exportNoChr'));
      }
    } catch (error) {
      ElMessage.error(t('messages.exportFailed', { error }));
    } finally {
      store.isLoading = false;
    }
  } catch (error) {
    console.error('导出所有存档错误:', error);
    ElMessage.error(t('messages.exportFailed', { error }));
  }
}

// 打开GitHub仓库
async function openGitHub() {
  try {
    await openUrl('https://github.com/Stellaraven/Block-Story-Character-Editor');
  } catch (error) {
    console.error('打开GitHub仓库失败:', error);
    ElMessage.error(t('messages.openBrowserFailed'));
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
  min-height: 72px;
  height: auto;
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 10px 16px;
  padding: 12px 20px;
  background: linear-gradient(135deg, #667eea 0%, #764ba2 100%);
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.1);
}

.top-bar-actions {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 10px 12px;
  min-width: 0;
}

.top-bar-actions :deep(.el-button + .el-button) {
  margin-left: 0;
}

.btn-tooltip-wrap {
  display: inline-flex;
}

.lang-switch-btn {
  background: rgba(255, 255, 255, 0.18);
  border-color: rgba(255, 255, 255, 0.35);
  color: #ffffff;
}

.lang-switch-btn:hover,
.lang-switch-btn:focus {
  background: rgba(255, 255, 255, 0.28);
  border-color: rgba(255, 255, 255, 0.6);
  color: #ffffff;
}

.lang-icon {
  flex-shrink: 0;
}

.locale-option-label {
  margin-right: 12px;
}

.locale-option-check {
  margin-left: auto;
  color: var(--el-color-primary);
  font-weight: bold;
}

:deep(.is-active-locale) {
  font-weight: 600;
  color: var(--el-color-primary);
}

.current-file {
  color: white;
  font-weight: bold;
  margin-left: auto;
  display: inline-flex;
  align-items: center;
  gap: 8px;
  max-width: 360px;
  min-width: 0;
}

.current-file-text {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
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
  min-width: 0;
  display: flex;
  flex-direction: column;
  overflow: hidden;
}

.difficulty-tabs-bar {
  min-height: 48px;
  height: auto;
  background: white;
  border-bottom: 1px solid #dcdfe6;
  display: flex;
  align-items: center;
  justify-content: space-between;
  flex-wrap: wrap;
  padding: 4px 16px 4px 0;
  gap: 8px 12px;
}

.difficulty-tabs-left {
  flex: 1 1 auto;
  min-width: 0;
}

.difficulty-bar-actions {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 8px 12px;
  flex-shrink: 0;
  margin-left: auto;
}

.difficulty-bar-actions :deep(.el-button + .el-button) {
  margin-left: 0;
}

.content-areas {
  flex: 1;
  min-height: 0;
  display: flex;
  overflow: hidden;
}

.middle-editor-area {
  flex: 1;
  min-width: 0;
  background: #f5f7fa;
  overflow-y: auto;
}

.right-data-display-area {
  flex: 1;
  min-width: 0;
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
