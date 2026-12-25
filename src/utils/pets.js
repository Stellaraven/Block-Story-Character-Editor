/**
 * 宠物数据与解锁检测工具
 *
 * 宠物列表由编译期插件 `vite/gameDataPlugin.js` 根据原始数据表
 * （pets_database.json + items_database.json）自动生成；
 * 同时支持在运行时兼容发现存档中尚未同步进数据表的新增宠物。
 */
import {
  PETS,
  PET_NAMES,
  PETS_BY_NAME,
  getPetByName,
} from '../data/gameData';
import { pickFromLocaleMap } from '../i18n';
import { resolvePetIconPath } from './assetPath';

export { PETS, PET_NAMES, getPetByName };

/**
 * 获取当前界面语言下的宠物显示名称（优先使用游戏导出的多语言 names 字典）
 */
export function getPetDisplayName(petName) {
  if (!petName) return '';
  const pet = PETS_BY_NAME.get(petName);
  if (!pet) return petName;
  return pickFromLocaleMap(pet.names, pet.displayName, pet.nameEn || pet.name) || petName;
}

// 宠物属性键后缀，用于从存档自动兜底识别未知新宠物
const PET_RUNTIME_ATTR_SUFFIXES = [
  '(Clone) Current Level',
  '(Clone) Attack',
  '(Clone) MaxHealth',
];

/**
 * 获取宠物图标 URL（优先 ui/{petName}.png，自动回退 split_icons 导出图标）
 */
export function getPetIconPath(petName) {
  const pet = getPetByName(petName);
  return resolvePetIconPath(petName, pet?.iconPath || '', pet?.iconSprite || '');
}

/**
 * 检测宠物在指定难度下是否已解锁：
 * - 兼容已开启过宠物背包（存在 `{petName}_name_0{suffix}`）
 * - 兼容已召唤但尚未打开背包的新/旧宠物（存在 `{petName}(Clone) Current Level{suffix}` 或属性键）
 */
export function isPetUnlocked(decryptedData, petName, suffix) {
  if (!decryptedData || !petName) return false;

  const hasOwn = (key) => Object.prototype.hasOwnProperty.call(decryptedData, key);

  return (
    hasOwn(`${petName}_name_0${suffix}`) ||
    hasOwn(`${petName}(Clone) Current Level${suffix}`) ||
    hasOwn(`${petName}(Clone) Attack${suffix}`) ||
    hasOwn(`${petName}(Clone) MaxHealth${suffix}`)
  );
}

/**
 * 从当前存档中兜底发现尚未写入原始数据表的新增宠物键名（仅识别指定难度下已解锁的未知宠物）
 */
export function discoverUnknownPetsInSave(decryptedData, suffix) {
  if (!decryptedData) return [];

  const discovered = new Set();
  const knownLower = new Set(PET_NAMES.map((name) => name.toLowerCase()));

  for (const key of Object.keys(decryptedData)) {
    // 按当前难度后缀过滤
    if (suffix) {
      if (!key.endsWith(suffix)) continue;
    } else if (
      key.endsWith('_survival') ||
      key.endsWith('_hardcore') ||
      key.endsWith('_creative')
    ) {
      continue;
    }

    const baseKey = suffix ? key.slice(0, -suffix.length) : key;
    for (const attrMarker of PET_RUNTIME_ATTR_SUFFIXES) {
      if (!baseKey.endsWith(attrMarker)) continue;
      const candidate = baseKey.slice(0, -attrMarker.length).trim();
      if (!candidate || candidate.includes(' ')) continue;
      if (!knownLower.has(candidate.toLowerCase())) {
        discovered.add(candidate);
      }
      break;
    }
  }

  return Array.from(discovered);
}

/**
 * 构建当前难度下的完整宠物列表（编译期数据表宠物 + 存档运行时兜底发现的新宠物）
 */
export function buildPetList(decryptedData, suffix) {
  const list = PETS.map((pet) => ({
    name: pet.name,
    displayName: pickFromLocaleMap(pet.names, pet.displayName, pet.nameEn || pet.name) || pet.name,
    iconUrl: resolvePetIconPath(pet.name, pet.iconPath, pet.iconSprite),
    unlocked: isPetUnlocked(decryptedData, pet.name, suffix),
  }));

  for (const extraName of discoverUnknownPetsInSave(decryptedData, suffix)) {
    if (PETS_BY_NAME.has(extraName)) continue;
    list.push({
      name: extraName,
      displayName: extraName,
      iconUrl: resolvePetIconPath(extraName),
      unlocked: true,
    });
  }

  return list;
}
