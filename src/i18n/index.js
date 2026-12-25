/**
 * 轻量响应式国际化模块（零外部依赖，兼容组件、Pinia Store 与工具函数）
 */
import { ref, computed } from 'vue';
import elZhCn from 'element-plus/es/locale/lang/zh-cn';
import elZhTw from 'element-plus/es/locale/lang/zh-tw';
import elEn from 'element-plus/es/locale/lang/en';
import elJa from 'element-plus/es/locale/lang/ja';
import elRu from 'element-plus/es/locale/lang/ru';

import zhCN from './locales/zh-CN';
import zhTW from './locales/zh-TW';
import enUS from './locales/en-US';
import jaJP from './locales/ja-JP';
import ruRU from './locales/ru-RU';

const STORAGE_KEY = 'bs_editor_locale';
const DEFAULT_LOCALE = 'zh-CN';
const FALLBACK_LOCALE = 'en-US';

export const AVAILABLE_LOCALES = Object.freeze([
  { code: 'zh-CN', label: '简体中文', shortLabel: '简中', elementLocale: elZhCn, isZh: true },
  { code: 'zh-TW', label: '繁體中文', shortLabel: '繁中', elementLocale: elZhTw, isZh: true },
  { code: 'en-US', label: 'English', shortLabel: 'EN', elementLocale: elEn, isZh: false },
  { code: 'ja-JP', label: '日本語', shortLabel: '日本語', elementLocale: elJa, isZh: false },
  { code: 'ru-RU', label: 'Русский', shortLabel: 'RU', elementLocale: elRu, isZh: false },
]);

const LOCALE_META_MAP = new Map(AVAILABLE_LOCALES.map((item) => [item.code, item]));

export const MESSAGES = Object.freeze({
  'zh-CN': zhCN,
  'zh-TW': zhTW,
  'en-US': enUS,
  'ja-JP': jaJP,
  'ru-RU': ruRU,
});

/**
 * 将浏览器/系统语言标识规范化为受支持的语言代码
 */
export function resolveLocaleCode(rawLocale) {
  if (!rawLocale || typeof rawLocale !== 'string') {
    return DEFAULT_LOCALE;
  }

  const trimmed = rawLocale.trim();
  if (LOCALE_META_MAP.has(trimmed)) {
    return trimmed;
  }

  const lower = trimmed.toLowerCase();
  if (lower.startsWith('zh')) {
    if (lower.includes('tw') || lower.includes('hk') || lower.includes('mo') || lower.includes('hant')) {
      return 'zh-TW';
    }
    return 'zh-CN';
  }
  if (lower.startsWith('ja')) return 'ja-JP';
  if (lower.startsWith('ru')) return 'ru-RU';
  if (lower.startsWith('en')) return 'en-US';

  return FALLBACK_LOCALE;
}

function detectInitialLocale() {
  try {
    if (typeof localStorage !== 'undefined') {
      const saved = localStorage.getItem(STORAGE_KEY);
      if (saved && LOCALE_META_MAP.has(saved)) {
        return saved;
      }
    }
  } catch {
    // 忽略受限环境下的 localStorage 访问异常
  }

  if (typeof navigator !== 'undefined') {
    const browserLang = navigator.language || (Array.isArray(navigator.languages) ? navigator.languages[0] : '');
    if (browserLang) {
      return resolveLocaleCode(browserLang);
    }
  }

  return DEFAULT_LOCALE;
}

const currentLocale = ref(detectInitialLocale());

function syncDocumentMeta(localeCode) {
  if (typeof document === 'undefined') return;
  document.documentElement.lang = localeCode;
  document.title = t('app.title');
}

/**
 * 按点路径读取嵌套字典对象
 */
function lookupPath(dict, key) {
  if (!dict || !key) return undefined;
  const segments = key.split('.');
  let node = dict;
  for (const segment of segments) {
    if (node && typeof node === 'object' && Object.prototype.hasOwnProperty.call(node, segment)) {
      node = node[segment];
    } else {
      return undefined;
    }
  }
  return typeof node === 'string' ? node : undefined;
}

/**
 * 翻译键并替换 `{param}` 占位符
 */
export function t(key, params = null) {
  const code = currentLocale.value;
  let template =
    lookupPath(MESSAGES[code], key) ??
    lookupPath(MESSAGES[FALLBACK_LOCALE], key) ??
    lookupPath(MESSAGES[DEFAULT_LOCALE], key) ??
    key;

  if (!params || typeof params !== 'object') {
    return template;
  }

  return template.replace(/\{(\w+)\}/g, (match, name) => {
    return Object.prototype.hasOwnProperty.call(params, name) ? String(params[name]) : match;
  });
}

/**
 * 切换当前界面语言并持久化
 */
export function setLocale(localeCode) {
  const resolved = resolveLocaleCode(localeCode);
  currentLocale.value = resolved;

  try {
    if (typeof localStorage !== 'undefined') {
      localStorage.setItem(STORAGE_KEY, resolved);
    }
  } catch {
    // 忽略持久化失败
  }

  syncDocumentMeta(resolved);
  return resolved;
}

export function isZhLocale(localeCode = currentLocale.value) {
  return Boolean(LOCALE_META_MAP.get(localeCode)?.isZh);
}

export function isEnLocale(localeCode = currentLocale.value) {
  return String(localeCode || '').toLowerCase().startsWith('en');
}

/**
 * 根据当前界面语言选择双语游戏数据文本（中英文数据表通用）
 */
export function pickLocalizedText(zhText, enText, localeCode = currentLocale.value) {
  if (isZhLocale(localeCode)) {
    return zhText || enText || '';
  }
  return enText || zhText || '';
}

/**
 * 从游戏导出的多语言字典中按当前语言取译名（支持 zh-CN / zh-TW / en-US / ja-JP / ru-RU 及未来扩展语言）
 */
export function pickFromLocaleMap(localeMap, fallbackZh, fallbackEn, localeCode = currentLocale.value) {
  if (localeMap && typeof localeMap === 'object') {
    const exact = localeMap[localeCode];
    if (typeof exact === 'string' && exact.trim()) {
      return exact.trim();
    }
    // 繁体中文缺失时优先回退简体中文，而非直接回退英文
    if (localeCode === 'zh-TW' && typeof localeMap['zh-CN'] === 'string' && localeMap['zh-CN'].trim()) {
      return localeMap['zh-CN'].trim();
    }
  }
  return pickLocalizedText(fallbackZh, fallbackEn, localeCode);
}

/**
 * 物品浏览器顶部非英文译名解析：
 * - 英文界面下返回空字符串（仅在底部白色小字幕位置显示英文 ID）
 * - 所有非英文界面（简中/繁中/日文/俄文及未来语言）统一返回对应译名，放置在与中文相同的顶部位置
 */
export function pickNonEnglishName(localeMap, fallbackZh, fallbackEn, localeCode = currentLocale.value) {
  if (isEnLocale(localeCode)) {
    return '';
  }

  if (localeMap && typeof localeMap === 'object') {
    const exact = localeMap[localeCode];
    if (typeof exact === 'string' && exact.trim()) {
      // 若其他非中文语言尚未重新导出或游戏无该语言翻译且与英文相同，简中仍沿用旧行为，其余语言避免重复显示两行英文
      if (localeCode === 'zh-CN' || exact.trim() !== String(fallbackEn || '').trim()) {
        return exact.trim();
      }
    }
    if (localeCode === 'zh-TW') {
      const zhCn = localeMap['zh-CN'] || fallbackZh;
      if (typeof zhCn === 'string' && zhCn.trim()) {
        return zhCn.trim();
      }
    }
  }

  if (localeCode === 'zh-CN' || localeCode === 'zh-TW') {
    return String(fallbackZh || '').trim();
  }

  return '';
}

/**
 * 收集某实体在多语言字典中的全部非空文本，用于跨语言搜索匹配
 */
export function collectLocaleSearchTexts(localeMap, ...extras) {
  const texts = [];
  if (localeMap && typeof localeMap === 'object') {
    for (const val of Object.values(localeMap)) {
      if (typeof val === 'string' && val.trim()) {
        texts.push(val.toLowerCase());
      }
    }
  }
  for (const extra of extras) {
    if (typeof extra === 'string' && extra.trim()) {
      texts.push(extra.toLowerCase());
    }
  }
  return texts;
}

/**
 * Vue 组合式接口
 */
export function useI18n() {
  const localeMeta = computed(
    () => LOCALE_META_MAP.get(currentLocale.value) || LOCALE_META_MAP.get(DEFAULT_LOCALE)
  );
  const elementLocale = computed(() => localeMeta.value.elementLocale);
  const isZh = computed(() => localeMeta.value.isZh);
  const isEn = computed(() => isEnLocale(currentLocale.value));

  return {
    locale: currentLocale,
    localeMeta,
    elementLocale,
    isZh,
    isEn,
    availableLocales: AVAILABLE_LOCALES,
    setLocale,
    t,
    pickLocalizedText,
    pickFromLocaleMap,
    pickNonEnglishName,
    collectLocaleSearchTexts,
  };
}

// 初始化时同步文档 lang 与标题
syncDocumentMeta(currentLocale.value);
