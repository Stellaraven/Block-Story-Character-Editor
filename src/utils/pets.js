// 全量宠物列表与解锁检测工具（对应游戏内 PetNames.Type 全部 19 种宠物）

export const PET_NAMES = [
  'Drako',
  'Arachy',
  'Gontar',
  'Slinki',
  'Perseus',
  'Mech',
  'Snowman',
  'BabyAshkore',
  'RainbowBasilisk',
  'Mati',
  'Onyx',
  'Daithir',
  'Vairmut',
  'Xordaraxus',
  'Eldriar',
  'Pegasus',
  'Manticore',
  'Elongata',
  'UndeadDragon'
];

export const PET_DISPLAY_NAMES = {
  Drako: '小黑龙',
  Arachy: '蜘蛛',
  Gontar: '外星狗',
  Slinki: '狗',
  Perseus: '猫',
  Mech: '机甲',
  Snowman: '雪人',
  BabyAshkore: '电龙',
  RainbowBasilisk: '彩虹蛇怪',
  Mati: '马蒂',
  Onyx: '不死鸟',
  Daithir: '冰龙',
  Vairmut: '火龙',
  Xordaraxus: '龙主的座龙',
  Eldriar: '陨石龙',
  Pegasus: '太阳飞马',
  Manticore: '狮蝎',
  Elongata: '长颈龙',
  UndeadDragon: '亡灵龙'
};

/**
 * 获取宠物中文显示名
 */
export function getPetDisplayName(petName) {
  return PET_DISPLAY_NAMES[petName] || petName;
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
