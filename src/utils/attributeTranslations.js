import { t } from '../i18n';

// 玩家属性定义
export const PLAYER_ATTRIBUTES = [
  { key: 'Skill Points', label: '技能点', type: 'integer' },
  { key: 'Current Experience', label: '当前经验值', type: 'integer' },
  { key: 'Max Health', label: '最大生命值', type: 'float' },
  { key: 'Max Mana', label: '最大魔法值', type: 'float' },
  { key: 'Max Breath', label: '最大呼吸值', type: 'float' },
  { key: 'Max Hunger', label: '最大饥饿值', type: 'float' },
  { key: 'Max Health Regen', label: '生命恢复速度', type: 'float' },
  { key: 'Max Mana Regen', label: '魔法恢复速度', type: 'float' },
  { key: 'Max Hunger Regen', label: '饥饿值恢复速度', type: 'float' },
  { key: 'Max Walk Speed', label: '最大行走速度', type: 'float' },
  { key: 'Max Dig Speed', label: '最大挖掘速度', type: 'float' },
  { key: 'Max Loot Distance', label: '最大拾取距离', type: 'float' },
  { key: 'Max Fly Speed', label: '最大飞行速度', type: 'float' },
  { key: 'Max Bow Damage', label: '最大弓箭伤害', type: 'float' },
  { key: 'Max Sword Damage', label: '最大剑伤害', type: 'float' },
  { key: 'Max Gun Damage', label: '最大枪伤害', type: 'float' },
  { key: 'Max Magic Damage', label: '最大魔法伤害', type: 'float' }
];

// 宠物属性定义
export const PET_ATTRIBUTES = [
  { key: 'Current Experience', label: '当前经验值', type: 'integer' },
  { key: 'Attack', label: '攻击力', type: 'float' },
  { key: 'Fireball', label: '火球伤害', type: 'float' },
  { key: 'MaxHealth', label: '最大生命值', type: 'float' }
];

/**
 * 获取当前界面语言下的玩家属性显示名
 */
export function getPlayerAttributeLabel(key, fallback = '') {
  const translated = t(`attributes.player.${key}`);
  return translated === `attributes.player.${key}` ? (fallback || key) : translated;
}

/**
 * 获取当前界面语言下的宠物属性显示名
 */
export function getPetAttributeLabel(key, fallback = '') {
  const translated = t(`attributes.pet.${key}`);
  return translated === `attributes.pet.${key}` ? (fallback || key) : translated;
}

/**
 * 获取玩家属性的完整键名
 * @param {string} baseKey - 基础键名（如 "Max Health"）
 * @param {string} suffix - 难度后缀（如 "_survival"）
 * @returns {string} 完整键名
 */
export function getPlayerAttributeKey(baseKey, suffix) {
  return `${baseKey}${suffix}`;
}

/**
 * 获取宠物属性的完整键名
 * @param {string} petName - 宠物名称（如 "Drako"）
 * @param {string} baseKey - 基础键名（如 "Attack"）
 * @param {string} suffix - 难度后缀（如 "_survival"）
 * @returns {string} 完整键名
 */
export function getPetAttributeKey(petName, baseKey, suffix) {
  return `${petName}(Clone) ${baseKey}${suffix}`;
}

/**
 * 检测属性类型（integer 或 float）
 * @param {*} value - 属性值
 * @returns {'integer'|'float'}
 */
export function detectAttributeType(value) {
  if (typeof value === 'number') {
    return Number.isInteger(value) ? 'integer' : 'float';
  }
  return 'float'; // 默认浮点数
}

/**
 * 将字符串转换为对应的数值类型
 * @param {string} strValue - 字符串值
 * @param {'integer'|'float'} type - 目标类型
 * @returns {number}
 */
export function convertToType(strValue, type) {
  const num = parseFloat(strValue);
  if (isNaN(num)) return 0;

  if (type === 'integer') {
    return Math.floor(num); // 整数向下取整
  }
  return num; // 浮点数保持原样
}

/**
 * 验证输入值是否为合法数字
 * @param {string} value - 输入值
 * @returns {boolean}
 */
export function isValidNumber(value) {
  // 允许数字、小数点、负号
  return /^-?\d*\.?\d*$/.test(value);
}
