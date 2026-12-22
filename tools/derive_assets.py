#!/usr/bin/env python3
"""Dérive les petits fichiers d'assets que le JAR 1.21.1 ne fournit pas pour Horizon 26.3.

Create 6.0.10 est sorti pour Minecraft 1.21.1 : ses modèles sont dans
`assets/create/models/item/<id>.json`. Horizon 26.3 attend une définition d'objet dans
`assets/create/items/<id>.json` qui pointe vers ce modèle. Ce script lit les blocs et
objets déclarés dans `mod/data/create/horizon/` et écrit ces définitions dans
`mod/assets/create/items/`. Aucun fichier d'art de Create n'est copié.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import shutil
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT_MOD = ROOT / "mod"
DEFAULT_JAR = ROOT / "target" / "upstream" / "create-1.21.1-6.0.10.jar"
EXPECTED_SHA512 = "11cc8fc049d2f67f6548c7abfada6b82a3adb5c7ca410a742de04bbca76e03862c518721b88d806f6e6d768a4d68531fdb903a85859b25d1484d550cc7bafd4b"


def sha512(path: Path) -> str:
    h = hashlib.sha512()
    with path.open("rb") as f:
        for block in iter(lambda: f.read(1 << 20), b""):
            h.update(block)
    return h.hexdigest()


def declared_ids(mod: Path, kind: str) -> list[str]:
    out: list[str] = []
    folder = mod / "data" / "create" / "horizon" / kind
    if not folder.is_dir():
        return out
    for path in sorted(folder.glob("*.json")):
        data = json.loads(path.read_text(encoding="utf-8"))
        if kind == "block" and data.get("item", True) is False:
            continue
        out.append(path.stem)
    return out


def main() -> None:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--mod", type=Path, default=DEFAULT_MOD)
    ap.add_argument("--jar", type=Path, default=DEFAULT_JAR)
    ap.add_argument("--out", type=Path, default=None)
    args = ap.parse_args()

    if not args.jar.is_file():
        raise SystemExit(f"JAR introuvable : {args.jar}")
    digest = sha512(args.jar)
    if digest != EXPECTED_SHA512:
        raise SystemExit(
            f"SHA-512 inattendu pour {args.jar} : {digest} (attendu {EXPECTED_SHA512})"
        )

    out_dir = args.out or (args.mod / "assets" / "create" / "items")
    ids = sorted(set(declared_ids(args.mod, "block") + declared_ids(args.mod, "item")))
    if not ids:
        raise SystemExit("Aucun bloc ou objet déclaré dans mod/data/create/horizon/")

    with zipfile.ZipFile(args.jar) as z:
        entries = set(z.namelist())
        missing = [
            i for i in ids
            if f"assets/create/models/item/{i}.json" not in entries
        ]
        if missing:
            raise SystemExit(
                "Modèle d'objet absent du JAR pour : " + ", ".join(missing)
            )

    if out_dir.exists():
        shutil.rmtree(out_dir)
    out_dir.mkdir(parents=True)
    for ident in ids:
        definition = {
            "model": {
                "type": "minecraft:model",
                "model": f"create:item/{ident}",
            }
        }
        (out_dir / f"{ident}.json").write_text(
            json.dumps(definition, indent=2) + "\n", encoding="utf-8"
        )
    print(f"{len(ids)} définition(s) d'objet écrite(s) dans {out_dir.relative_to(ROOT)}")


if __name__ == "__main__":
    main()
