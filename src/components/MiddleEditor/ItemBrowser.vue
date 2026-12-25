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

          <!-- 物品名称：非英文译名统一位于顶部（同中文位，黑字加粗），英文 ID 始终保持底部白色小字幕 -->
          <div class="item-names" :title="getItemHoverTitle(element)">
            <div
              v-if="getLocalizedItemName(element)"
              class="item-name-local"
            >
              {{ getLocalizedItemName(element) }}
            </div>
            <div
              class="item-name-en"
              :class="{ 'is-only-line': !getLocalizedItemName(element) }"
            >
              {{ element.name_en }}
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
const { t, pickNonEnglishName, collectLocaleSearchTexts } = useI18n();

function getLocalizedItemName(item) {
  return pickNonEnglishName(item.names, item.name_zh, item.name_en);
}

function getItemHoverTitle(item) {
  const local = getLocalizedItemName(item);
  if (local && local !== item.name_en) {
    return `${local}\n${item.name_en}`;
  }
  return item.name_en;
}

// 搜索关键词
const searchQuery = ref('');

// 记录加载失败的物品图标 ID（不直接修改只读的编译期物品列表）
const failedIconIds = reactive(new Set());

// 编译期已按 ID 排序的全量物品列表
const totalItems = ITEMS.length;

// 筛选后的物品列表（支持跨五种语言全文检索）
const filteredItems = computed(() => {
  const query = searchQuery.value.trim().toLowerCase();
  if (!query) {
    return ITEMS;
  }

  return ITEMS.filter(item => {
    const candidates = collectLocaleSearchTexts(item.names, item.name_zh, item.name_en);
    return candidates.some(text => text.includes(query));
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
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 12px;
  align-content: start;
}

/* 单个物品单元格（固定高度与防溢出，确保任何语言长文本都不会撑破格子或挤压图标框） */
.item-cell {
  background: url('../../assets/ui/txtbox.png') center/cover;
  border: 2px solid rgba(102, 126, 234, 0.2);
  border-radius: 12px;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 4px;
  padding: 6px 4px;
  cursor: move;
  transition: all 0.3s;
  box-shadow: 0 3px 8px rgb(0, 0, 0);
  width: 100%;
  min-width: 0;
  height: 132px;
  overflow: hidden;
  box-sizing: border-box;
}

.item-cell:hover {
  border-color: #2afc00;
  transform: translateY(-4px);
  box-shadow: 0 6px 16px rgba(102, 126, 234, 0.3);
}

/* 物品图标容器（flex-shrink: 0 严格锁定尺寸，绝不被文本压缩缩小） */
.item-icon-wrapper {
  width: 68px;
  height: 68px;
  flex: 0 0 68px;
  display: flex;
  align-items: center;
  justify-content: center;
  background: url('../../assets/ui/InventorySlot.png') center/contain no-repeat;
  overflow: hidden;
}

.item-icon {
  width: 72%;
  height: 72%;
  object-fit: contain;
}

.item-placeholder {
  font-size: 28px;
  font-weight: bold;
  color: rgba(150, 150, 150, 0.5);
  user-select: none;
}

/* 物品名称区域（严格限制在单元格剩余高度内） */
.item-names {
  width: 100%;
  min-width: 0;
  flex: 1 1 auto;
  overflow: hidden;
  text-align: center;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 2px;
  padding: 0 2px;
}

/* 顶部非英文译名（简中/繁中/日文/俄文等统一位于中文位，最多两行省略） */
.item-name-local {
  width: 100%;
  font-size: 11px;
  font-weight: bold;
  color: #000000;
  line-height: 1.2;
  max-height: 2.4em;
  overflow: hidden;
  text-overflow: ellipsis;
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow-wrap: anywhere;
  word-break: break-word;
  cursor: help;
  transition: color 0.2s;
}

.item-name-local:hover {
  color: #3cff00;
}

/* 底部英文 ID（保持添加 i18n 前的白色小字幕样式） */
.item-name-en {
  width: 100%;
  font-size: 10px;
  color: #ffffff;
  line-height: 1.15;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  flex-shrink: 0;
  cursor: help;
  transition: color 0.2s;
}

/* 英文界面无顶部非英文行时，白色小字幕允许最多两行展示完整英文 ID */
.item-name-en.is-only-line {
  font-size: 11px;
  line-height: 1.2;
  max-height: 2.4em;
  white-space: normal;
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow-wrap: anywhere;
  word-break: break-word;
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
