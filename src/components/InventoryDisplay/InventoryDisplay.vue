<template>
  <div class="inventory-display-placeholder">
    <el-empty description="物品栏显示区域">
      <template #description>
        <p>物品栏、装备栏、快捷栏、宠物物品栏</p>
        <p v-if="!store.decryptedData">请先加载存档</p>
        <p v-else>当前难度: {{ difficultyLabel }}</p>
      </template>
    </el-empty>
  </div>
</template>

<script setup>
import { computed } from 'vue';
import { useSaveEditorStore } from '../../stores/saveEditor';

const store = useSaveEditorStore();

const difficultyLabel = computed(() => {
  const map = {
    creative: '创造',
    hardcore: '硬核',
    survival: '生存',
    story: '故事'
  };
  return map[store.activeMode] || '未知';
});
</script>

<style scoped>
.inventory-display-placeholder {
  display: flex;
  align-items: center;
  justify-content: center;
  height: 100%;
  padding: 40px;
}
</style>
