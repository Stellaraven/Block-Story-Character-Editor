# BlockStory Item Dumper（BepInEx 5 Mono 运行时导出插件）

用于在 **Unity 6000.5+ Mono** 版本游戏中直接从运行时内存导出最新版原始数据表（内置游戏五语言 i18n：`zh-CN` / `zh-TW` / `en-US` / `ja-JP` / `ru-RU`）：
- `items_database.json`（完整物品 ID、多语言名称 `names`、`name_en`/`name_zh`、图标路径、`is_spawner` / `is_pet` 标记）
- `split_icons/`、`split_blocks/`、`split_blocks_transparent/`（按 `UIAtlas` 坐标精确切分的 PNG 图标）
- `antique_spawner_mob_mapping.json`（完整 `MOBTypes` 怪物 ID 与五语言名称映射 `display_names`）
- `pets_database.json`（完整 `PetNames.Type` 宠物存档键名、五语言名称 `names`、召唤物与图标路径映射）
- `achievements_database.json`（完整成就分类、条件、奖励及五语言标题/描述 `titles` / `descriptions`，建议在生存/故事/硬核模式下导出，避免创造模式自动销毁 `AchievementManager`）
- `dump_report.txt`（导出汇总与缺失检查报告）

> **编译期自动接入机制：** 同步原始数据表后，无需手动修改前端组件、宠物数组或复制宠物图标。执行 `pnpm dev` / `pnpm build` / `pnpm tauri build` 时，`vite/gameDataPlugin.js` 会在编译期自动将上述原始表生成为虚拟模块 `virtual:game-data`（并由 `src/data/gameData.js` 统一提供 O(1) 索引），自动接入新增物品、怪物 ID、刷怪箱、宠物及成就。

---

## 使用步骤

### 1. 安装 BepInEx 5 (win_x64) 到游戏目录
1. 从 [BepInEx GitHub Releases](https://github.com/BepInEx/BepInEx/releases) 下载最新版 **`BepInEx_win_x64_5.4.23.x.zip`**（注意是 **5.x Mono 版**，不要下 IL2CPP 版）。
2. 解压到游戏根目录 `E:\SteamLibrary\steamapps\common\BlockStory\`（确保 `winhttp.dll`、`doorstop_config.ini` 与 `Block Story.exe` 同级）。
3. 启动一次游戏并退回关闭，确认自动生成了 `BepInEx\plugins\` 目录。

### 2. 编译并放入插件 DLL
在编辑器仓库根目录执行：
```bash
dotnet build Scripttools/ItemDumper/BlockStoryItemDumper.csproj -c Release
```
（如果游戏不在默认路径，可加参数 `-p:GameDir="你的游戏目录"`）

将生成的 DLL：
`Scripttools/ItemDumper/bin/Release/netstandard2.1/BlockStoryItemDumper.dll`
复制到：
`E:\SteamLibrary\steamapps\common\BlockStory\BepInEx\plugins\`

### 3. 进游戏一键导出
1. 启动游戏并**进入任意一个存档世界**（`InvDatabase` 位于游戏世界场景中）。
2. 左上角会出现状态面板，提示检测到多个 `InvDatabase`。
3. 按 **`F9`**（或点击面板中的导出按钮），等待 1~2 秒即可完成导出。
4. 导出产物位于：
   `E:\SteamLibrary\steamapps\common\BlockStory\BepInEx\BlockStoryDump\`

### 4. 对比并同步到编辑器
```bash
# 先预览新旧版本差异（不改文件）
python Scripttools/ItemDumper/sync_dump.py

# 确认无误后同步写入 src/assets/Items/
python Scripttools/ItemDumper/sync_dump.py --apply
```
