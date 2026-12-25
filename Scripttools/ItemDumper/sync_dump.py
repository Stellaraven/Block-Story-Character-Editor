#!/usr/bin/env python3
"""
Block Story 运行时 Dump 差异对比与同步脚本

用法：
  # 1. 仅预览差异（不修改任何项目文件）
  python Scripttools/ItemDumper/sync_dump.py

  # 2. 指定自定义 dump 目录并预览差异
  python Scripttools/ItemDumper/sync_dump.py --dump-dir "E:/SteamLibrary/steamapps/common/BlockStory/BepInEx/BlockStoryDump"

  # 3. 确认无误后同步到 src/assets/Items/
  python Scripttools/ItemDumper/sync_dump.py --apply

  # 4. 同步时保留旧版已有但新版缺失中文翻译的条目（默认开启）
  python Scripttools/ItemDumper/sync_dump.py --apply --preserve-old-zh
"""

import argparse
import json
import shutil
from pathlib import Path

DEFAULT_DUMP_DIR = Path(r"E:\SteamLibrary\steamapps\common\BlockStory\BepInEx\BlockStoryDump")
PROJECT_ROOT = Path(__file__).resolve().parents[2]
TARGET_ITEMS_DIR = PROJECT_ROOT / "src" / "assets" / "Items"
ICON_FOLDERS = ("split_icons", "split_blocks", "split_blocks_transparent")


def load_json(path: Path) -> dict:
    with path.open("r", encoding="utf-8") as f:
        return json.load(f)


def save_json(path: Path, data: dict) -> None:
    with path.open("w", encoding="utf-8", newline="\n") as f:
        json.dump(data, f, ensure_ascii=False, indent=2)


def normalize_icon_paths(new_db: dict, dump_dir: Path) -> int:
    """修正因 Windows 去除文件名首尾空格导致的路径差异（如 ' Fence.png' -> 'Fence.png'）"""
    fixed = 0
    for item in new_db.get("items", []):
        icon_path = item.get("icon_path", "")
        if not icon_path:
            continue
        rel = icon_path.replace("../", "", 1)
        if (dump_dir / rel).exists():
            continue
        parts = icon_path.split("/")
        trimmed_name = parts[-1].strip()
        candidate_rel = "/".join(parts[1:-1] + [trimmed_name])
        if trimmed_name != parts[-1] and (dump_dir / candidate_rel).exists():
            normalized = f"../{candidate_rel}"
            item["icon_path"] = normalized
            item["icon_atlas"] = normalized
            fixed += 1
    return fixed


def preserve_locale_map(new_map: dict, old_map: dict, fallback_en: str) -> int:
    """若新版多语言字典某语言回退为英文或缺失，但旧版存在非英文译名，则沿用旧版译名"""
    if not isinstance(old_map, dict):
        return 0
    restored = 0
    for lang, old_val in old_map.items():
        if lang == "en-US" or not old_val or old_val == fallback_en:
            continue
        cur_val = new_map.get(lang, "")
        if not cur_val or cur_val == fallback_en:
            new_map[lang] = old_val
            restored += 1
    return restored


def preserve_old_translations(new_db: dict, old_db: dict) -> int:
    """若新版物品译名回退为英文，但旧版存在翻译，则沿用旧版译名（兼容 name_zh 与多语言 names）"""
    old_by_en = {item.get("name_en", ""): item for item in old_db.get("items", []) if item.get("name_en")}

    restored = 0
    for item in new_db.get("items", []):
        en = item.get("name_en", "")
        old_item = old_by_en.get(en)
        if not old_item:
            continue

        old_zh = old_item.get("name_zh", "")
        zh = item.get("name_zh", "")
        if old_zh and old_zh != en and (not zh or zh == en):
            item["name_zh"] = old_zh
            restored += 1

        if isinstance(item.get("names"), dict):
            old_names = dict(old_item.get("names") or {})
            if old_zh and old_zh != en and "zh-CN" not in old_names:
                old_names["zh-CN"] = old_zh
            restored += preserve_locale_map(item["names"], old_names, en)
            if item["names"].get("zh-CN"):
                item["name_zh"] = item["names"]["zh-CN"]
    return restored


def preserve_old_mob_translations(new_mobs: dict, old_mobs: dict) -> int:
    old_by_type = {entry.get("mob_type", ""): entry for entry in old_mobs.get("mappings", []) if entry.get("mob_type")}

    restored = 0
    for entry in new_mobs.get("mappings", []):
        mtype = entry.get("mob_type", "")
        old_entry = old_by_type.get(mtype)
        if not old_entry:
            continue

        en = entry.get("display_name_en", "")
        old_zh = old_entry.get("display_name_zh", "")
        zh = entry.get("display_name_zh", "")
        if old_zh and old_zh != en and (not zh or zh == en):
            entry["display_name_zh"] = old_zh
            restored += 1

        if isinstance(entry.get("display_names"), dict):
            old_names = dict(old_entry.get("display_names") or {})
            if old_zh and old_zh != en and "zh-CN" not in old_names:
                old_names["zh-CN"] = old_zh
            restored += preserve_locale_map(entry["display_names"], old_names, en)
            if entry["display_names"].get("zh-CN"):
                entry["display_name_zh"] = entry["display_names"]["zh-CN"]
    return restored


def diff_items(old_db: dict, new_db: dict, dump_dir: Path) -> None:
    old_by_en = {i["name_en"]: i for i in old_db.get("items", [])}
    new_by_en = {i["name_en"]: i for i in new_db.get("items", [])}

    added = [i for en, i in new_by_en.items() if en not in old_by_en]
    removed = [i for en, i in old_by_en.items() if en not in new_by_en]
    id_changed = [
        (old_by_en[en], new_by_en[en])
        for en in new_by_en
        if en in old_by_en and old_by_en[en]["id"] != new_by_en[en]["id"]
    ]

    missing_icons = []
    for item in new_db.get("items", []):
        icon_path = item.get("icon_path", "")
        if not icon_path:
            missing_icons.append((item["name_en"], "(空路径)"))
            continue
        rel = icon_path.replace("../", "", 1)
        if not (dump_dir / rel).exists():
            missing_icons.append((item["name_en"], icon_path))

    print("=" * 60)
    print(f"物品表对比: 旧版 {len(old_by_en)} 项 -> 新版 {len(new_by_en)} 项")
    print(f"  + 新增物品: {len(added)} 项")
    for item in sorted(added, key=lambda x: x["id"])[:30]:
        print(f"      [{item['id']} | db={item['databaseID']}] {item['name_en']} ({item['name_zh']})")
    if len(added) > 30:
        print(f"      ... 其余 {len(added) - 30} 项省略")

    print(f"  - 消失物品: {len(removed)} 项")
    for item in sorted(removed, key=lambda x: x["id"])[:20]:
        print(f"      [{item['id']} | db={item['databaseID']}] {item['name_en']} ({item['name_zh']})")
    if len(removed) > 20:
        print(f"      ... 其余 {len(removed) - 20} 项省略")

    print(f"  ~ ID 变更物品: {len(id_changed)} 项")
    for old_i, new_i in id_changed[:20]:
        print(f"      {old_i['name_en']}: {old_i['id']} -> {new_i['id']}")

    print(f"  ! 缺失图标文件: {len(missing_icons)} 项")
    for name, path in missing_icons[:20]:
        print(f"      {name}: {path}")


def diff_mobs(old_mobs: dict, new_mobs: dict) -> None:
    old_by_id = {m["mob_id"]: m for m in old_mobs.get("mappings", [])}
    new_by_id = {m["mob_id"]: m for m in new_mobs.get("mappings", [])}

    added = [m for mid, m in new_by_id.items() if mid not in old_by_id]
    renamed = [
        (old_by_id[mid], new_by_id[mid])
        for mid in new_by_id
        if mid in old_by_id and old_by_id[mid]["mob_type"] != new_by_id[mid]["mob_type"]
    ]

    print("=" * 60)
    print(f"怪物表对比: 旧版 {len(old_by_id)} 项 -> 新版 {len(new_by_id)} 项")
    print(f"  + 新增怪物: {len(added)} 项")
    for m in sorted(added, key=lambda x: x["mob_id"])[:30]:
        print(f"      [{m['mob_id']}] {m['mob_type']} -> {m['display_name_en']} / {m['display_name_zh']}")
    if len(added) > 30:
        print(f"      ... 其余 {len(added) - 30} 项省略")

    print(f"  ~ 枚举名变更: {len(renamed)} 项")
    for old_m, new_m in renamed[:20]:
        print(f"      [{old_m['mob_id']}] {old_m['mob_type']} -> {new_m['mob_type']}")


def preserve_old_achievement_translations(new_ach: dict, old_ach: dict) -> int:
    old_by_title = {entry.get("title", ""): entry for entry in old_ach.get("achievements", []) if entry.get("title")}

    restored = 0
    for entry in new_ach.get("achievements", []):
        title = entry.get("title", "")
        old_entry = old_by_title.get(title)
        if not old_entry:
            continue

        old_cn = old_entry.get("title_cn", "")
        title_cn = entry.get("title_cn", "")
        if old_cn and old_cn != title and (not title_cn or title_cn == title):
            entry["title_cn"] = old_cn
            restored += 1

        if isinstance(entry.get("titles"), dict):
            old_titles = dict(old_entry.get("titles") or {})
            if old_cn and old_cn != title and "zh-CN" not in old_titles:
                old_titles["zh-CN"] = old_cn
            restored += preserve_locale_map(entry["titles"], old_titles, title)
            if entry["titles"].get("zh-CN"):
                entry["title_cn"] = entry["titles"]["zh-CN"]
    return restored


def diff_achievements(old_ach: dict, new_ach: dict) -> None:
    old_by_title = {a["title"]: a for a in old_ach.get("achievements", [])}
    new_by_title = {a["title"]: a for a in new_ach.get("achievements", [])}

    added = [a for t, a in new_by_title.items() if t not in old_by_title]
    removed = [a for t, a in old_by_title.items() if t not in new_by_title]

    print("=" * 60)
    print(f"成就表对比: 旧版 {len(old_by_title)} 项 -> 新版 {len(new_by_title)} 项")
    print(f"  + 新增成就: {len(added)} 项")
    for a in added[:30]:
        print(f"      [{a['id']}] {a['title']} ({a.get('title_cn', '')})")
    if len(added) > 30:
        print(f"      ... 其余 {len(added) - 30} 项省略")

    print(f"  - 消失成就: {len(removed)} 项")
    for a in removed[:20]:
        print(f"      [{a['id']}] {a['title']} ({a.get('title_cn', '')})")
    if len(removed) > 20:
        print(f"      ... 其余 {len(removed) - 20} 项省略")


def preserve_old_pet_translations(new_pets: dict, old_pets: dict) -> int:
    """优先保留人工润色过的旧版宠物译名，并补全多语言 names 字典"""
    old_by_name = {entry.get("name", ""): entry for entry in old_pets.get("pets", []) if entry.get("name")}

    restored = 0
    for entry in new_pets.get("pets", []):
        name = entry.get("name", "")
        old_entry = old_by_name.get(name)
        if not old_entry:
            continue

        en = entry.get("name_en", "") or name
        old_zh = old_entry.get("name_zh", "")
        zh = entry.get("name_zh", "")
        # 优先保留人工润色过的旧版中文宠物名（如 Drako -> 小黑龙）
        if old_zh and old_zh != name and old_zh != en and zh != old_zh:
            entry["name_zh"] = old_zh
            restored += 1

        if isinstance(entry.get("names"), dict):
            old_names = dict(old_entry.get("names") or {})
            if old_zh and old_zh != name and old_zh != en:
                entry["names"]["zh-CN"] = old_zh
            restored += preserve_locale_map(entry["names"], old_names, en)
    return restored


def diff_pets(old_pets: dict, new_pets: dict) -> None:
    old_by_name = {p["name"]: p for p in old_pets.get("pets", [])}
    new_by_name = {p["name"]: p for p in new_pets.get("pets", [])}

    added = [p for n, p in new_by_name.items() if n not in old_by_name]
    removed = [p for n, p in old_by_name.items() if n not in new_by_name]

    print("=" * 60)
    print(f"宠物表对比: 旧版 {len(old_by_name)} 项 -> 新版 {len(new_by_name)} 项")
    print(f"  + 新增宠物: {len(added)} 项")
    for p in sorted(added, key=lambda x: x.get("type_id", 0)):
        print(f"      [{p.get('type_id', '?')}] {p['name']} ({p.get('name_zh', '')}) -> {p.get('icon_path', '')}")

    print(f"  - 消失宠物: {len(removed)} 项")
    for p in sorted(removed, key=lambda x: x.get("type_id", 0)):
        print(f"      [{p.get('type_id', '?')}] {p['name']} ({p.get('name_zh', '')})")


def apply_sync(
    dump_dir: Path,
    new_db: dict,
    new_mobs: dict | None,
    new_pets: dict | None,
    new_achievements: dict | None,
) -> None:
    save_json(TARGET_ITEMS_DIR / "items_database.json", new_db)
    print(f"\n[已写入] {TARGET_ITEMS_DIR / 'items_database.json'}")

    if new_mobs is not None:
        save_json(TARGET_ITEMS_DIR / "antique_spawner_mob_mapping.json", new_mobs)
        print(f"[已写入] {TARGET_ITEMS_DIR / 'antique_spawner_mob_mapping.json'}")

    if new_pets is not None:
        save_json(TARGET_ITEMS_DIR / "pets_database.json", new_pets)
        print(f"[已写入] {TARGET_ITEMS_DIR / 'pets_database.json'}")

    if new_achievements is not None:
        save_json(TARGET_ITEMS_DIR / "achievements_database.json", new_achievements)
        print(f"[已写入] {TARGET_ITEMS_DIR / 'achievements_database.json'}")

    copied_total = 0
    for folder in ICON_FOLDERS:
        src_dir = dump_dir / folder
        dst_dir = TARGET_ITEMS_DIR / folder
        if not src_dir.exists():
            continue
        dst_dir.mkdir(parents=True, exist_ok=True)
        count = 0
        for png in src_dir.glob("*.png"):
            shutil.copy2(png, dst_dir / png.name)
            count += 1
        copied_total += count
        print(f"[已同步] {folder}/: {count} 张 PNG")

    print(f"\n同步完成！共复制/更新 {copied_total} 张图标。")


def main() -> None:
    parser = argparse.ArgumentParser(description="对比并同步 Block Story 运行时导出的物品、怪物与成就数据")
    parser.add_argument("--dump-dir", type=Path, default=DEFAULT_DUMP_DIR, help="BepInEx Dump 输出目录")
    parser.add_argument("--apply", action="store_true", help="将新版数据与图标写入项目目录")
    parser.add_argument(
        "--no-preserve-old-zh",
        action="store_true",
        help="不沿用旧版中文翻译，完全采用游戏新表导出结果",
    )
    args = parser.parse_args()

    dump_items_path = args.dump_dir / "items_database.json"
    if not dump_items_path.exists():
        raise SystemExit(f"错误：找不到导出文件 {dump_items_path}\n请先在游戏中按 F9 执行导出。")

    old_db = load_json(TARGET_ITEMS_DIR / "items_database.json")
    new_db = load_json(dump_items_path)

    fixed_paths = normalize_icon_paths(new_db, args.dump_dir)
    if fixed_paths:
        print(f"[路径规范化] 已修正 {fixed_paths} 条首尾空格图标路径")

    if not args.no_preserve_old_zh:
        restored = preserve_old_translations(new_db, old_db)
        if restored:
            print(f"[翻译补全] 已沿用旧版 {restored} 条中文物品译名")

    diff_items(old_db, new_db, args.dump_dir)

    dump_mobs_path = args.dump_dir / "antique_spawner_mob_mapping.json"
    new_mobs = None
    if dump_mobs_path.exists():
        old_mobs = load_json(TARGET_ITEMS_DIR / "antique_spawner_mob_mapping.json")
        new_mobs = load_json(dump_mobs_path)
        if not args.no_preserve_old_zh:
            restored_mobs = preserve_old_mob_translations(new_mobs, old_mobs)
            if restored_mobs:
                print(f"[翻译补全] 已沿用旧版 {restored_mobs} 条中文怪物译名")
        diff_mobs(old_mobs, new_mobs)

    dump_pets_path = args.dump_dir / "pets_database.json"
    new_pets = None
    if dump_pets_path.exists():
        old_pets_path = TARGET_ITEMS_DIR / "pets_database.json"
        new_pets = load_json(dump_pets_path)
        if old_pets_path.exists():
            old_pets = load_json(old_pets_path)
            if not args.no_preserve_old_zh:
                restored_pets = preserve_old_pet_translations(new_pets, old_pets)
                if restored_pets:
                    print(f"[翻译补全] 已沿用旧版 {restored_pets} 条中文宠物译名")
            diff_pets(old_pets, new_pets)
        else:
            print(f"[宠物表] 将新建 {old_pets_path}（共 {len(new_pets.get('pets', []))} 项）")

    dump_ach_path = args.dump_dir / "achievements_database.json"
    new_achievements = None
    if dump_ach_path.exists():
        old_ach_path = TARGET_ITEMS_DIR / "achievements_database.json"
        new_achievements = load_json(dump_ach_path)
        if old_ach_path.exists():
            old_ach = load_json(old_ach_path)
            if not args.no_preserve_old_zh:
                restored_ach = preserve_old_achievement_translations(new_achievements, old_ach)
                if restored_ach:
                    print(f"[翻译补全] 已沿用旧版 {restored_ach} 条中文成就译名")
            diff_achievements(old_ach, new_achievements)
        else:
            print(f"[成就表] 将新建 {old_ach_path}（共 {len(new_achievements.get('achievements', []))} 项）")

    if args.apply:
        apply_sync(args.dump_dir, new_db, new_mobs, new_pets, new_achievements)
    else:
        print("\n当前为预览模式，未修改任何项目文件。确认无误后请加 --apply 参数执行同步。")


if __name__ == "__main__":
    main()
