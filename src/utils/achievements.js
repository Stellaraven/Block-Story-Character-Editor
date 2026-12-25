/**
 * 成就数据解析工具
 *
 * 成就元数据由编译期插件 `vite/gameDataPlugin.js` 直接内联到程序本体的
 * `virtual:game-data` 模块（经由 `src/data/gameData.js` 暴露），
 * 与物品、怪物、刷怪箱、宠物模块保持一致，无需依赖外部资源文件或 Rust IPC。
 */
import { ACHIEVEMENTS, ACHIEVEMENTS_LIST_BY_TITLE } from '../data/gameData';

const ACHIEVE_PREFIX = 'Achieve: ';

// 成就数据库中的 travel 子类型 -> 存档内距离统计键前缀
const TRAVEL_TYPE_TO_KEY_BASE = Object.freeze({
  Vehicle: 'Distance Travelled In Vehicle',
  Mount: 'Distance Travelled Mounted',
  Walk: 'Distance Travelled',
});

// 存档成就键中的动作标记 -> 对应的数据库 requirement.type 集合（用于消解同名成就歧义）
const ACTION_HINT_TO_REQ_TYPES = Object.freeze({
  kill: new Set(['kill']),
  break: new Set(['breakblock', 'break']),
  collector: new Set(['collect', 'collector']),
  daily: new Set(['dailygift', 'daily']),
});

/**
 * 判断成就键是否应禁用读取（如每日礼物的 `daily caught up` 标记项，修改无实际效果）
 */
export function isIgnoredAchievementKey(key) {
  return (
    key.startsWith('Achieve: Grand Giveaway daily caught up') ||
    key.startsWith('Achieve: Loyal Breaker daily caught up')
  );
}

/**
 * 严格解析整数（仅接受整数值或纯十进制整数字符串，兼容数据库字符串形式参数）
 */
function parseStrictInt(raw, fallback = 1) {
  if (typeof raw === 'number' && Number.isInteger(raw)) {
    return raw;
  }
  if (typeof raw === 'string') {
    const trimmed = raw.trim();
    if (/^-?\d+$/.test(trimmed)) {
      const parsed = Number.parseInt(trimmed, 10);
      if (Number.isSafeInteger(parsed)) {
        return parsed;
      }
    }
  }
  return fallback;
}

/**
 * 从去掉 "Achieve: " 前缀后的键名中提取英文标题及动作类型提示
 */
function extractTitleAndHint(withoutPrefix, suffix) {
  const markers = [
    [' daily', 'daily'],
    [' break ', 'break'],
    [' kill ', 'kill'],
    [' collector', 'collector'],
  ];

  for (const [marker, hint] of markers) {
    const pos = withoutPrefix.indexOf(marker);
    if (pos !== -1) {
      return {
        titleEn: withoutPrefix.slice(0, pos),
        actionHint: hint,
      };
    }
  }

  if (suffix) {
    const pos = withoutPrefix.lastIndexOf(suffix);
    if (pos !== -1) {
      return {
        titleEn: withoutPrefix.slice(0, pos),
        actionHint: '',
      };
    }
  }

  return {
    titleEn: withoutPrefix,
    actionHint: '',
  };
}

/**
 * 在同英文标题的成就定义列表中匹配最合适的一条（默认回退首条，兼容原 .find() 行为）
 */
function pickAchievementDefinition(candidates, actionHint) {
  if (!candidates || candidates.length === 0) return null;
  if (candidates.length === 1) return candidates[0];

  const preferredTypes = ACTION_HINT_TO_REQ_TYPES[actionHint];
  if (preferredTypes) {
    const exact = candidates.find((def) => preferredTypes.has(def?.requirement?.type));
    if (exact) return exact;
  }

  return candidates[0];
}

/**
 * 构建标题 -> 定义列表索引（默认直接复用编译期预构建索引）
 */
function getTitleLookupMap(achievementsDb) {
  if (achievementsDb === ACHIEVEMENTS) {
    return ACHIEVEMENTS_LIST_BY_TITLE;
  }

  const grouped = new Map();
  for (const def of achievementsDb || []) {
    if (!def?.title) continue;
    let bucket = grouped.get(def.title);
    if (!bucket) {
      bucket = [];
      grouped.set(def.title, bucket);
    }
    bucket.push(def);
  }
  return grouped;
}

/**
 * 根据成就数据库动态识别距离类成就（不硬编码 Player_006/007/008 等顺序编号，自动兼容游戏更新新增或重排成就）
 */
export function collectTravelAchievements(data, suffix, achievementsDb = ACHIEVEMENTS) {
  if (!data || !Array.isArray(achievementsDb)) return [];

  const result = [];

  for (const def of achievementsDb) {
    if (def?.requirement?.type !== 'travel') continue;

    const travelType = def.requirement?.parameters?.type;
    const distanceKeyBase = TRAVEL_TYPE_TO_KEY_BASE[travelType];
    if (!distanceKeyBase) continue;

    const distanceKey = suffix ? `${distanceKeyBase}${suffix}` : distanceKeyBase;
    const currentDistance = data[distanceKey];
    if (typeof currentDistance !== 'number' || !Number.isInteger(currentDistance)) {
      continue;
    }

    const titleCn = def.title_cn || def.title || '';
    const titleEn = def.title || '';
    const description =
      def.requirement?.description || def.requirement?.description_en || '';
    const descriptionEn = def.requirement?.description_en || '';
    const maxDistance = parseStrictInt(def.requirement?.parameters?.distance, 1);

    result.push({
      key: distanceKey,
      title: titleCn,
      title_en: titleEn,
      titles: def.titles || null,
      description,
      description_en: descriptionEn,
      descriptions: def.requirement?.descriptions || null,
      type_name: 'travel',
      current_value: currentDistance,
      max_value: maxDistance,
      is_completed: currentDistance >= maxDistance,
    });
  }

  return result;
}

/**
 * 从当前存档数据中加载指定难度下可编辑的成就列表
 *
 * @param {Record<string, unknown> | null} data 解密/解析后的完整存档对象
 * @param {string} suffix 难度后缀（如 "_survival"、"_hardcore"、"_creative" 或 ""）
 * @param {readonly object[]} [achievementsDb] 成就元数据列表，默认使用编译期内联的 ACHIEVEMENTS
 */
export function loadEditableAchievements(data, suffix, achievementsDb = ACHIEVEMENTS) {
  // 创造模式游戏内无成就系统，直接返回空列表
  if (!data || suffix === '_creative') {
    return [];
  }

  const titleMap = getTitleLookupMap(achievementsDb);
  const achievements = [];

  for (const [key, value] of Object.entries(data)) {
    // 禁用读取无实际效果的每日礼物 caught up 标记条目
    if (isIgnoredAchievementKey(key)) {
      continue;
    }

    if (!key.startsWith(ACHIEVE_PREFIX)) {
      continue;
    }

    const withoutPrefix = key.slice(ACHIEVE_PREFIX.length);

    // 匹配当前难度的成就
    const isMatch =
      suffix === ''
        ? !key.includes('_survival') &&
          !key.includes('_hardcore') &&
          !key.includes('_creative') &&
          (key.includes(' daily') ||
            key.includes(' break ') ||
            key.includes(' kill ') ||
            key.includes(' collector') ||
            key.includes(' breakblock') ||
            key.includes(' craft') ||
            key.includes(' collect') ||
            (Number.isInteger(value) && value === 1 && !withoutPrefix.includes(' ')))
        : key.includes(suffix);

    if (!isMatch) {
      continue;
    }

    // 检测是否为"完成标记"条目（格式: Achieve: {title}{suffix}，且值为 1），跳过以免与进度条目重复
    const isCompletionMarker =
      suffix === ''
        ? !withoutPrefix.includes(' ') && Number.isInteger(value) && value === 1
        : withoutPrefix.endsWith(suffix) &&
          !withoutPrefix.includes(' daily') &&
          !withoutPrefix.includes(' break ') &&
          !withoutPrefix.includes(' kill ') &&
          !withoutPrefix.includes(' collector') &&
          Number.isInteger(value) &&
          value === 1;

    if (isCompletionMarker) {
      continue;
    }

    const { titleEn, actionHint } = extractTitleAndHint(withoutPrefix, suffix);
    const def = pickAchievementDefinition(titleMap.get(titleEn), actionHint);
    if (!def) {
      continue;
    }

    if (typeof value !== 'number' || !Number.isInteger(value)) {
      continue;
    }

    const titleCn = def.title_cn || def.title || '';
    const defTitleEn = def.title || titleEn;
    const description =
      def.requirement?.description || def.requirement?.description_en || '';
    const descriptionEn = def.requirement?.description_en || '';
    const typeName = def.requirement?.type || 'unknown';
    const maxValue = parseStrictInt(def.requirement?.parameters?.count, 1);

    achievements.push({
      key,
      title: titleCn,
      title_en: defTitleEn,
      titles: def.titles || null,
      description,
      description_en: descriptionEn,
      descriptions: def.requirement?.descriptions || null,
      type_name: typeName,
      current_value: value,
      max_value: maxValue,
      is_completed: value >= maxValue,
    });
  }

  // 根据成就数据库动态检测距离类成就
  achievements.push(...collectTravelAchievements(data, suffix, achievementsDb));

  return achievements;
}
