// stores/saveEditor.js
import { defineStore, acceptHMRUpdate } from 'pinia';
import { invoke } from '@tauri-apps/api/core';
import { ElMessage } from 'element-plus';
import { ITEMS, GAME_DATA_META } from '../data/gameData';
import { t } from '../i18n';

// 是否启用存档加解密相关功能（当前游戏已取消存档加密，暂时禁用；后续改为 true 即可恢复）
export const ENCRYPTION_ENABLED = false;

export const useSaveEditorStore = defineStore('saveEditor', {
  state: () => ({
    // 存档列表
    saveList: [],
    currentSaveFile: null,
    // 当前存档是否为加密存档（null = 尚未加载）
    currentSaveEncrypted: null,

    // 解密后的存档数据
    decryptedData: null,
    gameModes: [],
    activeMode: 'survival',

    // 各难度模式的数据
    playerData: {
      creative: {},
      hardcore: {},
      survival: {},
      story: {}
    },

    // 物品数据库（编译期由 virtual:game-data 自动生成）
    itemDatabase: ITEMS,
    itemDatabaseLoaded: true,

    // UI 状态
    isLoading: false,
    activeRightPanel: 'inventory', // 'inventory' | 'equipment' | 'quickslot' | 'pet'
    activePet: null // 当前选中的宠物名称
  }),

  getters: {
    // 检测所有可用的难度模式
    availableModes(state) {
      if (!state.decryptedData) return [];

      const allModes = [
        { key: 'creative', label: t('difficulty.creative'), suffix: '_creative' },
        { key: 'hardcore', label: t('difficulty.hardcore'), suffix: '_hardcore' },
        { key: 'survival', label: t('difficulty.survival'), suffix: '_survival' },
        { key: 'story', label: t('difficulty.story'), suffix: '' }
      ];

      return allModes.map(mode => ({
        ...mode,
        enabled: this.hasKeysWithSuffix(mode.suffix)
      }));
    },

    // 当前难度的后缀
    currentSuffix(state) {
      const map = {
        creative: '_creative',
        hardcore: '_hardcore',
        survival: '_survival',
        story: ''
      };
      return map[state.activeMode] || '';
    }
  },

  actions: {
    // 加载物品数据库（数据已在编译期注入，保留方法以兼容现有调用方）
    async loadItemDatabase() {
      if (this.itemDatabaseLoaded) return;

      this.itemDatabase = ITEMS;
      this.itemDatabaseLoaded = true;
      console.log(`物品数据库就绪: ${GAME_DATA_META.itemCount} 个物品`);
    },

    // 加载存档列表
    async loadSaveList() {
      try {
        this.saveList = await invoke('scan_encrypted_folder');
      } catch (error) {
        ElMessage.error(t('messages.loadSaveListFailed', { error }));
        console.error(error);
      }
    },

    // 读取存档（加解密禁用期间仅读取明文 JSON；重新启用后自动识别加密/明文）
    async decryptSave(filename) {
      this.isLoading = true;
      try {
        // 后端返回 { filename, encrypted, data }
        const result = await invoke('decrypt_save_file', { filename });

        this.decryptedData = result.data;
        this.currentSaveEncrypted = ENCRYPTION_ENABLED ? result.encrypted : false;
        this.currentSaveFile = filename;
        this.parseGameModes(result.data);

        ElMessage.success(
          ENCRYPTION_ENABLED
            ? t('messages.loadSaveSuccessWithFormat', {
                filename,
                format: result.encrypted ? t('messages.formatEncrypted') : t('messages.formatPlain')
              })
            : t('messages.loadSaveSuccess', { filename })
        );
      } catch (error) {
        ElMessage.error(
          ENCRYPTION_ENABLED
            ? t('messages.decryptSaveFailed', { error })
            : t('messages.loadSaveFailed', { error })
        );
        console.error(error);
      } finally {
        this.isLoading = false;
      }
    },

    // 保存修改
    // ENCRYPTION_ENABLED = false 时强制明文保存；开启后按 encrypt 参数或当前格式决定
    async saveSave({ encrypt = null } = {}) {
      if (!this.currentSaveFile) {
        ElMessage.warning(t('messages.noLoadedSave'));
        return;
      }

      const shouldEncrypt = ENCRYPTION_ENABLED
        ? (encrypt === null ? (this.currentSaveEncrypted ?? true) : encrypt)
        : false;

      this.isLoading = true;
      try {
        await invoke('encrypt_and_save', {
          data: this.decryptedData,
          filename: this.currentSaveFile,
          encrypt: shouldEncrypt,
          keyOrder: Object.keys(this.decryptedData || {})
        });

        this.currentSaveEncrypted = shouldEncrypt;
        ElMessage.success(
          ENCRYPTION_ENABLED
            ? (shouldEncrypt ? t('messages.saveSuccessEncrypted') : t('messages.saveSuccessPlain'))
            : t('messages.saveSuccess')
        );

        // 刷新列表：更新修改时间
        this.loadSaveList().catch(() => {});
      } catch (error) {
        ElMessage.error(t('messages.saveFailed', { error }));
        console.error(error);
      } finally {
        this.isLoading = false;
      }
    },

    // 解析游戏模式
    parseGameModes(data) {
      const modes = [];

      // 检测每个难度是否有数据
      const suffixes = ['_creative', '_hardcore', '_survival', ''];
      const keys = ['creative', 'hardcore', 'survival', 'story'];

      suffixes.forEach((suffix, index) => {
        const hasData = this.hasKeysWithSuffix(suffix);
        if (hasData) {
          modes.push({
            key: keys[index],
            label: t(`difficulty.${keys[index]}`),
            suffix: suffix
          });
        }
      });

      this.gameModes = modes;

      // 默认选择第一个可用的难度
      if (modes.length > 0 && !modes.find(m => m.key === this.activeMode)) {
        this.activeMode = modes[0].key;
      }
    },

    // 检查是否有指定后缀的键
    hasKeysWithSuffix(suffix) {
      if (!this.decryptedData) return false;

      return Object.keys(this.decryptedData).some(key => {
        if (suffix === '') {
          // 故事模式: 查找没有后缀的键
          return !key.endsWith('_creative') &&
                 !key.endsWith('_hardcore') &&
                 !key.endsWith('_survival');
        }
        return key.endsWith(suffix);
      });
    },

    // 重置每日任务
    async resetDailyQuests() {
      if (!this.decryptedData) {
        ElMessage.warning(t('messages.loadSaveFirst'));
        return;
      }

      try {
        const suffix = this.currentSuffix;

        // 1. 检查每日任务完成数量
        const completionCount = await invoke('check_daily_quest_count', {
          data: this.decryptedData,
          suffix
        });

        // 2. 确定新状态
        const newStatus = completionCount <= 5 ? 'daily' : 'dailyPlus';

        // 3. 生成昨天的时间戳
        const yesterday = new Date();
        yesterday.setDate(yesterday.getDate() - 1);
        const yesterdayStr = yesterday.toISOString().split('T')[0] + 'T00:00:00.0000000+08:00';

        let resetCount = 0;

        // 4. 遍历所有每日任务
        for (const key in this.decryptedData) {
          if (key.startsWith('Daily: ') && key.endsWith(suffix)) {
            // 提取任务名称
            const questName = key.replace('Daily: ', '').replace(suffix, '');
            const questKey = `Quest: ${questName}${suffix}`;

            // 只有当任务状态为 "#end" 时才重置
            if (this.decryptedData[questKey] === '#end') {
              // 修改时间戳为昨天
              this.decryptedData[key] = yesterdayStr;

              // 修改任务状态
              this.decryptedData[questKey] = newStatus;

              resetCount++;
            }
          }
        }

        // 5. 显示结果
        if (resetCount > 0) {
          ElMessage.success(
            t('messages.dailyResetSuccess', {
              filename: this.currentSaveFile,
              count: resetCount
            })
          );
        } else {
          ElMessage.warning(t('messages.dailyResetNone'));
        }
      } catch (error) {
        ElMessage.error(t('messages.dailyResetFailed', { error }));
        console.error(error);
      }
    },

    // 导出存档 JSON 到 Dumpedjson 目录
    async exportDecryptedJson() {
      if (!this.decryptedData || !this.currentSaveFile) {
        ElMessage.warning(t('messages.loadSaveFirst'));
        return;
      }

      this.isLoading = true;
      try {
        const exportPath = await invoke('export_decrypted_json', {
          data: this.decryptedData,
          filename: this.currentSaveFile,
          keyOrder: Object.keys(this.decryptedData || {})
        });

        ElMessage.success(t('messages.exportJsonSuccess', { path: exportPath }));
        console.log('导出路径:', exportPath);
      } catch (error) {
        ElMessage.error(t('messages.exportJsonFailed', { error }));
        console.error(error);
      } finally {
        this.isLoading = false;
      }
    }
  }
});

// 支持 Vite 开发模式热更新时同步新增的 state / getter / action
if (import.meta.hot) {
  import.meta.hot.accept(acceptHMRUpdate(useSaveEditorStore, import.meta.hot));
}
