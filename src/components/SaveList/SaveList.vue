<template>
  <div class="save-list-container">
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
import { Document } from '@element-plus/icons-vue';
import { useSaveEditorStore } from '../../stores/saveEditor';

const store = useSaveEditorStore();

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
</script>

<style scoped>
.save-list-container {
  height: 100%;
  display: flex;
  flex-direction: column;
  padding: 16px;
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
