// stores/saveEditor.js
import { defineStore } from 'pinia';
import { invoke } from '@tauri-apps/api/core';
import { ElMessage } from 'element-plus';
import itemsDatabaseJson from '../assets/Items/items_database.json';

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

    // 物品数据库
    itemDatabase: [],
    itemDatabaseLoaded: false,

    // UI 状态
    isLoading: false,
    activeRightPanel: 'inventory', // 'inventory' | 'equipment' | 'quickslot' | 'pet'
    activePet: null, // 当前选中的宠物名称

    // ✅ 全局拖拽状态
    dragState: {
      isDragging: false,
      show: false,
      left: '0px',
      top: '0px',
      sourceSlotKey: null,
      itemName: null,
      itemCount: 0
    }
  }),

  getters: {
    // 检测所有可用的难度模式
    availableModes(state) {
      if (!state.decryptedData) return [];

      const allModes = [
        { key: 'creative', label: '创造', suffix: '_creative' },
        { key: 'hardcore', label: '硬核', suffix: '_hardcore' },
        { key: 'survival', label: '生存', suffix: '_survival' },
        { key: 'story', label: '故事', suffix: '' }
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
    // 加载物品数据库
    async loadItemDatabase() {
      if (this.itemDatabaseLoaded) return;

      try {
        // 与 ItemBrowser.vue / SpawnerEditor.vue 保持一致的静态导入，避免 Vite 混合导入警告
        const data = itemsDatabaseJson;
        this.itemDatabase = data.items || [];
        this.itemDatabaseLoaded = true;
        console.log(`物品数据库加载成功: ${this.itemDatabase.length} 个物品`);
      } catch (error) {
        console.error('加载物品数据库失败:', error);
        ElMessage.error('加载物品数据库失败');
      }
    },

    // 加载存档列表
    async loadSaveList() {
      try {
        this.saveList = await invoke('scan_encrypted_folder');
      } catch (error) {
        ElMessage.error(`加载存档列表失败: ${error}`);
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
            ? `存档 "${filename}" 加载成功（${result.encrypted ? '加密存档' : '明文存档'}）`
            : `存档 "${filename}" 加载成功`
        );
      } catch (error) {
        ElMessage.error(ENCRYPTION_ENABLED ? `解密失败: ${error}` : `加载失败: ${error}`);
        console.error(error);
      } finally {
        this.isLoading = false;
      }
    },

    // 保存修改
    // ENCRYPTION_ENABLED = false 时强制明文保存；开启后按 encrypt 参数或当前格式决定
    async saveSave({ encrypt = null } = {}) {
      if (!this.currentSaveFile) {
        ElMessage.warning('没有加载的存档');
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
            ? (shouldEncrypt ? '保存成功（已加密）' : '保存成功（明文）')
            : '保存成功'
        );

        // 刷新列表：更新修改时间
        this.loadSaveList().catch(() => {});
      } catch (error) {
        ElMessage.error(`保存失败: ${error}`);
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
      const labels = ['创造', '硬核', '生存', '故事'];
      const keys = ['creative', 'hardcore', 'survival', 'story'];

      suffixes.forEach((suffix, index) => {
        const hasData = this.hasKeysWithSuffix(suffix);
        if (hasData) {
          modes.push({
            key: keys[index],
            label: labels[index],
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
        ElMessage.warning('请先加载存档');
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
          ElMessage.success(`"${this.currentSaveFile}" 的每日任务已重置 (${resetCount} 个任务)`);
        } else {
          ElMessage.warning('没有已完成的每日任务需要重置');
        }
      } catch (error) {
        ElMessage.error(`重置失败: ${error}`);
        console.error(error);
      }
    },

    // 导出解密后的JSON到DecryptedFile目录
    async exportDecryptedJson() {
      if (!this.decryptedData || !this.currentSaveFile) {
        ElMessage.warning('请先加载存档');
        return;
      }

      this.isLoading = true;
      try {
        const exportPath = await invoke('export_decrypted_json', {
          data: this.decryptedData,
          filename: this.currentSaveFile,
          keyOrder: Object.keys(this.decryptedData || {})
        });

        ElMessage.success(`成功导出到: ${exportPath}`);
        console.log('导出路径:', exportPath);
      } catch (error) {
        ElMessage.error(`导出失败: ${error}`);
        console.error(error);
      } finally {
        this.isLoading = false;
      }
    }
  }
});
