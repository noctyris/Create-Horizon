"""Crushed Raw Osmium and the other compat crushed ores (module `crushed_osmium`; declarations only).

Create `mc1.21.1/dev` at 4148fd8: `AllItems.compatCrushedOre(CommonMetal)` registers
`create:crushed_raw_<metal>` as a `TagDependentIngredientItem` for osmium, platinum, silver, tin,
lead, quicksilver, aluminum (Create's "bauxite"), uranium and nickel, tagged
`create:crushed_raw_materials`. `shouldHide()` is true while the metal's `c:ores/<metal>` tag has no
member, and Create's creative tab then leaves the item out. Nothing in this package gives such a
tag a member, so these items are declared but left out of the creative tab (they are still in
`/give` and in recipes), which is what Create shows without a mod that adds the metal.

The recipes in Create's datagen:
- `crushing/<metal>_ore`, `raw_<metal>` and `raw_<metal>_block` are guarded by
  `neoforge:not(tag_empty(<tag>))`. Horizon 11cd443's recipe loader checks load conditions with
  `allows_file`, which has no item facts, so `neoforge:tag_empty` stays unknown and every guarded file logs
  `unknown load conditions [neoforge:tag_empty]` at ERROR and is left out. This package gives no metal's
  `c:` tag a member, so the recipes would never load here anyway: they are left out instead of shipped as
  files that only log errors. They can come back once the loader answers tag conditions for recipes.
- `splashing/<mod>/crushed_raw_<metal>`, `smelting/` and `blasting/` `*_compat_<mod>` are guarded by
  `neoforge:mod_loaded` and give another mod's nuggets and ingots, which don't exist here: left out.
"""

# `CommonMetal`: the lowercase name used in the item id and in the `c:` tags.
METALS = ("osmium", "platinum", "silver", "tin", "lead", "quicksilver", "aluminum", "uranium",
          "nickel")


ITEMS = {f"crushed_raw_{metal}": {"template": "minecraft:iron_ingot", "max_stack_size": 64}
         for metal in METALS}

NAMES = {f"item.create.crushed_raw_{metal}": f"Crushed Raw {metal.capitalize()}"
         for metal in METALS}

# No RECIPES: compatibility crushing recipes stay out while Horizon's recipe loader cannot evaluate
# their `neoforge:tag_empty` guard (see the module docstring).

TAGS = {"create:item/crushed_raw_materials": [f"create:crushed_raw_{metal}" for metal in METALS]}
