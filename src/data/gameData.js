/**
 * 编译期游戏数据统一访问层（Single Source of Truth）
 *
 * 所有物品、怪物、刷怪箱、宠物、成就元数据均由 `vite/gameDataPlugin.js`
 * 在编译期直接从原始导出数据表自动构建为虚拟模块 `virtual:game-data`，
 * 前端组件与 Store 统一通过本模块按 O(1) 索引查询，无需手写或重复导入 JSON。
 */
import {
  items,
  mobs,
  spawnerBlockNames,
  pets,
  achievements,
  achievementMeta,
  gameDataMeta,
} from 'virtual:game-data';

// ==================== 物品数据 ====================
export const ITEMS = Object.freeze(items);
export const ITEMS_BY_NAME = new Map(ITEMS.map((item) => [item.name_en, item]));
export const ITEMS_BY_ID = new Map(ITEMS.map((item) => [item.id, item]));

export function getItemByName(nameEn) {
  if (!nameEn) return null;
  return ITEMS_BY_NAME.get(nameEn) || null;
}

export function getItemById(id) {
  return ITEMS_BY_ID.get(id) || null;
}

// ==================== 怪物与刷怪箱数据 ====================
export const MOBS = Object.freeze(mobs);
export const MOBS_BY_ID = new Map(MOBS.map((mob) => [mob.mob_id, mob]));
export const MOBS_BY_TYPE = new Map(MOBS.map((mob) => [mob.mob_type, mob]));

export function getMobById(mobId) {
  if (mobId === null || mobId === undefined) return null;
  return MOBS_BY_ID.get(mobId) || null;
}

export function getMobByType(mobType) {
  if (!mobType) return null;
  return MOBS_BY_TYPE.get(mobType) || null;
}

export const SPAWNER_BLOCK_NAMES = Object.freeze(spawnerBlockNames);
export const SPAWNER_BLOCK_NAME_SET = new Set(SPAWNER_BLOCK_NAMES);
export const SPAWNER_BLOCKS = Object.freeze(
  SPAWNER_BLOCK_NAMES.map((name) => ITEMS_BY_NAME.get(name)).filter(Boolean)
);

export function isSpawnerItem(nameEn) {
  if (!nameEn) return false;
  return SPAWNER_BLOCK_NAME_SET.has(nameEn);
}

// ==================== 宠物数据 ====================
export const PETS = Object.freeze(pets);
export const PET_NAMES = Object.freeze(PETS.map((pet) => pet.name));
export const PETS_BY_NAME = new Map(PETS.map((pet) => [pet.name, pet]));

export function getPetByName(petName) {
  if (!petName) return null;
  return PETS_BY_NAME.get(petName) || null;
}

export function getPetDisplayName(petName) {
  if (!petName) return '';
  return PETS_BY_NAME.get(petName)?.displayName || petName;
}

// ==================== 成就元数据 ====================
export const ACHIEVEMENTS = Object.freeze(achievements);
export const ACHIEVEMENT_META = Object.freeze(achievementMeta);
// 按英文标题保留全部定义（兼容同名成就如 "Fire Essence" 同时存在击杀与收集两个条目）
export const ACHIEVEMENTS_LIST_BY_TITLE = (() => {
  const grouped = new Map();
  for (const achievement of ACHIEVEMENTS) {
    if (!achievement?.title) continue;
    let bucket = grouped.get(achievement.title);
    if (!bucket) {
      bucket = [];
      grouped.set(achievement.title, bucket);
    }
    bucket.push(achievement);
  }
  return grouped;
})();
// 首条匹配索引（与原 Rust .find() 语义保持一致）
export const ACHIEVEMENTS_BY_TITLE = new Map(
  Array.from(ACHIEVEMENTS_LIST_BY_TITLE.entries()).map(([title, list]) => [title, list[0]])
);

export function getAchievementByTitle(titleEn) {
  if (!titleEn) return null;
  return ACHIEVEMENTS_BY_TITLE.get(titleEn) || null;
}

export function getAchievementsByTitle(titleEn) {
  if (!titleEn) return [];
  return ACHIEVEMENTS_LIST_BY_TITLE.get(titleEn) || [];
}

// ==================== 编译期统计信息 ====================
export const GAME_DATA_META = Object.freeze(gameDataMeta);
