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

          <!-- 右侧 2/3：进度滑块 -->
          <div class="achievement-progress">
            <el-slider
              v-model="achievement.current_value"
              :min="1"
              :max="achievement.type_name === 'travel' ? 1000000 : achievement.max_value"
              :format-tooltip="formatTooltip"
              :disabled="achievement.is_completed"
              show-input
              :show-input-controls="true"
              @change="handleProgressChange(achievement)"
            />

            <div class="progress-text">
              {{ achievement.current_value }} / {{ achievement.max_value }}
            </div>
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
import { useSaveEditorStore } from '../../stores/saveEditor';
import { difficultyToSuffix } from '../../utils/difficulty';
import { ElMessage } from 'element-plus';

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
    achievements.value = await invoke('load_editable_achievements', {
      data: store.decryptedData,
      suffix
    });
  } catch (error) {
    ElMessage.error(`加载成就数据失败: ${error}`);
    console.error(error);
    achievements.value = [];
  }
}

function handleProgressChange(achievement) {
  // 禁止编辑已完成的成就
  if (achievement.is_completed) {
    ElMessage.warning('该成就已完成，无法修改进度');
    return;
  }

  // 验证输入范围
  if (achievement.current_value < 1) {
    achievement.current_value = 1;
  } else if (achievement.current_value > achievement.max_value) {
    // 对于距离类型的成就（travel），允许输入超过目标值的距离
    // 其他类型的成就限制在最大值以内
    if (achievement.type_name !== 'travel') {
      achievement.current_value = achievement.max_value;
    }
  }

  // 更新存档数据
  if (store.decryptedData) {
    store.decryptedData[achievement.key] = achievement.current_value;
  }

  // 检查是否达到完成状态
  if (achievement.current_value >= achievement.max_value) {
    achievement.is_completed = true;
    ElMessage.success(`成就"${achievement.title}"已完成！`);
  }
}

function formatTooltip(val) {
  const achievement = achievements.value.find(a => a.current_value === val);
  if (achievement) {
    return `${val} / ${achievement.max_value}`;
  }
  return val;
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
  gap: 16px;
}

.progress-text {
  min-width: 80px;
  text-align: left;
  font-size: 14px;
  font-weight: bold;
  color: #55ff00;
}

/* 自定义滑块样式 */
:deep(.el-slider) {
  flex: 1;
}

:deep(.el-slider__bar) {
  background: linear-gradient(90deg, #67c23a 0%, #85ce61 100%);
  height: 8px;
}

:deep(.el-slider__runway) {
  height: 8px;
  background-color: #f0f2f5;
}

:deep(.el-slider__button) {
  width: 20px;
  height: 20px;
  border: 3px solid #67c23a;
  background: rgb(255, 255, 255);
}

:deep(.el-slider__button:hover) {
  transform: scale(1.2);
}

:deep(.el-input-number) {
  width: 130px;
}

:deep(.el-input-number__increase),
:deep(.el-input-number__decrease) {
  background-color: #f5f7fa;
}

:deep(.el-input-number__increase:hover),
:deep(.el-input-number__decrease:hover) {
  background-color: #67c23a;
  color: white;
}
</style>
