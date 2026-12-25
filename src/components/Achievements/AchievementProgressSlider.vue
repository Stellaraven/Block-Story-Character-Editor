<template>
  <div class="progress-slider-control" :class="{ disabled }">
    <!-- 左侧减号按钮 -->
    <el-tooltip :content="t('achievements.decreaseOne')" placement="top" :disabled="disabled || isEditing || displayValue <= min">
      <button
        type="button"
        class="step-btn step-minus"
        :disabled="disabled || isEditing || displayValue <= min"
        @click="stepBy(-1)"
      >
        −
      </button>
    </el-tooltip>

    <!-- 中间可拖动滑块（数值显示在滑块内部，支持双击编辑） -->
    <div
      ref="trackRef"
      class="slider-track"
      :class="{
        dragging: isDragging,
        editing: isEditing,
        disabled
      }"
      @pointerdown="handleTrackPointerDown"
    >
      <!-- 进度填充条 -->
      <div class="slider-fill" :style="{ width: `${fillPercent}%` }" />

      <!-- 滑块拖动指示柄 -->
      <div
        v-if="!disabled"
        class="slider-thumb"
        :style="{ left: `${fillPercent}%` }"
      />

      <!-- 滑块内部数值展示 / 双击编辑输入框 -->
      <div class="slider-center">
        <input
          v-if="isEditing"
          ref="inputRef"
          v-model="editText"
          type="text"
          inputmode="numeric"
          class="slider-inline-input"
          @pointerdown.stop
          @dblclick.stop
          @input="handleEditInput"
          @blur="commitEdit"
          @keydown.enter.prevent="commitEdit"
          @keydown.esc.prevent="cancelEdit"
        />
        <span
          v-else
          ref="valueTextRef"
          class="slider-value-text"
          :title="disabled ? '' : t('achievements.sliderHint')"
          @dblclick.stop="startEditing"
        >
          {{ displayValue }} / {{ max }}
        </span>
      </div>
    </div>

    <!-- 右侧加号按钮 -->
    <el-tooltip :content="t('achievements.increaseOne')" placement="top" :disabled="disabled || isEditing || (!allowExceedMax && displayValue >= max)">
      <button
        type="button"
        class="step-btn step-plus"
        :disabled="disabled || isEditing || (!allowExceedMax && displayValue >= max)"
        @click="stepBy(1)"
      >
        +
      </button>
    </el-tooltip>
  </div>
</template>

<script setup>
import { ref, computed, watch, nextTick, onUnmounted } from 'vue';
import { useI18n } from '../../i18n';

const { t } = useI18n();

const props = defineProps({
  modelValue: {
    type: Number,
    required: true
  },
  min: {
    type: Number,
    default: 0
  },
  max: {
    type: Number,
    required: true
  },
  disabled: {
    type: Boolean,
    default: false
  },
  // 距离类成就允许通过手动输入或 + 按钮超过目标值
  allowExceedMax: {
    type: Boolean,
    default: false
  }
});

const emit = defineEmits(['commit']);

const trackRef = ref(null);
const valueTextRef = ref(null);
const inputRef = ref(null);

const isDragging = ref(false);
const dragValue = ref(props.modelValue);

const isEditing = ref(false);
const editText = ref('');

// 指针拖拽会话状态（区分点击数值区双击与真实拖动）
let activePointerId = null;
let pointerStartX = 0;
let startedOnValueText = false;
let hasMoved = false;

// 外部值变化（如取消完成撤销、切换存档）时同步内部显示
watch(
  () => props.modelValue,
  (val) => {
    if (!isDragging.value) {
      dragValue.value = val;
    }
  }
);

const displayValue = computed(() => {
  return isDragging.value ? dragValue.value : props.modelValue;
});

const fillPercent = computed(() => {
  const span = Math.max(1, props.max - props.min);
  const ratio = (displayValue.value - props.min) / span;
  return Math.min(100, Math.max(0, ratio * 100));
});

function clampValue(val, allowOver = false) {
  const safeVal = Number.isFinite(val) ? Math.round(val) : props.min;
  if (safeVal < props.min) return props.min;
  if (!allowOver && safeVal > props.max) return props.max;
  return safeVal;
}

function calcValueFromClientX(clientX) {
  const track = trackRef.value;
  if (!track) return props.modelValue;
  const rect = track.getBoundingClientRect();
  if (rect.width <= 0) return props.modelValue;

  const ratio = Math.min(1, Math.max(0, (clientX - rect.left) / rect.width));
  return clampValue(props.min + ratio * (props.max - props.min), false);
}

// ========== 滑块拖动与点击交互 ==========

function attachWindowPointerListeners() {
  window.addEventListener('pointermove', handleWindowPointerMove);
  window.addEventListener('pointerup', handleWindowPointerUp);
  window.addEventListener('pointercancel', handleWindowPointerCancel);
}

function detachWindowPointerListeners() {
  window.removeEventListener('pointermove', handleWindowPointerMove);
  window.removeEventListener('pointerup', handleWindowPointerUp);
  window.removeEventListener('pointercancel', handleWindowPointerCancel);
}

function handleTrackPointerDown(event) {
  if (props.disabled || isEditing.value || event.button !== 0) return;

  activePointerId = event.pointerId;
  pointerStartX = event.clientX;
  hasMoved = false;
  startedOnValueText = Boolean(
    valueTextRef.value && valueTextRef.value.contains(event.target)
  );
  dragValue.value = props.modelValue;

  // 不使用 setPointerCapture，避免 Chromium/WebView2 劫持子节点 .slider-value-text 的 dblclick 事件
  attachWindowPointerListeners();
}

function handleWindowPointerMove(event) {
  if (activePointerId === null || event.pointerId !== activePointerId) return;

  if (!hasMoved && Math.abs(event.clientX - pointerStartX) >= 4) {
    hasMoved = true;
    isDragging.value = true;
  }

  if (hasMoved) {
    dragValue.value = calcValueFromClientX(event.clientX);
  }
}

function handleWindowPointerUp(event) {
  if (activePointerId === null || event.pointerId !== activePointerId) return;

  const moved = hasMoved;
  const onValue = startedOnValueText;
  const finalVal = calcValueFromClientX(event.clientX);

  resetPointerSession();

  // 拖动结束提交最终值；单击非数字区域直接跳转到点击位置；单击数字区域不跳转以便双击编辑
  if (moved || !onValue) {
    emit('commit', finalVal);
  }
}

function handleWindowPointerCancel(event) {
  if (activePointerId === null || event.pointerId !== activePointerId) return;
  resetPointerSession();
}

function resetPointerSession() {
  detachWindowPointerListeners();
  activePointerId = null;
  hasMoved = false;
  startedOnValueText = false;
  isDragging.value = false;
  dragValue.value = props.modelValue;
}

onUnmounted(() => {
  detachWindowPointerListeners();
});

// ========== 两侧 - / + 按钮 ==========

function stepBy(delta) {
  if (props.disabled || isEditing.value) return;
  const nextVal = clampValue(props.modelValue + delta, props.allowExceedMax);
  if (nextVal !== props.modelValue) {
    emit('commit', nextVal);
  }
}

// ========== 滑块内数字双击编辑 ==========

function startEditing() {
  if (props.disabled) return;
  isEditing.value = true;
  editText.value = String(props.modelValue);

  nextTick(() => {
    if (inputRef.value) {
      inputRef.value.focus();
      inputRef.value.select();
    }
  });
}

function handleEditInput() {
  // 仅保留非负整数字符
  editText.value = editText.value.replace(/\D/g, '');
}

function commitEdit() {
  if (!isEditing.value) return;
  const parsed = parseInt(editText.value, 10);
  isEditing.value = false;

  if (Number.isNaN(parsed)) {
    return;
  }

  const nextVal = clampValue(parsed, props.allowExceedMax);
  if (nextVal !== props.modelValue) {
    emit('commit', nextVal);
  }
}

function cancelEdit() {
  isEditing.value = false;
}
</script>

<style scoped>
.progress-slider-control {
  flex: 1;
  display: flex;
  align-items: center;
  gap: 10px;
  user-select: none;
}

/* 两侧 - / + 按钮，沿用原编辑模块按钮质感 */
.step-btn {
  width: 36px;
  height: 36px;
  flex-shrink: 0;
  border-radius: 6px;
  border: 1px solid #dcdfe6;
  background-color: #f5f7fa;
  color: #303133;
  font-size: 20px;
  font-weight: bold;
  line-height: 1;
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: center;
  transition: background-color 0.2s, color 0.2s, border-color 0.2s;
}

.step-btn:hover:not(:disabled) {
  background-color: #67c23a;
  border-color: #67c23a;
  color: #ffffff;
}

.step-btn:active:not(:disabled) {
  transform: scale(0.95);
}

.step-btn:disabled {
  opacity: 0.45;
  cursor: not-allowed;
}

/* 中间滑块轨道 */
.slider-track {
  position: relative;
  flex: 1;
  height: 36px;
  border-radius: 8px;
  background-color: rgba(15, 23, 42, 0.72);
  border: 2px solid rgba(255, 255, 255, 0.22);
  overflow: hidden;
  cursor: ew-resize;
  touch-action: none;
  box-shadow: inset 0 2px 6px rgba(0, 0, 0, 0.45);
  transition: border-color 0.2s, box-shadow 0.2s;
}

.slider-track:hover:not(.disabled),
.slider-track.dragging {
  border-color: #67c23a;
  box-shadow: inset 0 2px 6px rgba(0, 0, 0, 0.45), 0 0 8px rgba(103, 194, 58, 0.45);
}

.slider-track.editing {
  cursor: default;
  border-color: #ffd700;
}

.slider-track.disabled {
  cursor: not-allowed;
  opacity: 0.75;
}

/* 进度填充条 */
.slider-fill {
  position: absolute;
  left: 0;
  top: 0;
  bottom: 0;
  background: linear-gradient(90deg, #4caf50 0%, #85ce61 100%);
  pointer-events: none;
  transition: width 0.08s linear;
}

.slider-track.dragging .slider-fill {
  transition: none;
}

/* 拖动边缘指示柄 */
.slider-thumb {
  position: absolute;
  top: 2px;
  bottom: 2px;
  width: 6px;
  transform: translateX(-50%);
  border-radius: 3px;
  background: #ffffff;
  box-shadow: 0 0 6px rgba(0, 0, 0, 0.65);
  pointer-events: none;
}

/* 居中数值展示区 */
.slider-center {
  position: relative;
  z-index: 2;
  width: 100%;
  height: 100%;
  display: flex;
  align-items: center;
  justify-content: center;
}

.slider-value-text {
  padding: 4px 16px;
  border-radius: 6px;
  font-size: 15px;
  font-weight: bold;
  color: #ffffff;
  text-shadow:
    1px 1px 2px rgba(0, 0, 0, 0.9),
    -1px -1px 2px rgba(0, 0, 0, 0.9);
  cursor: text;
  transition: background-color 0.15s;
}

.slider-track:not(.disabled) .slider-value-text:hover {
  background-color: rgba(0, 0, 0, 0.35);
}

.slider-inline-input {
  width: 110px;
  height: 26px;
  padding: 0 8px;
  border-radius: 4px;
  border: 2px solid #ffd700;
  background-color: rgba(0, 0, 0, 0.78);
  color: #ffffff;
  font-size: 15px;
  font-weight: bold;
  text-align: center;
  outline: none;
}
</style>
