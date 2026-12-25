import fs from 'node:fs';
import path from 'node:path';

export const VIRTUAL_MODULE_ID = 'virtual:game-data';
const RESOLVED_VIRTUAL_MODULE_ID = `\0${VIRTUAL_MODULE_ID}`;

// 经典可编辑 data 字段（怪物 ID）的刷怪箱方块名称列表（优先排在顶部 2 行，兼容非 Spawner/Nest 命名的传统刷怪箱）
const BASE_EDITABLE_SPAWNER_NAMES = [
  'Yellow Flower',
  'Spider Web',
  'Duck Spawner',
  'Nest',
  'Antique Spawner',
  'Desert Bird Spawner',
];

// 方块类数据库 ID（0=普通方块，4=透明方块）
const BLOCK_DATABASE_IDS = new Set([0, 4]);

/**
 * 判断原始物品表中的条目是否为可配置怪物 ID 的刷怪箱方块：
 * 1. 显式携带导出插件的 `is_spawner: true` 标记
 * 2. 位于经典刷怪箱白名单（如 Yellow Flower / Spider Web）
 * 3. 属于方块数据库（databaseID 为 0 或 4），且英文名含 Spawner/Nest 或中文名含 刷怪箱/{0}
 */
function isAutoDiscoveredSpawnerBlock(item) {
  if (!item || !item.name_en) return false;
  if (item.is_spawner === true) return true;
  if (!BLOCK_DATABASE_IDS.has(item.databaseID)) return false;

  const nameEn = String(item.name_en);
  const nameZh = String(item.name_zh || '');
  return (
    /\b(Spawner|Nest)\b/i.test(nameEn) ||
    nameZh.includes('刷怪箱') ||
    nameZh.includes('{0}')
  );
}

/**
 * 去除字符串中的空格与下划线并转小写，用于宠物键名与精灵名匹配
 */
function normalizeCompactKey(value) {
  return String(value || '').replace(/[\s_]+/g, '').trim();
}

/**
 * 去掉英文宠物召唤物后缀（如 "Narwhal Soul" -> "Narwhal"）
 */
function stripEnglishSoulSuffix(name) {
  const raw = String(name || '').trim();
  if (/\s+Soul$/i.test(raw)) {
    return raw.replace(/\s+Soul$/i, '').trim();
  }
  if (/\s+Pet$/i.test(raw)) {
    return raw.replace(/\s+Pet$/i, '').trim();
  }
  return raw;
}

/**
 * 去掉中文宠物召唤物后缀（如 "亡灵龙之魂" -> "亡灵龙"）
 */
function stripChineseSoulSuffix(name) {
  const raw = String(name || '').trim();
  if (raw.endsWith('之魂')) {
    return raw.slice(0, -2).trim();
  }
  return raw;
}

/**
 * 规范化多语言译名字典（保留游戏导出的全部语言键值，并保证 zh-CN / en-US 基础回退完整）
 */
function normalizeLocaleMap(rawMap, fallbackZh, fallbackEn) {
  const result = {};
  if (rawMap && typeof rawMap === 'object') {
    for (const [lang, value] of Object.entries(rawMap)) {
      if (typeof value === 'string' && value.trim()) {
        result[lang] = value.trim();
      }
    }
  }
  const en = String(fallbackEn || '').trim();
  const zh = String(fallbackZh || '').trim();
  if (!result['en-US'] && en) {
    result['en-US'] = en;
  }
  if (!result['zh-CN'] && (zh || en)) {
    result['zh-CN'] = zh || en;
  }
  return result;
}

/**
 * 去掉多语言宠物召唤物“之魂/Soul”词缀
 */
function stripLocalizedSoulAffix(name, localeCode) {
  const raw = String(name || '').trim();
  if (!raw) return '';
  if (localeCode === 'zh-CN' || localeCode === 'zh-TW') {
    return stripChineseSoulSuffix(raw);
  }
  if (localeCode === 'ja-JP') {
    for (const suffix of ['の魂', 'ソウル']) {
      if (raw.endsWith(suffix)) return raw.slice(0, -suffix.length).trim();
    }
    return raw;
  }
  if (localeCode === 'ru-RU') {
    if (/^Душа\s+/i.test(raw)) return raw.replace(/^Душа\s+/i, '').trim();
    return raw;
  }
  return stripEnglishSoulSuffix(raw);
}

/**
 * 安全读取 JSON 文件（文件不存在时返回 null）
 */
function readJsonIfExists(filePath) {
  if (!fs.existsSync(filePath)) {
    return null;
  }
  const content = fs.readFileSync(filePath, 'utf-8').replace(/^\uFEFF/, '');
  return JSON.parse(content);
}

/**
 * 规范化图标相对路径，并检查文件是否存在于 src/assets/Items/ 下
 */
function normalizeAndVerifyIconPath(iconPath, itemsDir) {
  if (!iconPath) {
    return { normalizedPath: '', exists: false };
  }

  const rel = iconPath.replace(/^\.\.\//, '');
  if (fs.existsSync(path.join(itemsDir, rel))) {
    return { normalizedPath: iconPath, exists: true };
  }

  // 兼容 Windows 裁剪文件名首尾空格（如 "../split_icons/ Fence.png" -> "../split_icons/Fence.png"）
  const parts = iconPath.split('/');
  const trimmedFilename = parts[parts.length - 1].trim();
  if (trimmedFilename !== parts[parts.length - 1]) {
    const candidateRel = [...parts.slice(1, -1), trimmedFilename].join('/');
    if (fs.existsSync(path.join(itemsDir, candidateRel))) {
      return { normalizedPath: `../${candidateRel}`, exists: true };
    }
  }

  return { normalizedPath: iconPath, exists: false };
}

/**
 * 根据原始数据表在编译期生成规范化的游戏数据（物品、怪物、刷怪箱、宠物、成就）
 *
 * @param {string} projectRoot 项目根目录
 */
export function compileGameData(projectRoot) {
  const itemsDir = path.join(projectRoot, 'src', 'assets', 'Items');
  const uiDir = path.join(projectRoot, 'src', 'assets', 'ui');

  const itemsJsonPath = path.join(itemsDir, 'items_database.json');
  const mobsJsonPath = path.join(itemsDir, 'antique_spawner_mob_mapping.json');
  const petsJsonPath = path.join(itemsDir, 'pets_database.json');
  const rawAchievementsPath = path.join(itemsDir, 'achievements_database.json');
  // 兼容旧路径（若尚未迁移到 src/assets/Items/）
  const legacyAchievementsPath = path.join(
    projectRoot,
    'src-tauri',
    'database',
    'achievements_database.json'
  );

  const warnings = [];

  // ==================== 1. 编译物品表 ====================
  const rawItemsDb = readJsonIfExists(itemsJsonPath);
  if (!rawItemsDb || !Array.isArray(rawItemsDb.items)) {
    throw new Error(`[game-data] 缺少有效的原始物品表: ${itemsJsonPath}`);
  }

  const itemsById = new Map();
  let missingIconCount = 0;

  for (const raw of rawItemsDb.items) {
    if (!raw || !raw.name_en) continue;

    const id = Number(raw.id);
    if (!Number.isFinite(id)) continue;

    const { normalizedPath, exists } = normalizeAndVerifyIconPath(raw.icon_path || '', itemsDir);
    if (normalizedPath && !exists) {
      missingIconCount++;
    }

    const nameEn = String(raw.name_en);
    const nameZh = String(raw.name_zh || raw.names?.['zh-CN'] || nameEn);
    const names = normalizeLocaleMap(raw.names, nameZh, nameEn);

    const item = {
      id,
      id16: Number.isFinite(Number(raw.id16)) ? Number(raw.id16) : id & 0xffff,
      databaseID: Number.isFinite(Number(raw.databaseID)) ? Number(raw.databaseID) : (id >> 16) & 0xffff,
      name_en: nameEn,
      name_zh: nameZh,
      names,
      icon_sprite: String(raw.icon_sprite || ''),
      icon_path: normalizedPath,
    };

    if (typeof raw.category === 'number') {
      item.category = raw.category;
    }
    if (typeof raw.is_spawner === 'boolean') {
      item.is_spawner = raw.is_spawner;
    }
    if (typeof raw.is_pet === 'boolean') {
      item.is_pet = raw.is_pet;
    }

    if (itemsById.has(id)) {
      warnings.push(`重复物品 ID=${id} (${item.name_en})，已自动去重`);
      continue;
    }
    itemsById.set(id, item);
  }

  const items = Array.from(itemsById.values()).sort((a, b) => a.id - b.id);
  const itemsByNameEn = new Map(items.map((item) => [item.name_en, item]));

  if (missingIconCount > 0) {
    warnings.push(`检测到 ${missingIconCount} 个物品缺少对应 PNG 图标文件`);
  }

  // ==================== 2. 编译怪物表与刷怪箱列表 ====================
  const rawMobsDb = readJsonIfExists(mobsJsonPath) || { mappings: [] };
  const mobsById = new Map();
  const mobsByCompactType = new Map();

  for (const raw of rawMobsDb.mappings || []) {
    if (!raw) continue;
    const mobId = Number(raw.mob_id ?? raw.data);
    if (!Number.isFinite(mobId)) continue;

    const mobType = String(raw.mob_type || `Mob_${mobId}`);
    const displayEn = String(raw.display_name_en || raw.display_names?.['en-US'] || mobType);
    const displayZh = String(raw.display_name_zh || raw.display_names?.['zh-CN'] || displayEn);
    const displayNames = normalizeLocaleMap(raw.display_names, displayZh, displayEn);

    const entry = {
      data: Number.isFinite(Number(raw.data)) ? Number(raw.data) : mobId,
      mob_id: mobId,
      mob_type: mobType,
      display_name_en: displayEn,
      display_name_zh: displayZh,
      display_names: displayNames,
    };

    if (!mobsById.has(mobId)) {
      mobsById.set(mobId, entry);
      mobsByCompactType.set(normalizeCompactKey(mobType).toLowerCase(), entry);
    }
  }

  const mobs = Array.from(mobsById.values()).sort((a, b) => a.mob_id - b.mob_id);

  // 自动收集可编辑刷怪箱方块：经典 6 种优先保持在前两行，随后按物品 ID 顺序自动追加原始数据表中的所有新增刷怪箱方块
  const spawnerCandidateSet = new Set(BASE_EDITABLE_SPAWNER_NAMES);
  if (rawMobsDb.block_info?.block_name) {
    spawnerCandidateSet.add(String(rawMobsDb.block_info.block_name));
  }
  for (const item of items) {
    if (isAutoDiscoveredSpawnerBlock(item)) {
      spawnerCandidateSet.add(item.name_en);
    }
  }
  const spawnerBlockNames = Array.from(spawnerCandidateSet).filter((name) => itemsByNameEn.has(name));

  // ==================== 3. 编译宠物表（支持 pets_database.json + 物品表自动发现） ====================
  const rawPetsDb = readJsonIfExists(petsJsonPath);
  const pets = [];
  const seenPetCompactNames = new Set();
  const seenSoulItemNames = new Set();

  const findMatchingSoulItem = (petName, enumName, soulItemName) => {
    if (soulItemName && itemsByNameEn.has(soulItemName)) {
      return itemsByNameEn.get(soulItemName);
    }
    const targetA = normalizeCompactKey(petName).toLowerCase();
    const targetB = normalizeCompactKey(enumName).toLowerCase();
    return (
      items.find(
        (item) =>
          (item.is_pet || item.databaseID === 1) &&
          (normalizeCompactKey(item.icon_sprite).toLowerCase() === targetA ||
            normalizeCompactKey(item.icon_sprite).toLowerCase() === targetB ||
            normalizeCompactKey(stripEnglishSoulSuffix(item.name_en)).toLowerCase() === targetA ||
            normalizeCompactKey(stripEnglishSoulSuffix(item.name_en)).toLowerCase() === targetB)
      ) || null
    );
  };

  const resolvePetDisplayName = ({ name, nameEn, nameZh, soulItem }) => {
    const cleanZh = String(nameZh || '').trim();
    if (cleanZh && cleanZh !== name && cleanZh !== nameEn) {
      return cleanZh;
    }

    if (soulItem && soulItem.name_zh && soulItem.name_zh !== soulItem.name_en) {
      const stripped = stripChineseSoulSuffix(soulItem.name_zh);
      if (stripped) return stripped;
    }

    const matchedMob = mobsByCompactType.get(normalizeCompactKey(name).toLowerCase());
    if (matchedMob && matchedMob.display_name_zh && matchedMob.display_name_zh !== matchedMob.display_name_en) {
      return matchedMob.display_name_zh;
    }

    return cleanZh || nameEn || name;
  };

  const registerPet = (entry, autoDiscovered = false) => {
    const name = String(entry.name || '').trim();
    if (!name) return;

    const compactKey = normalizeCompactKey(name).toLowerCase();
    if (seenPetCompactNames.has(compactKey)) return;

    const soulItem = findMatchingSoulItem(name, entry.enum_name, entry.soul_item_name);
    const nameEn = String(entry.name_en || stripEnglishSoulSuffix(soulItem?.name_en) || name);
    const displayName = resolvePetDisplayName({
      name,
      nameEn,
      nameZh: entry.name_zh,
      soulItem,
    });

    const rawIconPath = entry.icon_path || soulItem?.icon_path || '';
    const { normalizedPath: iconPath } = normalizeAndVerifyIconPath(rawIconPath, itemsDir);
    const hasUiIcon = fs.existsSync(path.join(uiDir, `${name}.png`));

    const matchedMob = mobsByCompactType.get(normalizeCompactKey(name).toLowerCase());
    const mergedPetNames = normalizeLocaleMap(entry.names, displayName, nameEn);
    // 补充从怪物表或召唤物多语言名称中推导的译名（确保新增/旧版宠物在所有语言下都能正常显示）
    if (matchedMob?.display_names) {
      for (const [lang, val] of Object.entries(matchedMob.display_names)) {
        if (!mergedPetNames[lang] && val) {
          mergedPetNames[lang] = val;
        }
      }
    }
    if (soulItem?.names) {
      for (const [lang, val] of Object.entries(soulItem.names)) {
        if (!mergedPetNames[lang] && val) {
          const stripped = stripLocalizedSoulAffix(val, lang);
          if (stripped) mergedPetNames[lang] = stripped;
        }
      }
    }
    mergedPetNames['zh-CN'] = displayName;
    mergedPetNames['en-US'] = nameEn;

    const petRecord = {
      typeId: Number.isFinite(Number(entry.type_id)) ? Number(entry.type_id) : pets.length,
      enumName: String(entry.enum_name || name),
      name,
      nameEn,
      displayName,
      names: mergedPetNames,
      soulItemName: String(entry.soul_item_name || soulItem?.name_en || ''),
      iconSprite: String(entry.icon_sprite || soulItem?.icon_sprite || name),
      iconPath,
      hasUiIcon,
      autoDiscovered,
    };

    pets.push(petRecord);
    seenPetCompactNames.add(compactKey);
    if (petRecord.enumName) {
      seenPetCompactNames.add(normalizeCompactKey(petRecord.enumName).toLowerCase());
    }
    if (petRecord.soulItemName) {
      seenSoulItemNames.add(petRecord.soulItemName.toLowerCase());
    }
  };

  // 3a. 先载入 pets_database.json（保持游戏内 PetNames.Type 顺序与人工润色中文名）
  if (rawPetsDb && Array.isArray(rawPetsDb.pets)) {
    const sortedRawPets = [...rawPetsDb.pets].sort(
      (a, b) => Number(a.type_id ?? 0) - Number(b.type_id ?? 0)
    );
    for (const rawPet of sortedRawPets) {
      registerPet(rawPet, false);
    }
  }

  // 3b. 自动从 items_database.json 发现新增宠物（即使尚未重新导出 pets_database.json，只要新宠物有 Soul 召唤物或 is_pet 标记就会自动加入）
  let autoDiscoveredPetCount = 0;
  for (const item of items) {
    const looksLikePetSoul =
      item.is_pet === true ||
      (item.databaseID === 1 && /\s+Soul$/i.test(item.name_en));

    if (!looksLikePetSoul) continue;
    if (seenSoulItemNames.has(item.name_en.toLowerCase())) continue;

    const inferredName = normalizeCompactKey(
      item.icon_sprite || stripEnglishSoulSuffix(item.name_en)
    );
    if (!inferredName) continue;
    if (seenPetCompactNames.has(inferredName.toLowerCase())) continue;

    registerPet(
      {
        type_id: pets.length,
        enum_name: inferredName,
        name: inferredName,
        name_en: stripEnglishSoulSuffix(item.name_en),
        name_zh:
          item.name_zh && item.name_zh !== item.name_en
            ? stripChineseSoulSuffix(item.name_zh)
            : '',
        soul_item_name: item.name_en,
        icon_sprite: item.icon_sprite,
        icon_path: item.icon_path,
      },
      true
    );
    autoDiscoveredPetCount++;
  }

  // ==================== 4. 编译成就表（与其他数据表一致，编译期直接内联进程序本体） ====================
  const achievementsSourcePath = fs.existsSync(rawAchievementsPath)
    ? rawAchievementsPath
    : legacyAchievementsPath;

  const rawAchievementsDb = readJsonIfExists(achievementsSourcePath);
  if (!rawAchievementsDb || !Array.isArray(rawAchievementsDb.achievements)) {
    throw new Error(`[game-data] 缺少有效的成就数据表: ${rawAchievementsPath}`);
  }
  const achievements = rawAchievementsDb.achievements;
  const achievementMeta = rawAchievementsDb.meta || {
    total_count: achievements.length,
    categories: {},
    hidden_count: 0,
    quest_locked_count: 0,
  };

  return {
    items,
    mobs,
    spawnerBlockNames,
    pets,
    achievements,
    achievementMeta,
    meta: {
      itemCount: items.length,
      mobCount: mobs.length,
      spawnerBlockCount: spawnerBlockNames.length,
      petCount: pets.length,
      autoDiscoveredPetCount,
      achievementCount: achievements.length,
      missingIconCount,
      warnings,
    },
    watchFiles: [
      itemsJsonPath,
      mobsJsonPath,
      petsJsonPath,
      rawAchievementsPath,
    ],
  };
}

/**
 * Vite 编译期插件：自动读取原始导出数据表并生成虚拟模块 `virtual:game-data`
 */
export function gameDataPlugin() {
  let projectRoot = process.cwd();
  let viteLogger = null;
  let cachedPayload = null;

  const rebuild = () => {
    cachedPayload = compileGameData(projectRoot);
    const { meta } = cachedPayload;
    const summary = `[game-data] 已编译原始数据表: 物品 ${meta.itemCount} | 怪物 ${meta.mobCount} | 刷怪箱 ${meta.spawnerBlockCount} | 宠物 ${meta.petCount}${meta.autoDiscoveredPetCount > 0 ? ` (自动发现 ${meta.autoDiscoveredPetCount})` : ''} | 成就 ${meta.achievementCount}`;
    if (viteLogger) {
      viteLogger.info(summary, { timestamp: true });
      for (const warn of meta.warnings) {
        viteLogger.warn(`[game-data] ${warn}`, { timestamp: true });
      }
    }
    return cachedPayload;
  };

  return {
    name: 'blockstory-game-data',

    configResolved(config) {
      projectRoot = config.root;
      viteLogger = config.logger;
    },

    buildStart() {
      rebuild();
    },

    resolveId(id) {
      if (id === VIRTUAL_MODULE_ID) {
        return RESOLVED_VIRTUAL_MODULE_ID;
      }
      return null;
    },

    load(id) {
      if (id !== RESOLVED_VIRTUAL_MODULE_ID) {
        return null;
      }
      const data = cachedPayload || rebuild();
      return [
        '// 由 vite/gameDataPlugin.js 在编译期根据原始数据表自动生成，请勿手动修改',
        `export const items = ${JSON.stringify(data.items)};`,
        `export const mobs = ${JSON.stringify(data.mobs)};`,
        `export const spawnerBlockNames = ${JSON.stringify(data.spawnerBlockNames)};`,
        `export const pets = ${JSON.stringify(data.pets)};`,
        `export const achievements = ${JSON.stringify(data.achievements)};`,
        `export const achievementMeta = ${JSON.stringify(data.achievementMeta)};`,
        `export const gameDataMeta = ${JSON.stringify(data.meta)};`,
      ].join('\n');
    },

    configureServer(server) {
      const data = cachedPayload || rebuild();
      const watchSet = new Set(data.watchFiles.map((file) => path.resolve(file).toLowerCase()));

      for (const watchFile of data.watchFiles) {
        server.watcher.add(watchFile);
      }

      const handleRawDataChange = (changedFile) => {
        const normalized = path.resolve(changedFile).toLowerCase();
        if (!watchSet.has(normalized)) return;

        cachedPayload = null;
        rebuild();

        const mod = server.moduleGraph.getModuleById(RESOLVED_VIRTUAL_MODULE_ID);
        if (mod) {
          server.moduleGraph.invalidateModule(mod);
        }
        server.ws.send({ type: 'full-reload' });
      };

      server.watcher.on('change', handleRawDataChange);
      server.watcher.on('add', handleRawDataChange);
      server.watcher.on('unlink', handleRawDataChange);
    },
  };
}
