#!/usr/bin/env python3
"""Génère l'inventaire de couverture depuis Create 6.0.10 officiel.

Lit la source Java officielle (tag `mc1.21.1-6.0.10`, commit `ac0c444...`) et le JAR
officiel local. Écrit `coverage/registries.json`, `coverage/CHECKLIST.md` et
`coverage/SUMMARY.md`. Les cases cochées dans CHECKLIST.md sont conservées.
"""
from __future__ import annotations

import argparse
import json
import re
import subprocess
import zipfile
from collections import Counter, defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CREATE_TAG = "mc1.21.1-6.0.10"
CREATE_COMMIT = "ac0c444d9828da3453ae8cc65338e8de063286fb"
DEFAULT_SOURCE = ROOT / "target" / "reference" / "create-src"
DEFAULT_JAR = ROOT / "target" / "upstream" / "create-1.21.1-6.0.10.jar"
DEFAULT_OUT = ROOT / "coverage"

ORDER = ["Kinetics", "Materials", "Logistics", "Fluids", "Contraptions", "Schematics", "Curiosities", "Palettes"]
SECTION_RE = re.compile(r"^\s*// ([A-Z][a-z]+)\s*$")
CHECKED_RE = re.compile(r"^- \[x\] `([a-z_]+):(.+)`", re.M)


def read_jar(jar: Path) -> tuple[set[str], dict[str, str], set[str]]:
    """Renvoie (ids des blockstates, langue en_us, modèles d'objets de premier niveau)."""
    with zipfile.ZipFile(jar) as z:
        names = z.namelist()
        blocks = {
            n.rsplit("/", 1)[1][:-5]
            for n in names
            if n.startswith("assets/create/blockstates/") and n.endswith(".json") and n.count("/") == 3
        }
        items: set[str] = set()
        for n in names:
            if n.startswith("assets/create/models/item/") and n.endswith(".json"):
                rest = n[len("assets/create/models/item/"):-5]
                if "/" not in rest:
                    items.add(rest)
        lang = json.loads(z.read("assets/create/lang/en_us.json"))
    return blocks, lang, items


def ids_from_lang(lang: dict[str, str], prefix: str) -> dict[str, str]:
    """Ids de premier niveau : `block.create.<id>` sans suffixe `.tooltip...`."""
    out: dict[str, str] = {}
    for key, value in lang.items():
        if key.startswith(prefix):
            rest = key[len(prefix):]
            if "." not in rest:
                out[rest] = value
    return out


def block_areas(create_src: Path) -> dict[str, str]:
    """Section de AllBlocks.java pour chaque bloc déclaré explicitement."""
    path = create_src / "src/main/java/com/simibubi/create/AllBlocks.java"
    section = "Schematics"
    areas: dict[str, str] = {}
    for line in path.read_text(encoding="utf-8").splitlines():
        if "PALETTES_CREATIVE_TAB" in line:
            section = "Palettes"
        m = SECTION_RE.match(line)
        if m and m.group(1) != "Load" and section != "Palettes":
            section = m.group(1)
        for q in re.finditer(r'\.block\(\s*"([a-z0-9_]+)"', line):
            areas[q.group(1)] = section
    return areas


def item_areas(create_src: Path) -> dict[str, str]:
    """Section de AllItems.java pour chaque objet autonome déclaré."""
    path = create_src / "src/main/java/com/simibubi/create/AllItems.java"
    section = "Materials"
    areas: dict[str, str] = {}
    patterns = [
        re.compile(r'\.item\(\s*"([a-z0-9_]+)"'),
        re.compile(r'(?:ingredient|sequencedIngredient|taggedIngredient)\(\s*"([a-z0-9_]+)"'),
    ]
    for line in path.read_text(encoding="utf-8").splitlines():
        m = SECTION_RE.match(line)
        if m and m.group(1) != "Load":
            section = "Materials" if m.group(1) == "Shortcuts" else m.group(1)
        for pat in patterns:
            for q in pat.finditer(line):
                areas[q.group(1)] = section
        for q in re.finditer(r"compatCrushedOre\((\w+)\)", line):
            areas[f"crushed_raw_{q.group(1).lower()}"] = section
    return areas


ITEM_KEYWORDS = (
    "ingot", "sheet", "nugget", "crushed_raw", "zinc", "brass", "copper", "cardboard",
    "rose_quartz", "obsidian", "flour", "dough", "pulp", "whisk", "propeller", "transmitter",
    "electron_tube", "precision_mechanism", "incomplete", "chromatic_compound", "shadow_steel",
    "refined_radiance", "experience_nugget", "bar_of_chocolate", "sweet_roll", "honeyed_apple",
    "chocolate_glazed_berries", "wheat", "cinder", "andesite_alloy", "crafter_slot_cover",
    "brass_hand", "sturdy_sheet", "track",
)


def guess_item_area(name: str) -> str:
    if any(k in name for k in ITEM_KEYWORDS):
        return "Materials"
    return "Curiosities"


def parse_ids(create_src: Path, rel: str, patterns: list[str], prefix: str = "create:") -> list[str]:
    text = (create_src / "src/main/java/com/simibubi/create" / rel).read_text(encoding="utf-8")
    ids: set[str] = set()
    for pat in patterns:
        for q in re.finditer(pat, text):
            value = q.group(1)
            if value:
                ids.add(prefix + value.lower())
    return sorted(ids)


def git_head(source: Path) -> str | None:
    if not (source / ".git").exists():
        return None
    try:
        return subprocess.check_output(["git", "-C", str(source), "rev-parse", "HEAD"], text=True).strip()
    except (OSError, subprocess.CalledProcessError):
        return None


def build(source: Path, jar: Path, out: Path) -> dict:
    blocks_raw, lang, top_models = read_jar(jar)
    block_names = ids_from_lang(lang, "block.create.")
    standalone_names = ids_from_lang(lang, "item.create.")

    if set(block_names) != blocks_raw:
        raise SystemExit(
            "Incohérence entre les blockstates du JAR et la langue "
            f"({len(blocks_raw)} vs {len(block_names)})"
        )

    areas = block_areas(source)
    for bid in sorted(blocks_raw):
        if bid in areas:
            continue
        if bid.endswith("_sail") or bid == "sail_frame":
            areas[bid] = "Contraptions"
        elif bid.endswith("_seat"):
            areas[bid] = "Contraptions"
        elif "nixie_tube" in bid:
            areas[bid] = "Logistics"
        elif bid.endswith("_valve_handle"):
            areas[bid] = "Fluids"
        elif bid.endswith("_postbox"):
            areas[bid] = "Logistics"
        elif bid.endswith("_toolbox") or bid == "toolbox":
            areas[bid] = "Curiosities"
        else:
            areas[bid] = "Palettes"

    item_area_map = item_areas(source)
    for name in standalone_names:
        if name not in item_area_map:
            item_area_map[name] = guess_item_area(name)

    block_items = blocks_raw & top_models
    item_ids = sorted(set(standalone_names) | block_items)
    items = []
    for iid in item_ids:
        if iid in standalone_names:
            name = standalone_names[iid]
            area = item_area_map.get(iid, guess_item_area(iid))
        else:
            name = block_names[iid]
            area = areas[iid]
        items.append({"id": f"create:{iid}", "name": name, "area": area})

    blocks = [
        {"id": f"create:{bid}", "name": block_names[bid], "area": areas[bid]}
        for bid in sorted(blocks_raw)
    ]

    registries = {
        "block_entities": parse_ids(
            source, "AllBlockEntityTypes.java", [r'\.blockEntity\(\s*"([a-z0-9_]+)"']
        ),
        "entity_types": parse_ids(
            source, "AllEntityTypes.java", [r'(?:register|contraption)\(\s*"([a-z0-9_]+)"']
        ),
        "menu_types": parse_ids(
            source, "AllMenuTypes.java", [r'register\(\s*"([a-z0-9_]+)"']
        ),
        "fluids": parse_ids(
            source, "AllFluids.java",
            [r'(?:virtualFluid|standardFluid|simpleFluid)\(\s*"([a-z0-9_]+)"'],
        ),
        "display_sources": parse_ids(
            source, "AllDisplaySources.java",
            [r'(?:displaySource|simple)\(\s*"([a-z0-9_]+)"'],
        ),
        "display_targets": parse_ids(
            source, "AllDisplayTargets.java",
            [r'(?:displayTarget|simple)\(\s*"([a-z0-9_]+)"'],
        ),
    }

    recipe_text = (source / "src/main/java/com/simibubi/create/AllRecipeTypes.java").read_text(encoding="utf-8")
    recipe_consts = re.findall(r"^\t([A-Z][A-Z0-9_]+)\(", recipe_text, re.M)
    registries["recipe_types"] = [f"create:{c.lower()}" for c in recipe_consts]

    head = git_head(source)
    meta = {
        "mod": "Create",
        "version": "6.0.10",
        "minecraft": "1.21.1",
        "source_tag": CREATE_TAG,
        "source_commit": CREATE_COMMIT,
        "source_head_seen": head,
        "jar": jar.name,
        "generated_by": "tools/inventory.py",
    }
    counts = {
        "blocks": len(blocks),
        "items": len(items),
        **{k: len(v) for k, v in registries.items()},
    }
    data = {
        "meta": meta,
        "counts": counts,
        "areas": {
            area: {
                "blocks": sum(1 for b in blocks if b["area"] == area),
                "items": sum(1 for i in items if i["area"] == area),
            }
            for area in ORDER
            if any(b["area"] == area for b in blocks) or any(i["area"] == area for i in items)
        },
        "blocks": blocks,
        "items": items,
        **{k: [{"id": i} for i in v] for k, v in registries.items()},
    }

    out.mkdir(parents=True, exist_ok=True)
    (out / "registries.json").write_text(json.dumps(data, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")

    checklist = out / "CHECKLIST.md"
    checked: set[str] = set()
    if checklist.exists():
        checked = {f"{k}:{i}" for k, i in CHECKED_RE.findall(checklist.read_text(encoding="utf-8"))}

    def box(kind: str, ident: str) -> str:
        mark = "x" if f"{kind}:{ident}" in checked else " "
        return f"- [{mark}] `{kind}:{ident}`"

    lines = [
        "# Checklist de couverture — Create 6.0.10",
        "",
        f"Source : Create `{CREATE_TAG}` (`{CREATE_COMMIT[:12]}`).",
        "Générée par `tools/inventory.py`. Ne cocher un élément qu'après un test en jeu.",
        "",
        "## Résumé",
        "",
        "| Type | Nombre |",
        "|---|---:|",
    ]
    for kind, n in counts.items():
        lines.append(f"| {kind} | {n} |")

    def grouped_area_block(kind_label: str, kind_key: str, entries: list[dict]) -> None:
        lines.append("")
        lines.append(f"## {kind_label} ({len(entries)})")
        by_area: dict[str, list[dict]] = defaultdict(list)
        for e in entries:
            by_area[e["area"]].append(e)
        for area in ORDER + sorted(set(by_area) - set(ORDER)):
            group = by_area.get(area)
            if not group:
                continue
            lines.append("")
            lines.append(f"### {area} ({len(group)})")
            for e in sorted(group, key=lambda x: x["id"]):
                lines.append(f"{box(kind_key, e['id'])} — {e['name']}")

    grouped_area_block("Blocs", "block", blocks)
    grouped_area_block("Objets", "item", items)

    other_labels = [
        ("block_entities", "Block entities", "block_entity"),
        ("entity_types", "Entités", "entity_type"),
        ("menu_types", "Menus", "menu_type"),
        ("recipe_types", "Types de recettes", "recipe_type"),
        ("fluids", "Fluides", "fluid"),
        ("display_sources", "Sources d'affichage", "display_source"),
        ("display_targets", "Cibles d'affichage", "display_target"),
    ]
    for key, label, kind_key in other_labels:
        entries = registries[key]
        lines.append("")
        lines.append(f"## {label} ({len(entries)})")
        lines.append("")
        for ident in entries:
            lines.append(box(kind_key, ident))

    checklist.write_text("\n".join(lines) + "\n", encoding="utf-8")

    summary = [
        "# Résumé de l'inventaire",
        "",
        f"Create `{CREATE_TAG}` — commit `{CREATE_COMMIT[:12]}`.",
        "",
        "| Type | Nombre |",
        "|---|---:|",
    ]
    for kind, n in counts.items():
        summary.append(f"| {kind} | {n} |")
    summary += ["", "| Zone | Blocs | Objets |", "|---|---:|---:|"]
    for area, row in data["areas"].items():
        summary.append(f"| {area} | {row['blocks']} | {row['items']} |")
    (out / "SUMMARY.md").write_text("\n".join(summary) + "\n", encoding="utf-8")
    return data


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--source", type=Path, default=DEFAULT_SOURCE, help="checkout de la source Create")
    ap.add_argument("--jar", type=Path, default=DEFAULT_JAR, help="JAR officiel Create 6.0.10")
    ap.add_argument("--out", type=Path, default=DEFAULT_OUT, help="dossier de sortie")
    args = ap.parse_args()
    if not args.source.is_dir():
        raise SystemExit(f"Source introuvable : {args.source}")
    if not args.jar.is_file():
        raise SystemExit(f"JAR introuvable : {args.jar}")
    data = build(args.source, args.jar, args.out)
    head = data["meta"]["source_head_seen"]
    if head and head != CREATE_COMMIT:
        print(f"ATTENTION : HEAD source {head} != commit attendu {CREATE_COMMIT}")
    print(f"Inventaire écrit dans {args.out.relative_to(ROOT) if args.out.is_relative_to(ROOT) else args.out}")
    for kind, n in data["counts"].items():
        print(f"  {kind:18} {n}")


if __name__ == "__main__":
    main()
