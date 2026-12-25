<template>
  <div class="item-browser-container">
    <!-- 搜索栏 -->
    <div class="search-bar">
      <el-input
        v-model="searchQuery"
        :placeholder="t('itemBrowser.searchPlaceholder')"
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

    <!-- 物品表格区域（静态固定网格，拖动物品时绝不改变格子位置） -->
    <div class="items-grid-wrapper">
      <div class="items-grid">
        <div
          v-for="element in filteredItems"
          :key="element.id"
          class="item-cell"
          draggable="true"
          @dragstart="handleDragStart($event, element)"
          @dragend="endDrag"
        >
          <!-- 物品图标 -->
          <div class="item-icon-wrapper">
            <img
              v-if="!failedIconIds.has(element.id)"
              :src="getItemIcon(element)"
              class="item-icon"
              alt=""
              draggable="false"
              @error="handleImageError(element)"
            />
            <div v-else class="item-placeholder">?</div>
          </div>

          <!-- 物品名称（随语言自动切换主副显示语言） -->
          <div class="item-names">
            <div class="item-name-primary" :title="getPrimaryItemName(element)">
              {{ getPrimaryItemName(element) }}
            </div>
            <div
              v-if="getSecondaryItemName(element)"
              class="item-name-secondary"
              :title="getSecondaryItemName(element)"
            >
              {{ getSecondaryItemName(element) }}
            </div>
          </div>
        </div>
      </div>

      <!-- 空状态提示 -->
      <el-empty
        v-if="filteredItems.length === 0"
        :description="t('itemBrowser.noMatch')"
        class="empty-state"
      />
    </div>
  </div>
</template>

<script setup>
import { ref, reactive, computed } from 'vue';
import { Search } from '@element-plus/icons-vue';
import { useInventoryDrag } from '../../composables/useInventoryDrag';
import { useI18n } from '../../i18n';
import { ITEMS } from '../../data/gameData';
import { convertIconPath } from '../../utils/assetPath';

const { startCatalogDrag, endDrag } = useInventoryDrag();
const { t, isZh } = useI18n();

function getPrimaryItemName(item) {
  return isZh.value ? (item.name_zh || item.name_en) : item.name_en;
}

function getSecondaryItemName(item) {
  if (isZh.value) {
    return item.name_en;
  }
  return item.name_zh && item.name_zh !== item.name_en ? item.name_zh : '';
}

// 搜索关键词
const searchQuery = ref('');

// 记录加载失败的物品图标 ID（不直接修改只读的编译期物品列表）
const failedIconIds = reactive(new Set());

// 编译期已按 ID 排序的全量物品列表
const totalItems = ITEMS.length;

// 筛选后的物品列表
const filteredItems = computed(() => {
  if (!searchQuery.value.trim()) {
    return ITEMS;
  }

  const query = searchQuery.value.toLowerCase();
  return ITEMS.filter(item => {
    const matchZh = item.name_zh.toLowerCase().includes(query);
    const matchEn = item.name_en.toLowerCase().includes(query);
    return matchZh || matchEn;
  });
});

// 获取物品图标路径 - 使用统一的资源路径工具函数
function getItemIcon(item) {
  if (!item.icon_path) return '';
  return convertIconPath(item.icon_path);
}

// 处理图片加载错误
function handleImageError(item) {
  failedIconIds.add(item.id);
}

// 搜索处理
function handleSearch() {
  // 搜索逻辑已经通过 computed 自动处理
}

// 从物品查看器拖出物品（仅复制数据，不改变自身网格位置）
function handleDragStart(event, item) {
  startCatalogDrag(
    event,
    {
      id: item.id,
      name_en: item.name_en,
      name_zh: item.name_zh,
      databaseID: item.databaseID,
      icon_path: item.icon_path
    },
    '.item-icon'
  );
}
</script>

<style scoped>
.item-browser-container {
  display: flex;
  flex-direction: column;
  height: 100%;
  background: url('../../assets/ui/Background.png') center/cover;
  overflow: hidden;
}

/* 搜索栏 */
.search-bar {
  padding: 20px;
  background: url('../../assets/ui/txtbox.png') center/cover;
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
  background: url('../../assets/ui/txtbox.png') center/cover;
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
  background: url('../../assets/ui/InventorySlot.png') center/contain no-repeat;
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

.item-name-primary {
  font-size: 12px;
  font-weight: bold;
  color: #000000;
  line-height: 1.2;
  overflow: hidden;
  text-overflow: ellipsis;
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow-wrap: break-word;
  word-break: normal;
  cursor: help;
  transition: color 0.2s;
}

.item-name-primary:hover {
  color: #3cff00;
}

.item-name-secondary {
  font-size: 12px;
  color: #ffffff;
  line-height: 1.1;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  cursor: help;
  transition: color 0.2s;
}

.item-name-secondary:hover {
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
