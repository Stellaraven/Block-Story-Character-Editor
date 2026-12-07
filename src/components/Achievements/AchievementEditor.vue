<template>
  <div class="achievement-editor">
    <div class="editor-header">
      <h2>成就进度编辑器</h2>
      <el-tag v-if="store.activeMode" type="success">
        当前难度: {{ difficultyLabel }}
      </el-tag>
    </div>

    <el-empty v-if="!store.decryptedData" description="请先加载存档" />

    <div v-else-if="isCreativeMode" class="no-achievements">
      <el-empty description="创造模式不支持成就系统" />
    </div>

    <div v-else-if="achievements.length === 0" class="no-achievements">
      <el-empty description="当前难度下没有可编辑的成就" />
    </div>

    <template v-else>
      <!-- 搜索栏：支持按中文标题、英文标题与成就描述检索 -->
      <div class="search-bar">
        <el-input
          v-model="searchQuery"
          placeholder="搜索成就（中文名 / 英文名 / 描述）..."
          :prefix-icon="Search"
          clearable
          size="large"
        >
          <template #suffix>
            <span class="search-count">{{ filteredAchievements.length }} / {{ achievements.length }}</span>
          </template>
        </el-input>
      </div>

      <div v-if="filteredAchievements.length === 0" class="no-achievements">
        <el-empty description="未找到匹配的成就" />
      </div>

      <div v-else class="achievement-list">
        <div
          v-for="achievement in filteredAchievements"
          :key="`${achievement.key}_${achievement.title_en}`"
          class="achievement-row"
          :class="{ 'completed': achievement.is_completed }"
        >
          <!-- 左侧 1/3：成就名称（Tooltip 显示成就数据表中的 description） -->
          <el-tooltip
            :content="achievement.description || achievement.description_en || achievement.title"
            placement="left"
            effect="dark"
          >
            <div class="achievement-name">
              {{ achievement.title }}
              <el-tag v-if="achievement.is_completed" type="success" size="small" style="margin-left: 8px">
                已完成
              </el-tag>
            </div>
          </el-tooltip>

          <!-- 右侧 2/3：可拖动滑块（两侧带 - / + 按钮，内部数字支持双击编辑，最小值 0） -->
          <div class="achievement-progress">
            <AchievementProgressSlider
              :model-value="achievement.current_value"
              :min="0"
              :max="achievement.max_value"
              :disabled="achievement.is_completed"
              :allow-exceed-max="achievement.type_name === 'travel'"
              @commit="val => handleProgressCommit(achievement, val)"
            />
          </div>
        </div>
      </div>
    </template>
  </div>
</template>

<script setup>
import { ref, computed, onMounted, watch } from 'vue';
import { invoke } from '@tauri-apps/api/core';
import { Search } from '@element-plus/icons-vue';
import { ElMessage, ElMessageBox } from 'element-plus';
import { useSaveEditorStore } from '../../stores/saveEditor';
import { difficultyToSuffix } from '../../utils/difficulty';
import AchievementProgressSlider from './AchievementProgressSlider.vue';

const store = useSaveEditorStore();
const achievements = ref([]);
const searchQuery = ref('');

const isCreativeMode = computed(() => store.activeMode === 'creative');

// 按中英文标题及成就描述过滤
const filteredAchievements = computed(() => {
  const query = searchQuery.value.trim().toLowerCase();
  if (!query) return achievements.value;

  return achievements.value.filter(achievement => {
    const titleZh = (achievement.title || '').toLowerCase();
    const titleEn = (achievement.title_en || '').toLowerCase();
    const desc = (achievement.description || '').toLowerCase();
    const descEn = (achievement.description_en || '').toLowerCase();
    return (
      titleZh.includes(query) ||
      titleEn.includes(query) ||
      desc.includes(query) ||
      descEn.includes(query)
    );
  });
});

const difficultyLabel = computed(() => {
  const map = {
    creative: '创造',
    hardcore: '硬核',
    survival: '生存',
    story: '故事'
  };
  return map[store.activeMode] || '未知';
});

// 监听难度切换
watch(() => store.activeMode, async () => {
  if (store.decryptedData) {
    await loadAchievements();
  }
});

// 监听存档加载
watch(() => store.decryptedData, async (newData) => {
  if (newData) {
    await loadAchievements();
  }
});

onMounted(async () => {
  if (store.decryptedData) {
    await loadAchievements();
  }
});

async function loadAchievements() {
  // 创造模式没有成就系统，直接清空并不调用后端查询
  if (isCreativeMode.value) {
    achievements.value = [];
    return;
  }

  const suffix = difficultyToSuffix(store.activeMode);

  try {
    const loaded = await invoke('load_editable_achievements', {
      data: store.decryptedData,
      suffix
    });
    // 记录每个成就上次已确认的数值，便于取消完成时精准撤销
    achievements.value = loaded.map(item => ({
      ...item,
      committed_value: item.current_value
    }));
  } catch (error) {
    ElMessage.error(`加载成就数据失败: ${error}`);
    console.error(error);
    achievements.value = [];
  }
}

/**
 * 将已确认的新进度写入存档，并同步共享同一键名的关联成就（如载具距离类成就）
 */
function applyCommittedProgress(targetKey, newValue) {
  if (store.decryptedData) {
    store.decryptedData[targetKey] = newValue;
  }

  for (const item of achievements.value) {
    if (item.key !== targetKey) continue;
    item.current_value = newValue;
    item.committed_value = newValue;
    if (newValue >= item.max_value) {
      item.is_completed = true;
    }
  }
}

async function handleProgressCommit(achievement, rawValue) {
  // 禁止编辑已完成的成就
  if (achievement.is_completed) {
    ElMessage.warning('该成就已完成，无法修改进度');
    return;
  }

  // 校验并规整范围：最小值严格为 0，避免将需求为 1 的 Boss 击杀成就误抬到 1
  let nextValue = Number.isFinite(rawValue) ? Math.round(rawValue) : 0;
  if (nextValue < 0) {
    nextValue = 0;
  } else if (achievement.type_name !== 'travel' && nextValue > achievement.max_value) {
    nextValue = achievement.max_value;
  }

  const prevValue = achievement.committed_value;
  if (nextValue === prevValue) {
    achievement.current_value = prevValue;
    return;
  }

  // 找出所有共享该存档键且尚未完成、但新值会使其达到完成条件的成就
  const newlyCompleted = achievements.value.filter(
    item => item.key === achievement.key && !item.is_completed && nextValue >= item.max_value
  );

  if (newlyCompleted.length > 0) {
    // 弹窗询问期间先在滑块上预览目标值；若点否则撤销回 prevValue
    achievement.current_value = nextValue;

    const names = newlyCompleted.map(a => `「${a.title}」`).join('、');
    const confirmText =
      newlyCompleted.length === 1
        ? `当前进度将调整为 ${nextValue} / ${achievement.max_value}，已达到成就${names}的完成条件。是否确认完成该成就？（完成后将不可再修改）`
        : `当前进度将调整为 ${nextValue}，将同时达到成就${names}的完成条件。是否确认完成这些成就？（完成后将不可再修改）`;

    try {
      await ElMessageBox.confirm(confirmText, '确认完成成就', {
        confirmButtonText: '是，完成成就',
        cancelButtonText: '否，撤销修改',
        type: 'warning',
        distinguishCancelAndClose: true
      });

      applyCommittedProgress(achievement.key, nextValue);
      ElMessage.success(`成就${names}已完成！`);
    } catch {
      // 用户选择“否”或关闭弹窗：彻底撤销本次修改
      achievement.current_value = prevValue;
    }
    return;
  }

  // 未达到完成条件：直接写入
  applyCommittedProgress(achievement.key, nextValue);
}
</script>

<style scoped>
.achievement-editor {
  width: 100%;
  height: 100%;
  padding: 20px;
  overflow-y: auto;
  background: url('../../assets/ui/BasicUI.png') center/cover;
}

.editor-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  margin-bottom: 24px;
  padding-bottom: 16px;
  border-bottom: 2px solid #e4e7ed;
}

.editor-header h2 {
  margin: 0;
  font-size: 24px;
  font-weight: bold;
  color: #303133;
}

.search-bar {
  margin-bottom: 16px;
}

.search-count {
  color: #909399;
  font-size: 13px;
  font-weight: bold;
  padding: 0 8px;
}

.no-achievements {
  display: flex;
  align-items: center;
  justify-content: center;
  height: 400px;
}

.achievement-list {
  display: flex;
  flex-direction: column;
  background: url('../../assets/ui/BasicUI.png') center/cover;
  gap: 16px;
}

.achievement-row {
  display: flex;
  align-items: center;
  gap: 20px;
  padding: 20px;
  background: url('../../assets/ui/txtbox.png') center/cover;
  border-radius: 12px;
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.08);
  transition: all 0.3s;
  border: 2px solid transparent;
}

.achievement-row:hover {
  box-shadow: 0 4px 16px rgba(0, 0, 0, 0.12);
  border-color: #409eff;
  transform: translateY(-2px);
}

.achievement-row.completed {
  background: url('../../assets/ui/txtboxactive.png') center/cover;
}

.achievement-row.completed:hover {
  opacity: 0.85;
}

.achievement-name {
  flex: 0 0 30%;
  font-size: 16px;
  font-weight: bold;
  color: #303133;
  cursor: help;
  padding: 12px;
  background: url('../../assets/ui/Button.png') center/cover;
  color: white;
  border-radius: 8px;
  text-align: center;
  box-shadow: 0 2px 8px rgba(102, 126, 234, 0.3);
}

.achievement-name:hover {
  transform: scale(1.05);
  box-shadow: 0 4px 12px rgba(102, 126, 234, 0.5);
}

.achievement-progress {
  flex: 1;
  display: flex;
  align-items: center;
}
</style>
