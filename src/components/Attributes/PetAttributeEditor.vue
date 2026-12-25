<template>
  <div class="pet-attribute-editor">
    <div class="editor-header">
      <div class="title-section">
        <img
          :src="getPetIconPath(petName)"
          :alt="petDisplayName"
          class="pet-icon"
          @error="handleIconError"
        />
        <h3 class="title">{{ t('attributes.petTitle', { pet: petDisplayName }) }}</h3>
      </div>
      <div class="difficulty-info">
        <span class="label">{{ t('attributes.currentDifficulty') }}</span>
        <span class="value">{{ modeName }}</span>
      </div>
    </div>

    <div class="attributes-container">
      <div
        v-for="attr in attributes"
        :key="attr.key"
        class="attribute-row"
      >
        <!-- 左侧：属性标签 -->
        <div class="attribute-label">
          {{ attr.label }}
        </div>

        <!-- 右侧：数值输入框 -->
        <div class="attribute-input-wrapper">
          <input
            :value="attr.value"
            type="text"
            class="attribute-input"
            @input="handleInput(attr, $event)"
            @blur="handleBlur(attr)"
            @keydown.enter="handleEnter(attr, $event)"
            placeholder="0"
          />
          <span class="type-indicator">{{ attr.type === 'integer' ? 'Int' : 'Float' }}</span>
        </div>
      </div>
    </div>

    <div v-if="attributes.length === 0" class="empty-state">
      <p>{{ t('attributes.petEmpty') }}</p>
      <p class="hint">{{ t('attributes.petEmptyHint') }}</p>
    </div>
  </div>
</template>

<script setup>
import { computed } from 'vue';
import { useSaveEditorStore } from '../../stores/saveEditor';
import { useI18n } from '../../i18n';
import {
  PET_ATTRIBUTES,
  getPetAttributeKey,
  getPetAttributeLabel,
  convertToType,
  isValidNumber
} from '../../utils/attributeTranslations';
import { getUIAssetPath } from '../../utils/assetPath';
import { getPetIconPath as resolvePetAvatar } from '../../utils/pets';

const props = defineProps({
  petName: {
    type: String,
    required: true
  },
  petDisplayName: {
    type: String,
    required: true
  }
});

const store = useSaveEditorStore();
const { t } = useI18n();

// 当前难度名称
const modeName = computed(() => {
  const modeKey = store.activeMode;
  if (modeKey === 'creative' || modeKey === 'hardcore' || modeKey === 'survival' || modeKey === 'story') {
    return t(`difficulty.${modeKey}`);
  }
  return t('difficulty.unknown');
});

// 当前难度后缀
const currentSuffix = computed(() => store.currentSuffix);

// 加载宠物属性
const attributes = computed(() => {
  if (!store.decryptedData) return [];

  return PET_ATTRIBUTES.map(attr => {
    const fullKey = getPetAttributeKey(props.petName, attr.key, currentSuffix.value);
    const value = store.decryptedData[fullKey];

    return {
      key: attr.key,
      fullKey,
      label: getPetAttributeLabel(attr.key, attr.label),
      type: attr.type,
      value: value !== undefined ? value : ''
    };
  }).filter(attr => attr.value !== ''); // 只显示存在的属性
});

/**
 * 获取宠物图标路径（自动兼容 ui/ 头像与原始表导出的 split_icons/ 图标）
 */
function getPetIconPath(petName) {
  return resolvePetAvatar(petName);
}

/**
 * 处理图标加载错误
 */
function handleIconError(event) {
  console.warn('宠物图标加载失败:', event.target.src);
  // 使用默认图标
  event.target.src = getUIAssetPath('PlayerProperties.png');
}

/**
 * 处理输入事件
 */
function handleInput(attr, event) {
  let inputValue = event.target.value;

  // 只允许输入数字、小数点、负号
  if (!isValidNumber(inputValue)) {
    event.target.value = attr.value; // 恢复原值
    return;
  }

  // 不允许负数
  if (inputValue.startsWith('-')) {
    inputValue = inputValue.substring(1);
    event.target.value = inputValue;
  }

  // 临时更新显示值
  attr.value = inputValue;
}

/**
 * 处理失焦事件（保存数据）
 */
function handleBlur(attr) {
  if (!attr.value || attr.value === '') {
    attr.value = 0;
  }

  // 转换为正确的类型
  const numValue = convertToType(attr.value, attr.type);

  // 更新 store 中的数据
  store.decryptedData[attr.fullKey] = numValue;

  // 更新显示值
  attr.value = numValue;

  console.log(`[宠物属性] ${props.petDisplayName} - ${attr.label}: ${numValue} (${attr.type})`);
}

/**
 * 处理回车键（保存并失焦）
 */
function handleEnter(attr, event) {
  event.target.blur();
}
</script>

<style scoped>
.pet-attribute-editor {
  display: flex;
  flex-direction: column;
  height: 100%;
  background: url('../../assets/ui/BasicUI.png') center/cover;
  padding: 24px;
  overflow-y: auto;
}

.editor-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  flex-wrap: wrap;
  gap: 10px 16px;
  margin-bottom: 24px;
  padding-bottom: 16px;
  border-bottom: 2px solid rgba(255, 255, 255, 0.2);
}

.title-section {
  display: flex;
  align-items: center;
  gap: 16px;
}

.pet-icon {
  width: 48px;
  height: 48px;
  object-fit: contain;
  filter: drop-shadow(0 2px 6px rgba(0, 0, 0, 0.5));
}

.title {
  font-size: 24px;
  font-weight: bold;
  color: #ffffff;
  margin: 0;
  text-shadow: 2px 2px 4px rgba(0, 0, 0, 0.5);
}

.difficulty-info {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 8px 16px;
  background: rgba(0, 0, 0, 0.3);
  border-radius: 8px;
}

.difficulty-info .label {
  font-size: 14px;
  color: #aaaaaa;
}

.difficulty-info .value {
  font-size: 16px;
  font-weight: bold;
  color: #67c23a;
}

.attributes-container {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.attribute-row {
  display: flex;
  align-items: center;
  padding: 12px 16px;
  background: url('../../assets/ui/txtbox.png') center/cover;
  border: 2px solid rgba(255, 255, 255, 0.1);
  border-radius: 8px;
  transition: all 0.3s;
}

.attribute-row:hover {
  border-color: rgba(64, 158, 255, 0.5);
  box-shadow: 0 2px 8px rgba(64, 158, 255, 0.2);
}

.attribute-label {
  flex: 1;
  min-width: 0;
  padding-right: 12px;
  font-size: 16px;
  color: #ffffff;
  font-weight: 500;
  word-break: break-word;
  text-shadow: 1px 1px 2px rgba(0, 0, 0, 0.5);
}

.attribute-input-wrapper {
  display: flex;
  align-items: center;
  gap: 8px;
}

.attribute-input {
  width: 160px;
  height: 40px;
  padding: 8px 12px;
  font-size: 16px;
  color: #ffffff;
  background: rgba(0, 0, 0, 0.4);
  border: 2px solid rgba(255, 255, 255, 0.2);
  border-radius: 6px;
  outline: none;
  transition: all 0.3s;
  text-align: right;
}

.attribute-input:focus {
  border-color: #409eff;
  background: rgba(0, 0, 0, 0.6);
  box-shadow: 0 0 8px rgba(64, 158, 255, 0.4);
}

.attribute-input::placeholder {
  color: #666666;
}

.type-indicator {
  font-size: 12px;
  color: #999999;
  font-family: monospace;
  min-width: 40px;
  text-align: center;
}

.empty-state {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  height: 300px;
  color: #aaaaaa;
  font-size: 16px;
  gap: 8px;
}

.empty-state .hint {
  font-size: 14px;
  color: #777777;
}

/* 滚动条样式 */
.pet-attribute-editor::-webkit-scrollbar {
  width: 8px;
}

.pet-attribute-editor::-webkit-scrollbar-track {
  background: rgba(0, 0, 0, 0.2);
}

.pet-attribute-editor::-webkit-scrollbar-thumb {
  background: rgba(255, 255, 255, 0.3);
  border-radius: 4px;
}

.pet-attribute-editor::-webkit-scrollbar-thumb:hover {
  background: rgba(255, 255, 255, 0.5);
}
</style>
