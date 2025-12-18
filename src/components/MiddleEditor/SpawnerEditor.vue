<template>
  <div class="spawner-editor-container">

    <!-- 上方：刷怪箱预览区 (2行3列) -->
    <div class="spawner-preview-section">
      <div class="section-title">刷怪箱列表 (拖动到物品栏)</div>
      <draggable
        :list="displayedSpawners"
        :group="{ name: 'items', pull: 'clone', put: false }"
        :clone="cloneSpawner"
        :sort="false"
        item-key="name_en"
        class="spawner-grid"
      >
        <template #item="{ element: spawner }">
          <div
            class="spawner-cell"
            @mouseenter="showTooltip($event, spawner)"
            @mouseleave="hideTooltip(spawner)"
            @mousemove="updateTooltipPosition($event, spawner)"
          >
            <!-- 物品图标 -->
            <div class="spawner-icon-wrapper">
              <img
                v-if="!spawner.imageError"
                :src="getItemIcon(spawner)"
                class="spawner-icon"
                alt=""
                @error="handleImageError(spawner)"
              />
              <div v-else class="item-placeholder">?</div>
            </div>

            <!-- Tooltip -->
            <Teleport to="body">
              <div
                v-if="spawner.showTooltip"
                class="spawner-tooltip"
                :style="{ left: spawner.tooltipX + 'px', top: spawner.tooltipY + 'px' }"
              >
                <div class="tooltip-line">{{ formatSpawnerName(spawner.name_zh, currentMob.display_name_zh) }}</div>
                <div class="tooltip-line">怪物类型：{{ currentMob.display_name_en }}</div>
                <div class="tooltip-line">怪物ID：{{ currentMob.mob_id }}</div>
                <div class="tooltip-hint">💡 拖动到物品栏添加刷怪箱</div>
              </div>
            </Teleport>
          </div>
        </template>
      </draggable>
    </div>

    <!-- 下方：怪物选择区 -->
    <div class="mob-selection-section">
      <!-- 搜索栏 -->
      <div class="search-bar">
        <el-input
          v-model="searchQuery"
          placeholder="搜索怪物（中文/英文/ID）..."
          :prefix-icon="Search"
          clearable
          size="large"
          @input="handleSearch"
        >
          <template #suffix>
            <span class="search-count">{{ filteredMobs.length }} / {{ totalMobs }}</span>
          </template>
        </el-input>
      </div>

      <!-- 怪物ID表 (一行多列按钮) -->
      <div class="mob-buttons-wrapper">
        <div class="mob-buttons">
          <button
            v-for="mob in filteredMobs"
            :key="mob.mob_id"
            class="mob-btn"
            :class="{ active: currentMobId === mob.mob_id }"
            @click="selectMob(mob)"
            :title="`${mob.display_name_zh} / ${mob.display_name_en}`"
          >
            <div class="mob-btn-content">
              <span class="mob-type">{{ mob.mob_type }}</span>
              <span class="mob-separator">;</span>
              <span class="mob-name-en">{{ mob.display_name_en }}</span>
              <span class="mob-separator">;</span>
              <span class="mob-name-zh">{{ mob.display_name_zh }}</span>
              <span class="mob-separator">;</span>
              <span class="mob-id">{{ mob.mob_id }}</span>
            </div>
          </button>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup>
import { ref, computed, onMounted } from 'vue';
import { Search } from '@element-plus/icons-vue';
import draggable from 'vuedraggable';
import itemsDatabase from '../../assets/Items/items_database.json';
import mobMapping from '../../assets/Items/antique_spawner_mob_mapping.json';
import { convertIconPath } from '../../utils/assetPath';

// 可编辑的刷怪箱物品名称
const spawnerNames = [
  'Yellow Flower',
  'Spider Web',
  'Duck Spawner',
  'Nest',
  'Antique Spawner',
  'Desert Bird Spawner'
];

// 刷怪箱方块数据
const spawnerBlocks = ref([]);

// 用于 draggable 显示的列表
const displayedSpawners = computed({
  get: () => spawnerBlocks.value,
  set: () => {
    // 不允许修改源数据（只允许克隆）
  }
});

// 怪物列表
const allMobs = ref([]);
const totalMobs = computed(() => allMobs.value.length);

// 当前选中的怪物ID
const currentMobId = ref(0);

// 当前选中的怪物数据
const currentMob = computed(() => {
  return allMobs.value.find(m => m.mob_id === currentMobId.value) || allMobs.value[0];
});

// 搜索关键词
const searchQuery = ref('');

// 筛选后的怪物列表
const filteredMobs = computed(() => {
  if (!searchQuery.value.trim()) {
    return allMobs.value;
  }

  const query = searchQuery.value.toLowerCase();
  const results = allMobs.value.filter(mob => {
    const matchZh = mob.display_name_zh.toLowerCase().includes(query);
    const matchEn = mob.display_name_en.toLowerCase().includes(query);
    const matchId = mob.mob_id.toString().includes(query);
    return matchZh || matchEn || matchId;
  });

  // 按匹配度排序：完全匹配 > 开头匹配 > 包含匹配
  return results.sort((a, b) => {
    const getMatchScore = (mob) => {
      const zh = mob.display_name_zh.toLowerCase();
      const en = mob.display_name_en.toLowerCase();
      const id = mob.mob_id.toString();

      if (zh === query || en === query || id === query) return 3;
      if (zh.startsWith(query) || en.startsWith(query) || id.startsWith(query)) return 2;
      return 1;
    };

    const scoreA = getMatchScore(a);
    const scoreB = getMatchScore(b);

    if (scoreA !== scoreB) return scoreB - scoreA;
    return a.mob_id - b.mob_id; // ID 升序
  });
});

// 加载数据
onMounted(() => {
  // 加载刷怪箱方块
  spawnerBlocks.value = spawnerNames
    .map(name => {
      const item = itemsDatabase.items.find(item => item.name_en === name);
      if (item) {
        return {
          ...item,
          imageError: false,
          showTooltip: false,
          tooltipX: 0,
          tooltipY: 0
        };
      }
      return null;
    })
    .filter(item => item !== null);

  // 加载怪物数据
  allMobs.value = mobMapping.mappings || [];

  // 默认选中第一个怪物
  if (allMobs.value.length > 0) {
    currentMobId.value = allMobs.value[0].mob_id;
  }
});

// 获取物品图标路径
const getItemIcon = (item) => {
  try {
    return convertIconPath(item.icon_path);
  } catch (error) {
    console.error('图标路径转换失败:', item.name_en, error);
    return '';
  }
};

// 格式化刷怪箱名称（替换 {0} 占位符）
const formatSpawnerName = (nameZh, mobNameZh) => {
  if (!nameZh) return '';
  return nameZh.replace('{0}', mobNameZh);
};

// 处理图片加载错误
const handleImageError = (item) => {
  item.imageError = true;
};

// 选择怪物
const selectMob = (mob) => {
  currentMobId.value = mob.mob_id;
};

// 搜索处理
const handleSearch = () => {
  // computed 会自动更新 filteredMobs
};

// 克隆刷怪箱数据（拖拽到物品栏时）
const cloneSpawner = (original) => {
  // 返回包含怪物 ID 的刷怪箱数据
  return {
    id: original.id,
    name_en: original.name_en,
    name_zh: original.name_zh,
    databaseID: original.databaseID,
    icon_path: original.icon_path,
    data: currentMobId.value // 当前选中的怪物 ID
  };
};

// Tooltip 显示逻辑
const showTooltip = (event, spawner) => {
  spawner.showTooltip = true;
  updateTooltipPosition(event, spawner);
};

const hideTooltip = (spawner) => {
  spawner.showTooltip = false;
};

const updateTooltipPosition = (event, spawner) => {
  spawner.tooltipX = event.clientX + 10;
  spawner.tooltipY = event.clientY + 10;
};
</script>

<style scoped>
.spawner-editor-container {
  width: 100%;
  height: 100%;
  display: flex;
  flex-direction: column;
  background: url('../../assets/ui/BasicUI.png') center/cover;
  padding: 12px;
  gap: 12px;
  overflow: hidden;
}

/* ===== 刷怪箱预览区 (上方 2/7) ===== */
.spawner-preview-section {
  flex: 2;
  min-height: 0;
  display: flex;
  flex-direction: column;
  background: url('../../assets/ui/BasicUI.png') center/cover;
  border-radius: 8px;
  padding: 12px;
  gap: 8px;
}

.section-title {
  font-size: 14px;
  font-weight: 600;
  color: #87ceeb;
  text-align: center;
  border-bottom: 1px solid rgba(210, 180, 140, 0.3);
  flex-shrink: 0;
}

.spawner-grid {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  grid-template-rows: repeat(2, 1fr);
  flex: 1;
  min-height: 0;
  width: 100%;
}

.spawner-cell {
  position: relative;
  background: url('../../assets/ui/InventorySlot.png') center/contain no-repeat;
  border: 2px solid rgba(210, 180, 140, 0.6);
  display: flex;
  align-items: center;
  justify-content: center;
  cursor: grab;
  transition: all 0.2s ease;
  min-height: 80px; /* 确保有最小高度 */
}

.spawner-cell:active {
  cursor: grabbing;
}

.spawner-icon-wrapper {
  width: 80%;
  height: 80%;
  display: flex;
  align-items: center;
  justify-content: center;
}

.spawner-icon {
  max-width: 80%;
  max-height: 80%;
  object-fit: contain;
  image-rendering: pixelated;
  filter: drop-shadow(0 2px 4px rgba(0, 0, 0, 0.3));
}

.item-placeholder {
  width: 48px;
  height: 48px;
  background: rgba(255, 255, 255, 0.1);
  border: 2px dashed rgba(255, 255, 255, 0.3);
  border-radius: 4px;
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 24px;
  color: rgba(255, 255, 255, 0.5);
}

/* Tooltip 样式 */
.spawner-tooltip {
  position: fixed;
  background: url('../../assets/ui/semiop.png') center/cover;
  border: 2px solid rgba(210, 180, 140, 0.8);
  border-radius: 6px;
  padding: 10px 14px;
  pointer-events: none;
  z-index: 10000;
  box-shadow: 0 4px 12px rgba(0, 0, 0, 0.5);
  min-width: 200px;
}

.tooltip-line {
  color: #fff;
  font-size: 14px;
  line-height: 1.6;
  white-space: nowrap;
}

.tooltip-line:first-child {
  font-weight: bold;
  color: #ffd700;
  margin-bottom: 4px;
}

.tooltip-hint {
  color: #90ee90;
  font-size: 12px;
  font-style: italic;
  margin-top: 6px;
  padding-top: 6px;
  border-top: 1px solid rgba(255, 255, 255, 0.2);
  text-align: center;
}

/* ===== 怪物选择区 (下方 5/7) ===== */
.mob-selection-section {
  flex: 5;
  min-height: 0;
  display: flex;
  flex-direction: column;
  gap: 12px;
}

/* 搜索栏 */
.search-bar {
  flex-shrink: 0;
}

.search-count {
  font-size: 12px;
  color: #999;
  margin-right: 8px;
}

/* 怪物按钮列表 */
.mob-buttons-wrapper {
  flex: 1;
  min-height: 0;
  overflow: hidden;
  background: url('../../assets/ui/BasicUI.png') center/cover;
  border-radius: 8px;
  padding: 12px;
}

.mob-buttons {
  height: 100%;
  overflow-y: auto;
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  align-content: flex-start;
}

.mob-btn {
  flex: 0 0 auto;
  height: 48px;
  padding: 0 16px;
  background: url('../../assets/ui/txtbox.png') center/cover;
  border: 2px solid rgba(210, 180, 140, 0.5);
  border-radius: 6px;
  cursor: pointer;
  transition: all 0.2s ease;
  display: flex;
  align-items: center;
  justify-content: center;
  white-space: nowrap;
}

.mob-btn:hover {
  background: url('../../assets/ui/txtboxselected.png') center/cover;
  border-color: rgba(255, 215, 0, 0.7);
  transform: translateY(-2px);
}

.mob-btn.active {
  background: url('../../assets/ui/txtboxactive.png') center/cover;
  border-color: rgba(255, 215, 0, 1);
  box-shadow: 0 0 12px rgba(255, 215, 0, 0.5);
}

.mob-btn-content {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: 13px;
  color: #fff;
}

.mob-type {
  font-weight: 500;
  color: #00ff00;
  font-style: bold;
}

.mob-name-en {
  color: #ffffff;
  font-style: bold;
}

.mob-name-zh {
  color: #eeff00;
  font-style: bold;

}

.mob-id {
  color: #000000;
  font-weight: bold;
}

.mob-separator {
  color: rgba(255, 255, 255, 0.4);
}

/* 滚动条样式 */
.mob-buttons::-webkit-scrollbar {
  width: 8px;
}

.mob-buttons::-webkit-scrollbar-track {
  background: rgba(0, 0, 0, 0.2);
  border-radius: 4px;
}

.mob-buttons::-webkit-scrollbar-thumb {
  background: rgba(210, 180, 140, 0.5);
  border-radius: 4px;
}

.mob-buttons::-webkit-scrollbar-thumb:hover {
  background: rgba(210, 180, 140, 0.7);
}
</style>
