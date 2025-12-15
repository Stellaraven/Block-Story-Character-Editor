<template>
  <div class="item-browser-container">
    <!-- 搜索栏 -->
    <div class="search-bar">
      <el-input
        v-model="searchQuery"
        placeholder="搜索物品（中文/英文）..."
        :prefix-icon="Search"
        clearable
        size="large"
        @input="handleSearch"
      >
        <template #suffix>
          <span class="search-count">{{ filteredItems.length }} / {{ totalItems }}</span>
        </template>
      </el-input>
    </div>

    <!-- 物品表格区域 -->
    <div class="items-grid-wrapper">
      <draggable
        v-model="displayedItems"
        :group="{ name: 'items', pull: 'clone', put: ['inventory'] }"
        :clone="cloneItem"
        :sort="false"
        item-key="id"
        class="items-grid"
        @change="handleDragChange"
      >
        <template #item="{ element }">
          <div class="item-cell">
            <!-- 物品图标 -->
            <div class="item-icon-wrapper">
              <img
                v-if="!element.imageError"
                :src="getItemIcon(element)"
                class="item-icon"
                alt=""
                @error="handleImageError(element)"
              />
              <div v-else class="item-placeholder">?</div>
            </div>

            <!-- 物品名称 -->
            <div class="item-names">
              <div class="item-name-zh" :title="element.name_zh">{{ element.name_zh }}</div>
              <div class="item-name-en" :title="element.name_en">{{ element.name_en }}</div>
            </div>
          </div>
        </template>
      </draggable>

      <!-- 空状态提示 -->
      <el-empty
        v-if="filteredItems.length === 0"
        description="未找到匹配的物品"
        class="empty-state"
      />
    </div>
  </div>
</template>

<script setup>
import { ref, computed, onMounted, reactive } from 'vue';
import { Search } from '@element-plus/icons-vue';
import draggable from 'vuedraggable';
import itemsDatabase from '../../assets/Items/items_database.json';

// 搜索关键词
const searchQuery = ref('');

// 物品列表 (按 ID 排序)
const allItems = ref([]);
const totalItems = computed(() => allItems.value.length);

// 筛选后的物品列表
const filteredItems = computed(() => {
  if (!searchQuery.value.trim()) {
    return allItems.value;
  }

  const query = searchQuery.value.toLowerCase();
  return allItems.value.filter(item => {
    const matchZh = item.name_zh.toLowerCase().includes(query);
    const matchEn = item.name_en.toLowerCase().includes(query);
    return matchZh || matchEn;
  });
});

// 用于 draggable 显示的列表
const displayedItems = computed({
  get: () => filteredItems.value,
  set: () => {
    // 不允许修改源数据（只允许克隆）
  }
});

// 加载物品数据库
onMounted(() => {
  loadItemsDatabase();
});

function loadItemsDatabase() {
  try {
    // 从 items_database.json 加载数据
    const items = itemsDatabase.items || [];

    // 按 ID 排序
    const sortedItems = items
      .map(item => ({
        ...item,
        imageError: false // 添加图片错误标记
      }))
      .sort((a, b) => a.id - b.id);

    allItems.value = sortedItems;

    console.log(`已加载 ${sortedItems.length} 个物品`);
  } catch (error) {
    console.error('加载物品数据库失败:', error);
  }
}

// 获取物品图标路径
function getItemIcon(item) {
  if (!item.icon_path) return '';

  // 转换相对路径为实际资源路径
  const iconPath = item.icon_path
    .replace('../split_blocks/', '/src/assets/Items/split_blocks/')
    .replace('../split_blocks_transparent/', '/src/assets/Items/split_blocks_transparent/')
    .replace('../split_icons/', '/src/assets/Items/split_icons/');

  return iconPath;
}

// 处理图片加载错误
function handleImageError(item) {
  item.imageError = true;
}

// 搜索处理
function handleSearch() {
  // 搜索逻辑已经通过 computed 自动处理
}

// 克隆物品数据（拖拽到其他区域时）
function cloneItem(original) {
  return {
    id: original.id,
    name_en: original.name_en,
    name_zh: original.name_zh,
    databaseID: original.databaseID,
    icon_path: original.icon_path
  };
}

// 拖拽变化处理（处理物品删除）
function handleDragChange(event) {
  console.log('物品查看器拖拽事件:', event);

  // 处理从物品栏拖入的物品（删除操作）
  if (event.added) {
    const { element } = event.added;
    console.log(`🗑️ 删除物品: ${element.itemName || element.name_en}`);

    // 物品已经从源列表中移除（由 vue-draggable 自动处理）
    // 这里只需要记录日志即可
  }
}
</script>

<style scoped>
.item-browser-container {
  display: flex;
  flex-direction: column;
  height: 100%;
  background: url('./src/assets/ui/Background.png') center/cover;
  overflow: hidden;
}

/* 搜索栏 */
.search-bar {
  padding: 20px;
  background: url('./src/assets/ui/txtbox.png') center/cover;
  border-bottom: 2px solid rgba(102, 126, 234, 0.2);
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.1);
}

.search-count {
  color: #909399;
  font-size: 13px;
  font-weight: bold;
  padding: 0 8px;
}

/* 物品表格区域 */
.items-grid-wrapper {
  flex: 1;
  overflow-y: auto;
  padding: 20px;
  position: relative;
}

.items-grid {
  display: grid;
  grid-template-columns: repeat(4, 1fr);
  gap: 16px;
  min-height: 100%;
}

/* 单个物品单元格 */
.item-cell {
  background: url('./src/assets/ui/txtbox.png') center/cover;
  border: 2px solid rgba(102, 126, 234, 0.2);
  border-radius: 12px;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 8px;
  cursor: move;
  transition: all 0.3s;
  box-shadow: 0 3px 8px rgb(0, 0, 0);
  width: 72px;  /* 固定宽度为 64 像素 */
  min-width: 72px;
  max-width: 72px;
  max-height: 128px;
}

.item-cell:hover {
  border-color: #2afc00;
  transform: translateY(-4px);
  box-shadow: 0 6px 16px rgba(102, 126, 234, 0.3);
}

/* 物品图标容器 */
.item-icon-wrapper {
  width: 80px;
  height: 80px;
  display: flex;
  align-items: center;
  justify-content: center;
  background: url('./src/assets/ui/InventorySlot.png') center/contain no-repeat;
  overflow: hidden;
}

.item-icon {
  width: 70%;
  height: 70%;
  object-fit: contain;
}

.item-placeholder {
  font-size: 32px;
  font-weight: bold;
  color: rgba(150, 150, 150, 0.5);
  user-select: none;
}

/* 物品名称 */
.item-names {
  width: 100%;
  text-align: center;
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.item-name-zh {
  font-size: 12px;
  font-weight: bold;
  color: #000000;
  line-height: 1.2;
  overflow: hidden;
  text-overflow: ellipsis;
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  word-break: break-all;
  cursor: help;
  transition: color 0.2s;
}

.item-name-zh:hover {
  color: #3cff00;
}

.item-name-en {
  font-size: 12px;
  color: #ffffff;
  line-height: 1.1;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  word-break: break-all;
  cursor: help;
  transition: color 0.2s;
}

.item-name-en:hover {
  color: #51ff00;
}

/* 空状态 */
.empty-state {
  position: absolute;
  top: 50%;
  left: 50%;
  transform: translate(-50%, -50%);
  background: rgba(255, 255, 255, 0.95);
  border-radius: 16px;
  padding: 40px;
}

/* 滚动条样式 */
.items-grid-wrapper::-webkit-scrollbar {
  width: 10px;
}

.items-grid-wrapper::-webkit-scrollbar-track {
  background: rgba(10, 0, 0, 0.1);
  border-radius: 5px;
}

.items-grid-wrapper::-webkit-scrollbar-thumb {
  background: rgba(255, 255, 255, 0.993);
  border-radius: 5px;
  transition: background 0.3s;
}

.items-grid-wrapper::-webkit-scrollbar-thumb:hover {
  background: rgba(102, 126, 234, 0.8);
}
</style>
