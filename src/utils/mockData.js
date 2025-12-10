// 模拟数据 - 用于前端开发测试

export const mockSaveList = [
  {
    filename: 'test_save_survival.chr',
    path: 'EncryptedFile/test_save_survival.chr',
    last_modified: Math.floor(Date.now() / 1000) - 3600,
    file_size: 125840
  },
  {
    filename: 'test_save_creative.chr',
    path: 'EncryptedFile/test_save_creative.chr',
    last_modified: Math.floor(Date.now() / 1000) - 7200,
    file_size: 98320
  },
  {
    filename: 'backup_20241210.chr',
    path: 'EncryptedFile/backup_20241210.chr',
    last_modified: Math.floor(Date.now() / 1000) - 86400,
    file_size: 134567
  }
];

export const mockDecryptedData = {
  // 生存模式数据
  'Current Level_survival': 120,
  'Current Experience_survival': 37023,
  'Skill Points_survival': 15,

  // 每日任务
  'Daily: Scary Giant_survival': '2025-11-09T00:00:00.0000000+08:00',
  'Quest: Scary Giant_survival': '#end',
  'Quest Complete: Scary Giant_survival': 26,

  'Daily: Dragon Hunt_survival': '2025-12-09T00:00:00.0000000+08:00',
  'Quest: Dragon Hunt_survival': 'daily',
  'Quest Complete: Dragon Hunt_survival': 3,

  // 成就数据
  'Achieve: Legendary Miner break _survival': 45000,
  'Achieve: Dragon Slayer kill 48_survival': 12,
  'Achieve: Master Crafter craft _survival': 5000,

  // 宠物数据
  'Drako_name_0_survival': 'Health Potion',
  'Drako_count_0_survival': 5,
  'Drako(Clone) Current Level_survival': 50,

  'Arachy_name_0_survival': 'Magic Stone',
  'Arachy_count_0_survival': 3,

  // 创造模式数据
  'Current Level_creative': 999,
  'Current Experience_creative': 999999,

  // 物品栏数据示例
  'Inventory_name_4_survival': 'Iron Ore',
  'Inventory_count_4_survival': 128,
  'Inventory_name_5_survival': 'Gold Ore',
  'Inventory_count_5_survival': 64
};

export const mockAchievements = [
  {
    id: 1,
    title: 'Legendary Miner',
    type: 'break',
    count: 100000,
    requirement: 'Break 100,000 blocks',
    description: "You've broken an incredible amount of blocks!"
  },
  {
    id: 2,
    title: 'Dragon Slayer',
    type: 'kill',
    targetId: 48,
    count: 25,
    requirement: 'Kill 25 Dragons',
    description: 'Defeat 25 powerful dragons'
  },
  {
    id: 3,
    title: 'Master Crafter',
    type: 'craft',
    count: 10000,
    requirement: 'Craft 10,000 items',
    description: 'Craft thousands of items'
  }
];
