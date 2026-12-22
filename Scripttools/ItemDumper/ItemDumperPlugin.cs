using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Text;
using System.Xml.Serialization;
using BepInEx;
using Blocksters.Terrain.chunk;
using com.mindblocks.i18n;
using Newtonsoft.Json;
using UnityEngine;

namespace BlockStoryItemDumper
{
    [BepInPlugin(PluginGuid, PluginName, PluginVersion)]
    public class ItemDumperPlugin : BaseUnityPlugin
    {
        public const string PluginGuid = "com.blockstory.itemdumper";
        public const string PluginName = "BlockStory Item Dumper";
        public const string PluginVersion = "1.2.0";

        private bool _showUi = true;
        private bool _isDumping = false;
        private string _statusMessage = "等待进入世界（加载 InvDatabase 后按 F9 或点击下方按钮导出）";
        private int _lastDetectedDbCount = -1;

        private string DumpRootDir => Path.Combine(Paths.BepInExRootPath, "BlockStoryDump");

        private void Awake()
        {
            Logger.LogInfo($"{PluginName} v{PluginVersion} 已加载。进入游戏世界后按 F9 导出映射表与图标，按 F10 切换界面显示。");
        }

        private void Update()
        {
            if (Input.GetKeyDown(KeyCode.F10))
            {
                _showUi = !_showUi;
            }

            // 检测 InvDatabase 就绪状态并提示一次
            int dbCount = GetDatabaseCountSafe();
            if (dbCount != _lastDetectedDbCount)
            {
                _lastDetectedDbCount = dbCount;
                if (dbCount > 0)
                {
                    _statusMessage = $"已检测到 {dbCount} 个 InvDatabase，按 F9 或点击按钮开始导出";
                    Logger.LogInfo($"[ItemDumper] 检测到 {dbCount} 个 InvDatabase 已加载，可按 F9 导出。");
                }
                else
                {
                    _statusMessage = "当前场景未加载 InvDatabase，请先进入任意存档世界";
                }
            }

            if (Input.GetKeyDown(KeyCode.F9) && !_isDumping)
            {
                ExecuteDump();
            }
        }

        private void OnGUI()
        {
            if (!_showUi)
            {
                return;
            }

            GUILayout.BeginArea(new Rect(14, 14, 420, 125), GUI.skin.box);
            GUILayout.Label($"<b>{PluginName} v{PluginVersion}</b> (F9 导出 / F10 隐藏)");
            GUILayout.Label(_statusMessage);

            GUI.enabled = !_isDumping;
            if (GUILayout.Button(_isDumping ? "正在导出..." : "立即导出物品 + 图标 + 怪物 + 宠物 + 成就 (F9)", GUILayout.Height(30)))
            {
                ExecuteDump();
            }
            GUI.enabled = true;

            GUILayout.EndArea();
        }

        private int GetDatabaseCountSafe()
        {
            try
            {
                var list = InvDatabase.list;
                return list != null ? list.Length : 0;
            }
            catch
            {
                return 0;
            }
        }

        private void ExecuteDump()
        {
            _isDumping = true;
            var report = new StringBuilder();
            report.AppendLine($"Block Story 运行时导出报告 - {DateTime.Now:yyyy-MM-dd HH:mm:ss}");
            report.AppendLine($"Unity 版本: {Application.unityVersion}");
            report.AppendLine(new string('=', 60));

            try
            {
                var databases = CollectDatabases(report);
                if (databases.Count == 0)
                {
                    _statusMessage = "导出取消：当前场景未找到任何 InvDatabase，请先进入游戏世界！";
                    Logger.LogWarning(_statusMessage);
                    return;
                }

                Directory.CreateDirectory(DumpRootDir);

                // 加载中英文翻译表（不修改玩家当前游戏语言设置）
                var zhSheets = LoadTranslationSheets(LanguageCode.ZH_CN, report);
                var enSheets = LoadTranslationSheets(LanguageCode.EN, report);

                // 1. 导出物品表与切片图标
                var exportedItems = DumpItemsAndIcons(databases, zhSheets, enSheets, report);

                // 2. 导出刷怪箱怪物映射表
                int mobCount = DumpMobMapping(databases, zhSheets, enSheets, report);

                // 3. 导出宠物数据表
                int petCount = DumpPets(exportedItems, zhSheets, enSheets, report);

                // 4. 导出成就数据表
                int achievementCount = DumpAchievements(zhSheets, enSheets, report);

                string reportPath = Path.Combine(DumpRootDir, "dump_report.txt");
                File.WriteAllText(reportPath, report.ToString(), new UTF8Encoding(false));

                _statusMessage = $"导出成功！物品 {exportedItems.Count} 项，怪物 {mobCount} 项，宠物 {petCount} 项，成就 {achievementCount} 项 -> {DumpRootDir}";
                Logger.LogInfo(_statusMessage);
            }
            catch (Exception ex)
            {
                _statusMessage = $"导出失败：{ex.Message}（详见 BepInEx 日志）";
                Logger.LogError($"[ItemDumper] 导出异常:\n{ex}");
            }
            finally
            {
                _isDumping = false;
            }
        }

        /// <summary>
        /// 收集场景中所有有效 InvDatabase，优先使用 InvDatabase.list，补充 FindObjectsOfTypeAll 中已加载项
        /// </summary>
        private List<InvDatabase> CollectDatabases(StringBuilder report)
        {
            var byDbId = new Dictionary<int, InvDatabase>();

            if (InvDatabase.list != null)
            {
                foreach (var db in InvDatabase.list)
                {
                    if (db != null && db.items != null && db.items.Count > 0)
                    {
                        byDbId[db.databaseID] = db;
                    }
                }
            }

            foreach (var db in Resources.FindObjectsOfTypeAll<InvDatabase>())
            {
                if (db != null && db.items != null && db.items.Count > 0 && !byDbId.ContainsKey(db.databaseID))
                {
                    byDbId[db.databaseID] = db;
                }
            }

            var result = byDbId.Values.OrderBy(d => d.databaseID).ToList();
            report.AppendLine($"发现 InvDatabase 数量: {result.Count}");
            foreach (var db in result)
            {
                string atlasName = db.iconAtlas != null ? db.iconAtlas.name : "null";
                string texName = (db.iconAtlas != null && db.iconAtlas.texture != null) ? db.iconAtlas.texture.name : "null";
                report.AppendLine($"  - databaseID={db.databaseID}, gameObject={db.gameObject.name}, items={db.items.Count}, defaultAtlas={atlasName} (tex={texName})");
            }
            report.AppendLine();

            return result;
        }

        private Dictionary<SheetTitle, Dictionary<string, string>> LoadTranslationSheets(LanguageCode lang, StringBuilder report)
        {
            var sheets = new Dictionary<SheetTitle, Dictionary<string, string>>();
            try
            {
                BaseTranslation.createSheets(lang, ref sheets);
                int itemNamesCount = sheets.TryGetValue(SheetTitle.ItemNames, out var itemNames) ? itemNames.Count : 0;
                int mobsCount = sheets.TryGetValue(SheetTitle.Mobs, out var mobs) ? mobs.Count : 0;
                int achievementsCount = sheets.TryGetValue(SheetTitle.Achievements, out var achs) ? achs.Count : 0;
                report.AppendLine($"加载语言表 {lang}: ItemNames={itemNamesCount} 条, Mobs={mobsCount} 条, Achievements={achievementsCount} 条");
            }
            catch (Exception ex)
            {
                report.AppendLine($"警告：加载语言表 {lang} 失败: {ex.Message}");
            }
            return sheets;
        }

        private List<ItemRecord> DumpItemsAndIcons(
            List<InvDatabase> databases,
            Dictionary<SheetTitle, Dictionary<string, string>> zhSheets,
            Dictionary<SheetTitle, Dictionary<string, string>> enSheets,
            StringBuilder report)
        {
            zhSheets.TryGetValue(SheetTitle.ItemNames, out var zhItemNames);
            enSheets.TryGetValue(SheetTitle.ItemNames, out var enItemNames);

            string splitIconsDir = Path.Combine(DumpRootDir, "split_icons");
            string splitBlocksDir = Path.Combine(DumpRootDir, "split_blocks");
            string splitBlocksTransDir = Path.Combine(DumpRootDir, "split_blocks_transparent");
            string rawAtlasesDir = Path.Combine(DumpRootDir, "raw_atlases");

            Directory.CreateDirectory(splitIconsDir);
            Directory.CreateDirectory(splitBlocksDir);
            Directory.CreateDirectory(splitBlocksTransDir);
            Directory.CreateDirectory(rawAtlasesDir);

            // 缓存每个图集的可读 Texture2D，避免重复 GPU Blit
            var readableAtlasCache = new Dictionary<Texture, Texture2D>();
            var atlasMapping = new Dictionary<string, string>();
            var exportedIconFiles = new HashSet<string>(StringComparer.OrdinalIgnoreCase);

            var itemsById = new Dictionary<int, ItemRecord>();
            int missingAtlasCount = 0;
            int missingSpriteCount = 0;

            try
            {
                foreach (var db in databases)
                {
                    foreach (var item in db.items)
                    {
                        if (item == null || string.IsNullOrEmpty(item.name))
                        {
                            continue;
                        }

                        int id32 = (db.databaseID << 16) | (item.id16 & 0xFFFF);
                        if (itemsById.ContainsKey(id32))
                        {
                            report.AppendLine($"警告：重复物品 ID={id32} (db={db.databaseID}, id16={item.id16}, name={item.name})，跳过重复项");
                            continue;
                        }

                        UIAtlas atlas = item.iconAtlas != null ? item.iconAtlas : db.iconAtlas;
                        string spriteName = item.iconName ?? "";
                        string folderName = ResolveIconFolder(atlas, db.databaseID);

                        string iconRelativePath = "";
                        if (atlas != null && atlas.texture != null)
                        {
                            string atlasKey = $"{atlas.name} ({atlas.texture.name})";
                            if (!atlasMapping.ContainsKey(atlasKey))
                            {
                                atlasMapping[atlasKey] = folderName;
                            }

                            var readableTex = GetOrCreateReadableAtlas(atlas, readableAtlasCache, rawAtlasesDir, report);
                            if (readableTex != null && !string.IsNullOrEmpty(spriteName))
                            {
                                var sprite = atlas.GetSprite(spriteName);
                                if (sprite != null)
                                {
                                    string safeFileName = SanitizeFileName(spriteName) + ".png";
                                    iconRelativePath = $"../{folderName}/{safeFileName}";

                                    string targetDir = folderName switch
                                    {
                                        "split_blocks" => splitBlocksDir,
                                        "split_blocks_transparent" => splitBlocksTransDir,
                                        _ => splitIconsDir
                                    };

                                    string fullPath = Path.Combine(targetDir, safeFileName);
                                    if (!exportedIconFiles.Contains(fullPath))
                                    {
                                        ExportSpritePng(readableTex, atlas, sprite, fullPath);
                                        exportedIconFiles.Add(fullPath);
                                    }
                                }
                                else
                                {
                                    missingSpriteCount++;
                                    report.AppendLine($"缺失 Sprite: item='{item.name}' (id={id32}), spriteName='{spriteName}', atlas='{atlas.name}'");
                                }
                            }
                        }
                        else
                        {
                            missingAtlasCount++;
                            report.AppendLine($"缺失 Atlas: item='{item.name}' (id={id32}), spriteName='{spriteName}'");
                        }

                        string nameZh = ResolveTranslation(item.name, zhItemNames, enItemNames);
                        bool isSpawner = (item.options & InvBaseItem.Option.Spawner) != 0;
                        bool isPet = (item.extraOptions & InvBaseItem.ExtraOption.Pet) != 0;

                        itemsById[id32] = new ItemRecord
                        {
                            id = id32,
                            id16 = item.id16,
                            databaseID = db.databaseID,
                            name_en = item.name,
                            name_zh = nameZh,
                            icon_sprite = spriteName,
                            icon_atlas = iconRelativePath,
                            icon_path = iconRelativePath,
                            category = (int)item.category,
                            is_spawner = isSpawner,
                            is_pet = isPet
                        };
                    }
                }
            }
            finally
            {
                // 释放临时创建的可读纹理，避免内存泄漏
                foreach (var tex in readableAtlasCache.Values)
                {
                    if (tex != null)
                    {
                        UnityEngine.Object.Destroy(tex);
                    }
                }
            }

            var sortedItems = itemsById.Values.OrderBy(i => i.id).ToList();
            var dbOutput = new ItemsDatabaseOutput
            {
                version = "2.0",
                total_items = sortedItems.Count,
                atlas_mapping = atlasMapping,
                items = sortedItems
            };

            string json = JsonConvert.SerializeObject(dbOutput, Formatting.Indented);
            File.WriteAllText(Path.Combine(DumpRootDir, "items_database.json"), json, new UTF8Encoding(false));

            report.AppendLine();
            report.AppendLine($"物品导出汇总: 共 {sortedItems.Count} 项，导出唯一图标 {exportedIconFiles.Count} 张");
            report.AppendLine($"  - 缺失 Atlas: {missingAtlasCount} 项");
            report.AppendLine($"  - 缺失 Sprite: {missingSpriteCount} 项");
            foreach (var group in sortedItems.GroupBy(x => x.databaseID).OrderBy(g => g.Key))
            {
                report.AppendLine($"  - databaseID={group.Key}: {group.Count()} 项");
            }
            report.AppendLine();

            return sortedItems;
        }

        private int DumpPets(
            List<ItemRecord> exportedItems,
            Dictionary<SheetTitle, Dictionary<string, string>> zhSheets,
            Dictionary<SheetTitle, Dictionary<string, string>> enSheets,
            StringBuilder report)
        {
            zhSheets.TryGetValue(SheetTitle.Mobs, out var zhMobs);
            enSheets.TryGetValue(SheetTitle.Mobs, out var enMobs);

            var pets = new List<PetRecord>();
            var seenNames = new HashSet<string>(StringComparer.OrdinalIgnoreCase);

            // 1. 枚举游戏内 PetNames.Type，通过 PetPrefabCatalog 获取存档实际键名前缀
            var enumValues = Enum.GetValues(typeof(PetNames.Type))
                .Cast<PetNames.Type>()
                .Where(t => t != PetNames.Type.Length && (int)t >= 0)
                .OrderBy(t => (int)t)
                .ToList();

            foreach (var petType in enumValues)
            {
                int typeId = (int)petType;
                string enumName = Enum.GetName(typeof(PetNames.Type), petType) ?? petType.ToString();
                string prefabName = ResolveCanonicalPetName(petType, enumName);
                if (string.IsNullOrEmpty(prefabName) || !seenNames.Add(prefabName))
                {
                    continue;
                }

                ItemRecord soulItem = FindPetSoulItem(exportedItems, prefabName, enumName);
                string displayEn = ResolvePetNameEn(prefabName, enumName, soulItem, enMobs);
                string displayZh = ResolvePetNameZh(prefabName, enumName, soulItem, zhMobs, displayEn);

                pets.Add(new PetRecord
                {
                    type_id = typeId,
                    enum_name = enumName,
                    name = prefabName,
                    name_en = displayEn,
                    name_zh = displayZh,
                    soul_item_name = soulItem?.name_en ?? "",
                    icon_sprite = soulItem?.icon_sprite ?? prefabName,
                    icon_path = soulItem?.icon_path ?? ""
                });
            }

            // 2. 兜底扫描带有 ExtraOption.Pet 标记但未在 PetNames.Type 枚举中匹配到的召唤物品
            foreach (var item in exportedItems.Where(i => i.is_pet))
            {
                string inferredName = NormalizeCompactKey(
                    !string.IsNullOrEmpty(item.icon_sprite)
                        ? item.icon_sprite
                        : StripSoulSuffix(item.name_en));

                if (string.IsNullOrEmpty(inferredName) || !seenNames.Add(inferredName))
                {
                    continue;
                }

                string displayEn = ResolvePetNameEn(inferredName, inferredName, item, enMobs);
                string displayZh = ResolvePetNameZh(inferredName, inferredName, item, zhMobs, displayEn);

                pets.Add(new PetRecord
                {
                    type_id = pets.Count,
                    enum_name = inferredName,
                    name = inferredName,
                    name_en = displayEn,
                    name_zh = displayZh,
                    soul_item_name = item.name_en,
                    icon_sprite = item.icon_sprite,
                    icon_path = item.icon_path
                });
            }

            var output = new PetsDatabaseOutput
            {
                version = "1.0",
                total_pets = pets.Count,
                pets = pets
            };

            string json = JsonConvert.SerializeObject(output, Formatting.Indented);
            File.WriteAllText(Path.Combine(DumpRootDir, "pets_database.json"), json, new UTF8Encoding(false));

            report.AppendLine($"宠物表导出汇总: 共 {pets.Count} 项");
            return pets.Count;
        }

        private static string ResolveCanonicalPetName(PetNames.Type petType, string enumName)
        {
            try
            {
                string prefab = PetPrefabCatalog.GetDefaultPrefabName((byte)(int)petType);
                if (!string.IsNullOrEmpty(prefab))
                {
                    return prefab.Replace("(Clone)", "").Trim();
                }
            }
            catch
            {
                // 回退到枚举名
            }
            return enumName;
        }

        private static ItemRecord FindPetSoulItem(List<ItemRecord> items, string prefabName, string enumName)
        {
            string targetPrefab = NormalizeCompactKey(prefabName);
            string targetEnum = NormalizeCompactKey(enumName);

            bool MatchesKey(string value)
            {
                string compact = NormalizeCompactKey(value);
                return !string.IsNullOrEmpty(compact) &&
                    (compact.Equals(targetPrefab, StringComparison.OrdinalIgnoreCase) ||
                     compact.Equals(targetEnum, StringComparison.OrdinalIgnoreCase));
            }

            // 优先匹配显式标记为 Pet 的召唤物，再按 icon_sprite / 物品名回退
            return items.FirstOrDefault(i => i.is_pet && MatchesKey(i.icon_sprite))
                ?? items.FirstOrDefault(i => i.is_pet && MatchesKey(StripSoulSuffix(i.name_en)))
                ?? items.FirstOrDefault(i => i.databaseID == 1 && MatchesKey(i.icon_sprite))
                ?? items.FirstOrDefault(i => i.databaseID == 1 && MatchesKey(StripSoulSuffix(i.name_en)));
        }

        private static string ResolvePetNameEn(
            string prefabName,
            string enumName,
            ItemRecord soulItem,
            Dictionary<string, string> enMobs)
        {
            if (enMobs != null)
            {
                if (enMobs.TryGetValue(prefabName, out string byPrefab) && !string.IsNullOrEmpty(byPrefab))
                {
                    return byPrefab;
                }
                if (enMobs.TryGetValue(enumName, out string byEnum) && !string.IsNullOrEmpty(byEnum))
                {
                    return byEnum;
                }
            }

            if (soulItem != null && !string.IsNullOrEmpty(soulItem.name_en))
            {
                string stripped = StripSoulSuffix(soulItem.name_en);
                if (!string.IsNullOrEmpty(stripped))
                {
                    return stripped;
                }
            }

            return prefabName;
        }

        private static string ResolvePetNameZh(
            string prefabName,
            string enumName,
            ItemRecord soulItem,
            Dictionary<string, string> zhMobs,
            string fallbackEn)
        {
            if (soulItem != null && !string.IsNullOrEmpty(soulItem.name_zh) && soulItem.name_zh != soulItem.name_en)
            {
                string stripped = soulItem.name_zh.EndsWith("之魂", StringComparison.Ordinal)
                    ? soulItem.name_zh.Substring(0, soulItem.name_zh.Length - 2).Trim()
                    : soulItem.name_zh.Trim();
                if (!string.IsNullOrEmpty(stripped))
                {
                    return stripped;
                }
            }

            if (zhMobs != null)
            {
                if (zhMobs.TryGetValue(prefabName, out string byPrefab) && !string.IsNullOrEmpty(byPrefab))
                {
                    return byPrefab;
                }
                if (zhMobs.TryGetValue(enumName, out string byEnum) && !string.IsNullOrEmpty(byEnum))
                {
                    return byEnum;
                }
            }

            return fallbackEn;
        }

        private static string StripSoulSuffix(string name)
        {
            if (string.IsNullOrEmpty(name)) return "";
            if (name.EndsWith(" Soul", StringComparison.OrdinalIgnoreCase))
            {
                return name.Substring(0, name.Length - 5).Trim();
            }
            if (name.EndsWith(" Pet", StringComparison.OrdinalIgnoreCase))
            {
                return name.Substring(0, name.Length - 4).Trim();
            }
            return name.Trim();
        }

        private static string NormalizeCompactKey(string value)
        {
            if (string.IsNullOrEmpty(value)) return "";
            return value.Replace(" ", "").Replace("_", "").Trim();
        }

        private int DumpMobMapping(
            List<InvDatabase> databases,
            Dictionary<SheetTitle, Dictionary<string, string>> zhSheets,
            Dictionary<SheetTitle, Dictionary<string, string>> enSheets,
            StringBuilder report)
        {
            zhSheets.TryGetValue(SheetTitle.Mobs, out var zhMobs);
            enSheets.TryGetValue(SheetTitle.Mobs, out var enMobs);
            zhSheets.TryGetValue(SheetTitle.ItemNames, out var zhItemNames);

            // 查找 Antique Spawner 的最新方块 ID 信息
            int spawnerId = 63;
            int spawnerId16 = 63;
            int spawnerDbId = 0;
            int spawnerCategory = 5;

            foreach (var db in databases)
            {
                var found = db.items.FirstOrDefault(i => i != null && i.name == "Antique Spawner");
                if (found != null)
                {
                    spawnerDbId = db.databaseID;
                    spawnerId16 = found.id16;
                    spawnerId = (db.databaseID << 16) | (found.id16 & 0xFFFF);
                    spawnerCategory = (int)found.category;
                    break;
                }
            }

            string spawnerNameZh = ResolveTranslation("Antique Spawner", zhItemNames, null);
            var mappings = new List<MobMappingEntry>();

            var enumValues = Enum.GetValues(typeof(MOBTypes))
                .Cast<MOBTypes>()
                .OrderBy(m => (int)m)
                .ToList();

            foreach (var mob in enumValues)
            {
                int mobId = (int)mob;
                string mobType = Enum.GetName(typeof(MOBTypes), mob) ?? mob.ToString();

                string displayEn = LookupOrDefault(enMobs, mobType, mobType);
                string displayZh = LookupOrDefault(zhMobs, mobType, displayEn);

                mappings.Add(new MobMappingEntry
                {
                    data = mobId,
                    mob_type = mobType,
                    mob_id = mobId,
                    display_name_en = displayEn,
                    display_name_zh = displayZh
                });
            }

            int minId = mappings.Count > 0 ? mappings.First().mob_id : 0;
            int maxId = mappings.Count > 0 ? mappings.Last().mob_id : 0;

            var output = new MobMappingOutput
            {
                description = "Antique Spawner block data to MOBTypes mapping with Chinese translation",
                block_info = new SpawnerBlockInfo
                {
                    block_id = spawnerId,
                    block_id16 = spawnerId16,
                    database_id = spawnerDbId,
                    block_name = "Antique Spawner",
                    block_name_zh = spawnerNameZh,
                    category = spawnerCategory
                },
                mappings = mappings,
                notes = new MobMappingNotes
                {
                    source_files = new List<string>
                    {
                        "Runtime dump via BlockStoryItemDumper (BepInEx)",
                        "MOBTypes enum + BaseTranslation (EN / ZH_CN Mobs)"
                    },
                    mapping_rule = "The data value in Antique Spawner block directly corresponds to the MOBTypes enum value",
                    translation_notes = "Chinese translations from ZH_CN/Mobs. When no Chinese translation exists, English name is used as fallback.",
                    total_mobs = mappings.Count,
                    data_range = $"{minId}-{maxId}"
                }
            };

            string json = JsonConvert.SerializeObject(output, Formatting.Indented);
            File.WriteAllText(Path.Combine(DumpRootDir, "antique_spawner_mob_mapping.json"), json, new UTF8Encoding(false));

            report.AppendLine($"怪物表导出汇总: 共 {mappings.Count} 项 (ID 范围 {minId}-{maxId})");
            return mappings.Count;
        }

        private int DumpAchievements(
            Dictionary<SheetTitle, Dictionary<string, string>> zhSheets,
            Dictionary<SheetTitle, Dictionary<string, string>> enSheets,
            StringBuilder report)
        {
            zhSheets.TryGetValue(SheetTitle.Achievements, out var zhAchievements);
            enSheets.TryGetValue(SheetTitle.Achievements, out var enAchievements);

            var byCategory = CollectAchievementXmls(report);
            if (byCategory.Count == 0)
            {
                report.AppendLine("成就表导出汇总: 未找到任何成就定义（若当前在创造模式，请进入生存/故事/硬核模式后再按 F9 导出）");
                return 0;
            }

            var records = new List<AchievementRecord>();
            var categoriesMeta = new Dictionary<string, AchievementCategoryMeta>();
            int hiddenCount = 0;
            int questLockedCount = 0;

            foreach (var kv in byCategory.OrderBy(p => (int)p.Key))
            {
                Achievement.Category category = kv.Key;
                string categoryName = ResolveAchievementCategoryName(category);
                int categoryId = (int)category;
                var xmlList = kv.Value;

                categoriesMeta[categoryId.ToString()] = new AchievementCategoryMeta
                {
                    name = categoryName,
                    count = xmlList.Count
                };

                for (int i = 0; i < xmlList.Count; i++)
                {
                    var xml = xmlList[i];
                    if (xml == null || string.IsNullOrEmpty(xml.title))
                    {
                        continue;
                    }

                    string completeQuest = string.IsNullOrEmpty(xml.completeQuest) ? null : xml.completeQuest;
                    string npc = string.IsNullOrEmpty(xml.npc) ? null : xml.npc;

                    if (xml.hidden)
                    {
                        hiddenCount++;
                    }
                    if (!string.IsNullOrEmpty(completeQuest))
                    {
                        questLockedCount++;
                    }

                    string titleCn = ResolveTranslation(xml.title, zhAchievements, enAchievements);

                    records.Add(new AchievementRecord
                    {
                        id = $"{categoryName}_{(i + 1):D3}",
                        title = xml.title,
                        title_cn = titleCn,
                        category = categoryName,
                        category_id = categoryId,
                        hidden = xml.hidden,
                        complete_quest = completeQuest,
                        npc = npc,
                        requirement = BuildAchievementRequirement(xml.option),
                        rewards = BuildAchievementRewards(xml.rewards)
                    });
                }
            }

            var output = new AchievementsDatabaseOutput
            {
                meta = new AchievementsMeta
                {
                    total_count = records.Count,
                    categories = categoriesMeta,
                    hidden_count = hiddenCount,
                    quest_locked_count = questLockedCount
                },
                achievements = records
            };

            string json = JsonConvert.SerializeObject(output, Formatting.Indented);
            File.WriteAllText(Path.Combine(DumpRootDir, "achievements_database.json"), json, new UTF8Encoding(false));

            report.AppendLine($"成就表导出汇总: 共 {records.Count} 项 (隐藏 {hiddenCount} 项, 任务解锁 {questLockedCount} 项)");
            foreach (var cat in categoriesMeta.OrderBy(c => int.Parse(c.Key)))
            {
                report.AppendLine($"  - [{cat.Key}] {cat.Value.name}: {cat.Value.count} 项");
            }

            return records.Count;
        }

        /// <summary>
        /// 从运行时 AchievementManager 收集全部成就 XML 定义；若当前处于创造模式（AchievementManager 被销毁），
        /// 回退扫描已加载的 TextAsset 资源。
        /// </summary>
        private static Dictionary<Achievement.Category, List<AchieveXml.Achievement>> CollectAchievementXmls(StringBuilder report)
        {
            var result = new Dictionary<Achievement.Category, List<AchieveXml.Achievement>>();

            // 途径 1：直接读取 AchievementManager 静态已加载字典（生存/故事/硬核模式）
            try
            {
                var dictField = typeof(AchievementManager).GetField("achievements", BindingFlags.Static | BindingFlags.NonPublic);
                var sourceXmlField = typeof(Achievement).GetField("sourceXml", BindingFlags.Instance | BindingFlags.NonPublic);

                if (dictField?.GetValue(null) is Dictionary<Achievement.Category, List<Achievement>> loadedDict && loadedDict.Count > 0)
                {
                    foreach (var kv in loadedDict)
                    {
                        if (kv.Value == null || kv.Value.Count == 0) continue;
                        var list = new List<AchieveXml.Achievement>();
                        foreach (var ach in kv.Value)
                        {
                            if (ach == null) continue;
                            if (sourceXmlField?.GetValue(ach) is AchieveXml.Achievement xml)
                            {
                                list.Add(xml);
                            }
                            else
                            {
                                list.Add(new AchieveXml.Achievement
                                {
                                    title = ach.title,
                                    completeQuest = ach.completeQuest,
                                    npc = ach.npc,
                                    hidden = ach.hidden
                                });
                            }
                        }
                        if (list.Count > 0)
                        {
                            result[kv.Key] = list;
                        }
                    }

                    if (result.Count > 0)
                    {
                        report.AppendLine("成就来源: AchievementManager.achievements（运行时已加载字典）");
                        return result;
                    }
                }
            }
            catch (Exception ex)
            {
                report.AppendLine($"警告：读取 AchievementManager.achievements 失败: {ex.Message}");
            }

            var serializer = new XmlSerializer(typeof(AchieveXml));

            // 途径 2：读取尚未清空的 AchievementManager.achievementsList（兼容 Start 完成前或未激活实例）
            try
            {
                foreach (var mgr in Resources.FindObjectsOfTypeAll<AchievementManager>())
                {
                    if (mgr == null || mgr.achievementsList == null || mgr.achievementsList.Count == 0) continue;
                    foreach (var data in mgr.achievementsList)
                    {
                        if (data == null || data.achievements == null || string.IsNullOrEmpty(data.achievements.text)) continue;
                        if (TryDeserializeAchieveXml(serializer, data.achievements.text, out var parsed) && parsed.achievements != null)
                        {
                            result[data.category] = parsed.achievements.Where(a => a != null).ToList();
                        }
                    }
                    if (result.Count > 0)
                    {
                        report.AppendLine("成就来源: AchievementManager.achievementsList（TextAsset XML）");
                        return result;
                    }
                }
            }
            catch (Exception ex)
            {
                report.AppendLine($"警告：读取 AchievementManager.achievementsList 失败: {ex.Message}");
            }

            // 途径 3：回退扫描内存中的 AchieveXml TextAsset（创造模式下 AchievementManager 会自毁，但资源可能仍在内存中）
            try
            {
                foreach (var ta in Resources.FindObjectsOfTypeAll<TextAsset>())
                {
                    if (ta == null || string.IsNullOrEmpty(ta.text)) continue;
                    if (!ta.text.Contains("<AchieveXml") && !ta.text.Contains("<achievements>")) continue;

                    if (TryDeserializeAchieveXml(serializer, ta.text, out var parsed) && parsed.achievements != null && parsed.achievements.Length > 0)
                    {
                        var cat = InferAchievementCategory(ta.name);
                        if (!result.ContainsKey(cat))
                        {
                            result[cat] = parsed.achievements.Where(a => a != null).ToList();
                        }
                    }
                }

                if (result.Count > 0)
                {
                    report.AppendLine("成就来源: Resources.FindObjectsOfTypeAll<TextAsset>()（XML 回退扫描）");
                }
            }
            catch (Exception ex)
            {
                report.AppendLine($"警告：回退扫描成就 TextAsset 失败: {ex.Message}");
            }

            return result;
        }

        private static bool TryDeserializeAchieveXml(XmlSerializer serializer, string xmlText, out AchieveXml result)
        {
            result = null;
            try
            {
                using var reader = new StringReader(xmlText);
                result = serializer.Deserialize(reader) as AchieveXml;
                return result != null;
            }
            catch
            {
                return false;
            }
        }

        private static string ResolveAchievementCategoryName(Achievement.Category category)
        {
            // 与编辑器现有 achievements_database.json 保持完全一致（Collector -> Collect）
            return category switch
            {
                Achievement.Category.Player => "Player",
                Achievement.Category.Creative => "Creative",
                Achievement.Category.Combat => "Combat",
                Achievement.Category.Collector => "Collect",
                Achievement.Category.Hide => "Hide",
                _ => category.ToString()
            };
        }

        private static Achievement.Category InferAchievementCategory(string assetName)
        {
            string lower = (assetName ?? "").ToLowerInvariant();
            if (lower.Contains("creative")) return Achievement.Category.Creative;
            if (lower.Contains("combat")) return Achievement.Category.Combat;
            if (lower.Contains("collect")) return Achievement.Category.Collector;
            if (lower.Contains("hide")) return Achievement.Category.Hide;
            return Achievement.Category.Player;
        }

        private static AchievementRequirement BuildAchievementRequirement(AchieveXml.Option option)
        {
            if (option == null)
            {
                return new AchievementRequirement
                {
                    type = "unknown",
                    description = "未知条件",
                    parameters = new Dictionary<string, string>(),
                    description_en = "Unknown requirement"
                };
            }

            if (option is AchieveXml.Player p)
            {
                string lvl = p.level.ToString();
                return new AchievementRequirement
                {
                    type = "player",
                    description = $"达到等级 {lvl}",
                    parameters = new Dictionary<string, string> { { "level", lvl } },
                    description_en = $"Reach Level {lvl}"
                };
            }

            if (option is AchieveXml.Pet pet)
            {
                string lvl = pet.level.ToString();
                string name = pet.name ?? "";
                var param = new Dictionary<string, string> { { "level", lvl } };
                if (!string.IsNullOrEmpty(name)) param["name"] = name;
                return new AchievementRequirement
                {
                    type = "pet",
                    description = string.IsNullOrEmpty(name) ? $"宠物达到等级 {lvl}" : $"宠物 {name} 达到等级 {lvl}",
                    parameters = param,
                    description_en = string.IsNullOrEmpty(name) ? $"Reach pet level {lvl}" : $"Reach {name} level {lvl}"
                };
            }

            if (option is AchieveXml.Travel tr)
            {
                string dist = tr.distance.ToString();
                string travelType = tr.type ?? "Walk";
                double km = tr.distance / 1000.0;
                string zhVerb = travelType switch
                {
                    "Walk" => "步行",
                    "Mount" => "骑乘移动",
                    "Vehicle" => "驾驶载具移动",
                    "Fly" => "飞行",
                    "Swim" => "游泳",
                    _ => $"{travelType} 移动"
                };
                return new AchievementRequirement
                {
                    type = "travel",
                    description = $"{zhVerb} {dist} 米 ({km:F1}公里)",
                    parameters = new Dictionary<string, string>
                    {
                        { "type", travelType },
                        { "distance", dist }
                    },
                    description_en = $"{travelType} {dist} meters"
                };
            }

            if (option is AchieveXml.Daily daily)
            {
                string cnt = daily.count.ToString();
                return new AchievementRequirement
                {
                    type = "daily",
                    description = $"完成 {cnt} 个每日任务",
                    parameters = new Dictionary<string, string> { { "count", cnt } },
                    description_en = $"Complete {cnt} daily quests"
                };
            }

            if (option is AchieveXml.DailyGift gift)
            {
                string cnt = gift.count.ToString();
                return new AchievementRequirement
                {
                    type = "dailygift",
                    description = $"连续领取 {cnt} 天每日礼物",
                    parameters = new Dictionary<string, string> { { "count", cnt } },
                    description_en = $"Receive {cnt} consecutive daily gifts"
                };
            }

            if (option is AchieveXml.BreakBlock bb)
            {
                string cnt = bb.count.ToString();
                var param = new Dictionary<string, string> { { "count", cnt } };
                if (!string.IsNullOrEmpty(bb.tool)) param["tool"] = bb.tool;
                return new AchievementRequirement
                {
                    type = "breakblock",
                    description = string.IsNullOrEmpty(bb.tool) ? $"破坏 {cnt} 个方块" : $"使用 {bb.tool} 破坏 {cnt} 个方块",
                    parameters = param,
                    description_en = string.IsNullOrEmpty(bb.tool) ? $"Break {cnt} blocks" : $"Break {cnt} blocks with {bb.tool}"
                };
            }

            if (option is AchieveXml.Kill kill)
            {
                string cnt = kill.count.ToString();
                string enemy = string.IsNullOrEmpty(kill.enemy) ? "Any" : kill.enemy;
                var param = new Dictionary<string, string>
                {
                    { "enemy", enemy },
                    { "count", cnt }
                };
                if (!string.IsNullOrEmpty(kill.item)) param["item"] = kill.item;

                string enemyZh = enemy == "Any" ? "任意敌人" : enemy;
                string descZh = string.IsNullOrEmpty(kill.item)
                    ? $"击杀 {cnt} 个 {enemyZh}"
                    : $"使用 {kill.item} 击杀 {cnt} 个 {enemyZh}";
                string descEn = string.IsNullOrEmpty(kill.item)
                    ? $"Kill {cnt} {enemy}"
                    : $"Kill {cnt} {enemy} with {kill.item}";

                return new AchievementRequirement
                {
                    type = "kill",
                    description = descZh,
                    parameters = param,
                    description_en = descEn
                };
            }

            if (option is AchieveXml.Item item)
            {
                string cnt = item.count.ToString();
                string itemName = item.item ?? "";
                var param = new Dictionary<string, string>
                {
                    { "item", itemName },
                    { "count", cnt }
                };
                if (item.data != 0) param["data"] = item.data.ToString();

                return new AchievementRequirement
                {
                    type = "collect",
                    description = $"收集 {cnt} 个 {itemName}",
                    parameters = param,
                    description_en = $"Collect {cnt} {itemName}"
                };
            }

            string fallbackType = option.GetType().Name.ToLowerInvariant();
            return new AchievementRequirement
            {
                type = fallbackType,
                description = fallbackType,
                parameters = new Dictionary<string, string>(),
                description_en = fallbackType
            };
        }

        private static List<AchievementRewardRecord> BuildAchievementRewards(AchieveXml.Reward[] rewards)
        {
            var list = new List<AchievementRewardRecord>();
            if (rewards == null) return list;

            foreach (var r in rewards)
            {
                if (r == null) continue;

                if (!string.IsNullOrEmpty(r.recipe))
                {
                    var param = new Dictionary<string, string> { { "recipe", r.recipe } };
                    if (!string.IsNullOrEmpty(r.type)) param["type"] = r.type;
                    list.Add(new AchievementRewardRecord
                    {
                        type = "recipe",
                        description = $"解锁配方: {r.recipe}",
                        parameters = param,
                        description_en = $"Unlock recipe: {r.recipe}"
                    });
                }
                else if (!string.IsNullOrEmpty(r.item))
                {
                    int cnt = r.count > 0 ? r.count : 1;
                    var param = new Dictionary<string, string>
                    {
                        { "item", r.item },
                        { "count", cnt.ToString() }
                    };
                    if (r.data != 0) param["data"] = r.data.ToString();
                    list.Add(new AchievementRewardRecord
                    {
                        type = "item",
                        description = $"{r.item} x{cnt}",
                        parameters = param,
                        description_en = $"{r.item} x{cnt}"
                    });
                }
                else if (r.exp > 0)
                {
                    string expStr = r.exp.ToString();
                    list.Add(new AchievementRewardRecord
                    {
                        type = "exp",
                        description = $"经验值 +{expStr}",
                        parameters = new Dictionary<string, string> { { "exp", expStr } },
                        description_en = $"Experience +{expStr}"
                    });
                }
            }

            return list;
        }

        private static string ResolveIconFolder(UIAtlas atlas, int databaseId)
        {
            if (atlas != null)
            {
                string combined = $"{atlas.name} {(atlas.texture != null ? atlas.texture.name : "")}".ToLowerInvariant();
                if (combined.Contains("transparent"))
                {
                    return "split_blocks_transparent";
                }
                if (combined.Contains("block"))
                {
                    return "split_blocks";
                }
                if (combined.Contains("icon"))
                {
                    return "split_icons";
                }
            }

            return databaseId switch
            {
                0 => "split_blocks",
                4 => "split_blocks_transparent",
                _ => "split_icons"
            };
        }

        /// <summary>
        /// 通过 RenderTexture + Graphics.Blit 复制可读的 Texture2D，兼容不可读的 GPU 纹理
        /// </summary>
        private Texture2D GetOrCreateReadableAtlas(
            UIAtlas atlas,
            Dictionary<Texture, Texture2D> cache,
            string rawAtlasesDir,
            StringBuilder report)
        {
            Texture src = atlas.texture;
            if (src == null)
            {
                return null;
            }

            if (cache.TryGetValue(src, out var existing))
            {
                return existing;
            }

            RenderTexture prev = RenderTexture.active;
            RenderTexture rt = RenderTexture.GetTemporary(
                src.width,
                src.height,
                0,
                RenderTextureFormat.ARGB32,
                RenderTextureReadWrite.sRGB);

            try
            {
                Graphics.Blit(src, rt);
                RenderTexture.active = rt;

                var readable = new Texture2D(src.width, src.height, TextureFormat.RGBA32, false);
                readable.ReadPixels(new Rect(0, 0, src.width, src.height), 0, 0);
                readable.Apply();

                cache[src] = readable;

                // 顺手保存一份原始图集大图，便于人工核对
                string rawName = SanitizeFileName($"{atlas.name}_{src.name}") + ".png";
                File.WriteAllBytes(Path.Combine(rawAtlasesDir, rawName), readable.EncodeToPNG());
                report.AppendLine($"缓存图集: atlas='{atlas.name}', texture='{src.name}', size={src.width}x{src.height}, coordinates={atlas.coordinates}");

                return readable;
            }
            finally
            {
                RenderTexture.active = prev;
                RenderTexture.ReleaseTemporary(rt);
            }
        }

        private static void ExportSpritePng(Texture2D readableAtlas, UIAtlas atlas, UIAtlas.Sprite sprite, string outputPath)
        {
            int texW = readableAtlas.width;
            int texH = readableAtlas.height;

            // 统一转为 Unity UV 坐标系（原点在左下角，与 Texture2D.GetPixels 一致）
            Rect uv = atlas.coordinates == UIAtlas.Coordinates.Pixels
                ? NGUIMath.ConvertToTexCoords(sprite.outer, texW, texH)
                : sprite.outer;

            int x = Mathf.Clamp(Mathf.RoundToInt(uv.x * texW), 0, texW - 1);
            int y = Mathf.Clamp(Mathf.RoundToInt(uv.y * texH), 0, texH - 1);
            int w = Mathf.Clamp(Mathf.RoundToInt(uv.width * texW), 1, texW - x);
            int h = Mathf.Clamp(Mathf.RoundToInt(uv.height * texH), 1, texH - y);

            Color[] pixels = readableAtlas.GetPixels(x, y, w, h);
            Texture2D iconTex;

            if (sprite.rotated)
            {
                // TexturePacker 顺时针旋转 90° 存储时，逆时针转回正向
                iconTex = new Texture2D(h, w, TextureFormat.RGBA32, false);
                var rotated = new Color[pixels.Length];
                for (int py = 0; py < h; py++)
                {
                    for (int px = 0; px < w; px++)
                    {
                        int dstX = py;
                        int dstY = w - 1 - px;
                        rotated[dstY * h + dstX] = pixels[py * w + px];
                    }
                }
                iconTex.SetPixels(rotated);
            }
            else
            {
                iconTex = new Texture2D(w, h, TextureFormat.RGBA32, false);
                iconTex.SetPixels(pixels);
            }

            iconTex.Apply();
            try
            {
                File.WriteAllBytes(outputPath, iconTex.EncodeToPNG());
            }
            finally
            {
                UnityEngine.Object.Destroy(iconTex);
            }
        }

        private static string ResolveTranslation(
            string key,
            Dictionary<string, string> zhDict,
            Dictionary<string, string> enDict)
        {
            if (zhDict != null && zhDict.TryGetValue(key, out string zh) && !string.IsNullOrEmpty(zh))
            {
                return zh;
            }
            if (enDict != null && enDict.TryGetValue(key, out string en) && !string.IsNullOrEmpty(en))
            {
                return en;
            }
            return key;
        }

        private static string LookupOrDefault(Dictionary<string, string> dict, string key, string fallback)
        {
            if (dict != null && dict.TryGetValue(key, out string val) && !string.IsNullOrEmpty(val))
            {
                return val;
            }
            return fallback;
        }

        private static string SanitizeFileName(string name)
        {
            char[] invalid = Path.GetInvalidFileNameChars();
            var sb = new StringBuilder(name.Length);
            foreach (char c in name)
            {
                sb.Append(Array.IndexOf(invalid, c) >= 0 ? '_' : c);
            }
            return sb.ToString().Trim();
        }

        private sealed class ItemsDatabaseOutput
        {
            public string version { get; set; }
            public int total_items { get; set; }
            public Dictionary<string, string> atlas_mapping { get; set; }
            public List<ItemRecord> items { get; set; }
        }

        private sealed class ItemRecord
        {
            public int id { get; set; }
            public int id16 { get; set; }
            public int databaseID { get; set; }
            public string name_en { get; set; }
            public string name_zh { get; set; }
            public string icon_sprite { get; set; }
            public string icon_atlas { get; set; }
            public string icon_path { get; set; }
            public int category { get; set; }
            public bool is_spawner { get; set; }
            public bool is_pet { get; set; }
        }

        private sealed class PetsDatabaseOutput
        {
            public string version { get; set; }
            public int total_pets { get; set; }
            public List<PetRecord> pets { get; set; }
        }

        private sealed class PetRecord
        {
            public int type_id { get; set; }
            public string enum_name { get; set; }
            public string name { get; set; }
            public string name_en { get; set; }
            public string name_zh { get; set; }
            public string soul_item_name { get; set; }
            public string icon_sprite { get; set; }
            public string icon_path { get; set; }
        }

        private sealed class MobMappingOutput
        {
            public string description { get; set; }
            public SpawnerBlockInfo block_info { get; set; }
            public List<MobMappingEntry> mappings { get; set; }
            public MobMappingNotes notes { get; set; }
        }

        private sealed class SpawnerBlockInfo
        {
            public int block_id { get; set; }
            public int block_id16 { get; set; }
            public int database_id { get; set; }
            public string block_name { get; set; }
            public string block_name_zh { get; set; }
            public int category { get; set; }
        }

        private sealed class MobMappingEntry
        {
            public int data { get; set; }
            public string mob_type { get; set; }
            public int mob_id { get; set; }
            public string display_name_en { get; set; }
            public string display_name_zh { get; set; }
        }

        private sealed class MobMappingNotes
        {
            public List<string> source_files { get; set; }
            public string mapping_rule { get; set; }
            public string translation_notes { get; set; }
            public int total_mobs { get; set; }
            public string data_range { get; set; }
        }

        private sealed class AchievementsDatabaseOutput
        {
            public AchievementsMeta meta { get; set; }
            public List<AchievementRecord> achievements { get; set; }
        }

        private sealed class AchievementsMeta
        {
            public int total_count { get; set; }
            public Dictionary<string, AchievementCategoryMeta> categories { get; set; }
            public int hidden_count { get; set; }
            public int quest_locked_count { get; set; }
        }

        private sealed class AchievementCategoryMeta
        {
            public string name { get; set; }
            public int count { get; set; }
        }

        private sealed class AchievementRecord
        {
            public string id { get; set; }
            public string title { get; set; }
            public string title_cn { get; set; }
            public string category { get; set; }
            public int category_id { get; set; }
            public bool hidden { get; set; }
            public string complete_quest { get; set; }
            public string npc { get; set; }
            public AchievementRequirement requirement { get; set; }
            public List<AchievementRewardRecord> rewards { get; set; }
        }

        private sealed class AchievementRequirement
        {
            public string type { get; set; }
            public string description { get; set; }
            public Dictionary<string, string> parameters { get; set; }
            public string description_en { get; set; }
        }

        private sealed class AchievementRewardRecord
        {
            public string type { get; set; }
            public string description { get; set; }
            public Dictionary<string, string> parameters { get; set; }
            public string description_en { get; set; }
        }
    }
}
