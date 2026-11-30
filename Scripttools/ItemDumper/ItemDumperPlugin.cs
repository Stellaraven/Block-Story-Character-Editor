using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Text;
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
        public const string PluginVersion = "1.0.0";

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
            if (GUILayout.Button(_isDumping ? "正在导出..." : "立即导出物品表 + 图标 + 怪物表 (F9)", GUILayout.Height(30)))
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
                int itemCount = DumpItemsAndIcons(databases, zhSheets, enSheets, report);

                // 2. 导出刷怪箱怪物映射表
                int mobCount = DumpMobMapping(databases, zhSheets, enSheets, report);

                string reportPath = Path.Combine(DumpRootDir, "dump_report.txt");
                File.WriteAllText(reportPath, report.ToString(), new UTF8Encoding(false));

                _statusMessage = $"导出成功！物品 {itemCount} 项，怪物 {mobCount} 项 -> {DumpRootDir}";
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
                report.AppendLine($"加载语言表 {lang}: ItemNames={itemNamesCount} 条, Mobs={mobsCount} 条");
            }
            catch (Exception ex)
            {
                report.AppendLine($"警告：加载语言表 {lang} 失败: {ex.Message}");
            }
            return sheets;
        }

        private int DumpItemsAndIcons(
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

                        itemsById[id32] = new ItemRecord
                        {
                            id = id32,
                            id16 = item.id16,
                            databaseID = db.databaseID,
                            name_en = item.name,
                            name_zh = nameZh,
                            icon_sprite = spriteName,
                            icon_atlas = iconRelativePath,
                            icon_path = iconRelativePath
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

            return sortedItems.Count;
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
    }
}
