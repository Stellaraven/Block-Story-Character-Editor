<template>
  <div
    class="save-list-container"
    @drop.prevent="handleDrop"
    @dragover.prevent="handleDragOver"
    @dragleave="handleDragLeave"
    :class="{ 'is-dragging': isDragging }"
  >
    <div class="header">
      <h3>存档列表</h3>
      <el-button
        size="small"
        type="primary"
        @click="refreshList"
        :loading="store.isLoading"
      >
        刷新
      </el-button>
    </div>

    <!-- 拖拽提示蒙层 -->
    <div v-if="isDragging" class="drop-overlay">
      <div class="drop-hint">
        <el-icon :size="64">
          <Upload />
        </el-icon>
        <p>释放以导入存档文件</p>
      </div>
    </div>

    <el-scrollbar height="100%">
      <div class="save-items">
        <div
          v-for="save in store.saveList"
          :key="save.filename"
          class="save-item"
          :class="{ active: store.currentSaveFile === save.filename }"
          @dblclick="loadSave(save.filename)"
        >
          <div class="save-icon">
            <el-icon :size="32">
              <Document />
            </el-icon>
          </div>

          <div class="save-info">
            <div class="save-name">{{ save.filename }}</div>
            <div class="save-time">{{ formatTime(save.last_modified) }}</div>
            <div class="save-size">{{ formatSize(save.file_size) }}</div>
          </div>
        </div>

        <el-empty
          v-if="store.saveList.length === 0"
          description="暂无存档文件"
        />
      </div>
    </el-scrollbar>
  </div>
</template>

<script setup>
import { ref } from 'vue';
import { Document, Upload } from '@element-plus/icons-vue';
import { ElMessage, ElMessageBox } from 'element-plus';
import { invoke } from '@tauri-apps/api/core';
import { useSaveEditorStore } from '../../stores/saveEditor';

const store = useSaveEditorStore();
const isDragging = ref(false);

// 刷新列表
async function refreshList() {
  await store.loadSaveList();
}

// 加载存档
async function loadSave(filename) {
  await store.decryptSave(filename);
}

// 格式化时间
function formatTime(timestamp) {
  if (!timestamp) return '';
  const date = new Date(timestamp * 1000);
  return date.toLocaleString('zh-CN');
}

// 格式化文件大小
function formatSize(bytes) {
  if (!bytes) return '0 B';
  const sizes = ['B', 'KB', 'MB', 'GB'];
  const i = Math.floor(Math.log(bytes) / Math.log(1024));
  return `${(bytes / Math.pow(1024, i)).toFixed(2)} ${sizes[i]}`;
}

// 拖拽进入
function handleDragOver(event) {
  isDragging.value = true;
}

// 拖拽离开
function handleDragLeave(event) {
  // 检查是否真正离开容器（而非子元素之间移动）
  if (event.target === event.currentTarget) {
    isDragging.value = false;
  }
}

// 处理文件拖放
async function handleDrop(event) {
  isDragging.value = false;

  const files = Array.from(event.dataTransfer.files);

  if (files.length === 0) {
    return;
  }

  // 筛选 .chr 文件
  const chrFiles = files.filter(file => file.name.endsWith('.chr'));

  if (chrFiles.length === 0) {
    ElMessage.warning('没有找到 .chr 存档文件');
    return;
  }

  store.isLoading = true;
  let successCount = 0;
  let failCount = 0;
  let conflictFiles = [];

  // 第一轮：尝试不覆盖导入，收集冲突文件
  for (const file of chrFiles) {
    try {
      await invoke('import_save_file', {
        sourcePath: file.path,
        overwrite: false
      });
      successCount++;
    } catch (error) {
      if (error.toString().includes('已存在')) {
        conflictFiles.push(file);
      } else {
        console.error(`导入文件 ${file.name} 失败:`, error);
        ElMessage.error(`导入 ${file.name} 失败: ${error}`);
        failCount++;
      }
    }
  }

  // 如果有冲突文件，询问用户是否覆盖
  if (conflictFiles.length > 0) {
    try {
      await ElMessageBox.confirm(
        `检测到 ${conflictFiles.length} 个同名存档文件：\n${conflictFiles.map(f => f.name).join('\n')}\n\n是否覆盖已存在的存档？`,
        '文件冲突',
        {
          confirmButtonText: '覆盖',
          cancelButtonText: '跳过',
          type: 'warning',
        }
      );

      // 用户确认覆盖，导入冲突文件
      for (const file of conflictFiles) {
        try {
          await invoke('import_save_file', {
            sourcePath: file.path,
            overwrite: true
          });
          successCount++;
        } catch (error) {
          console.error(`覆盖文件 ${file.name} 失败:`, error);
          ElMessage.error(`覆盖 ${file.name} 失败: ${error}`);
          failCount++;
        }
      }
    } catch {
      // 用户取消，跳过冲突文件
      ElMessage.info(`已跳过 ${conflictFiles.length} 个冲突文件`);
    }
  }

  // 刷新列表
  if (successCount > 0) {
    await store.loadSaveList();
    ElMessage.success(`成功导入 ${successCount} 个存档文件`);
  }

  if (failCount > 0 && successCount === 0) {
    ElMessage.error(`导入失败: ${failCount} 个文件`);
  }

  store.isLoading = false;
}
</script>

<style scoped>
.save-list-container {
  height: 100%;
  display: flex;
  flex-direction: column;
  padding: 16px;
  position: relative;
}

.save-list-container.is-dragging {
  background-color: #f0f9ff;
  border: 2px dashed #409eff;
}

.drop-overlay {
  position: absolute;
  top: 0;
  left: 0;
  right: 0;
  bottom: 0;
  background: rgba(64, 158, 255, 0.1);
  display: flex;
  align-items: center;
  justify-content: center;
  z-index: 100;
  pointer-events: none;
}

.drop-hint {
  text-align: center;
  color: #409eff;
}

.drop-hint p {
  margin-top: 16px;
  font-size: 18px;
  font-weight: bold;
}

.header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 16px;
}

.header h3 {
  margin: 0;
  font-size: 18px;
  font-weight: bold;
  color: #303133;
}

.save-items {
  padding: 8px 0;
}

.save-item {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 12px;
  border-radius: 8px;
  cursor: pointer;
  transition: all 0.3s;
  margin-bottom: 8px;
  border: 2px solid transparent;
}

.save-item:hover {
  background-color: #f5f7fa;
}

.save-item.active {
  background-color: #ecf5ff;
  border-color: #409eff;
}

.save-icon {
  flex-shrink: 0;
  color: #409eff;
}

.save-info {
  flex: 1;
  min-width: 0;
}

.save-name {
  font-weight: bold;
  color: #303133;
  margin-bottom: 4px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.save-time {
  font-size: 12px;
  color: #909399;
  margin-bottom: 2px;
}

.save-size {
  font-size: 11px;
  color: #c0c4cc;
}
</style>
