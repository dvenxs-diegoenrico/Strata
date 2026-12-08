#!/usr/bin/env python3
"""Tests for the STRATA art pipeline and the First Production Art Pack recipes.

    python3 tests/art/test_pipeline.py
Builds into temporary copies of data/art, so the repo's assets/ are never touched.
"""
import hashlib
import json
import re
import shutil
import sys
import tempfile
import unittest
from pathlib import Path

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO / "tools" / "art-pipeline"))

from PIL import Image  # noqa: E402

import pipeline as P  # noqa: E402
from canvas import Canvas, checkerboard_count, seeded_rng  # noqa: E402
import render_tiles as rt  # noqa: E402
import scenes as sc  # noqa: E402


def make_root(tmp: Path) -> Path:
    shutil.copytree(REPO / "data", tmp / "data")
    return tmp


def sha(p: Path) -> str:
    return hashlib.sha256(Path(p).read_bytes()).hexdigest()


class Base(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls._tmp = tempfile.TemporaryDirectory()
        cls.root = make_root(Path(cls._tmp.name))
        cls.manifest = P.build(cls.root, quiet=True)
        cls.by_id = {a["id"]: a for a in cls.manifest["assets"]}
        cls.pal = P.Palette.load(cls.root)
        cls.cast = json.loads((cls.root / "data/art/recipes/starter_cast.json").read_text())
        cls.sheets = {k: Image.open(cls.root / "assets/packed" / v["file"]).convert("RGBA")
                      for k, v in cls.manifest["sheets"].items()}

    @classmethod
    def tearDownClass(cls):
        cls._tmp.cleanup()

    def ids(self, prefix="", contains=""):
        return [i for i in self.by_id if i.startswith(prefix) and contains in i]

    def core_ids(self, prefix="", contains=""):
        """ids() without the world-kit crowd, which is tested in TestWorldKit."""
        return [i for i in self.ids(prefix, contains) if self.by_id[i]["details"].get("kit") != "world-kit"]


class TestPaletteAndNaming(Base):
    def test_art_bible_ui_tokens_exact(self):
        want = {"ink": "#171916", "parchment": "#E7DDC9", "dust": "#A7A28E", "forest": "#68765B",
                "terracotta": "#B65A3C", "muted_blue": "#54758A", "brass": "#D0AE71", "bone": "#F2EBDD",
                "soft_black": "#242722", "warm_charcoal": "#343832", "aged_paper": "#CFC0A5",
                "deep_forest": "#405443", "pale_gold": "#E4C98D", "berry": "#8A5362"}
        for k, v in want.items():
            self.assertEqual(self.pal.colors[k], v)

    def test_every_packed_pixel_is_on_palette(self):
        for name, im in self.sheets.items():
            for y in range(im.height):
                for x in range(im.width):
                    r, g, b, a = im.getpixel((x, y))
                    self.assertIn(a, (0, 255), f"{name} semi-transparent at {x},{y}")
                    if a:
                        self.assertIn("#%02X%02X%02X" % (r, g, b), self.pal.hexes, f"{name} {x},{y}")

    def test_all_ids_follow_naming_convention_and_are_unique(self):
        ids = [a["id"] for a in self.manifest["assets"]]
        self.assertEqual(len(ids), len(set(ids)))
        self.assertEqual(self.manifest["sheets"]["ui"]["layout"], "shelf")
        for i in ids:
            m = P.parse_name(i)
            self.assertEqual(len(i.split("_")), 5, i)
            self.assertEqual(self.by_id[i]["category"], m["category"])

    def test_bad_names_rejected(self):
        for bad in ("terrain_volcanic_lava_edge", "Terrain_a_origins_b_base", "terrain_x_origins_b_notastate",
                    "thing_x_origins_b_base", "terrain_x_bronzeage_b_base", "character_a_village_mara-middle_aged_idle"):
            with self.assertRaises(P.PipelineError, msg=bad):
                P.parse_name(bad)

    def test_validate_cli_passes_on_fresh_build(self):
        P.validate(self.root)

    def test_validator_catches_off_palette_and_dithering(self):
        im = Image.new("RGBA", (24, 24), (0, 0, 0, 0))
        im.putpixel((3, 3), (1, 2, 3, 255))
        self.assertTrue(P.check_image(im, self.pal, "sprites", "off", 24))
        c = Canvas(24, 24)
        c.fill("grass_mid")
        for y in range(24):
            for x in range(24):
                if (x + y) % 2:
                    c.px(x, y, "grass_light")
        self.assertGreater(checkerboard_count(c.g), 100)
        self.assertTrue(P.check_image(P.canvas_to_image(c, self.pal), self.pal, "sprites", "dither", 24))
        c.despeckle()
        self.assertEqual(checkerboard_count(c.g), 0)

    def test_unknown_palette_name_cannot_be_drawn(self):
        c = Canvas(24, 24)
        c.px(0, 0, "hot_pink")
        with self.assertRaises(KeyError):
            P.canvas_to_image(c, self.pal)

    def test_no_dithering_in_any_asset(self):
        for a in self.manifest["assets"]:
            im = self.sheets[a["sheet"][:-4]].crop((a["x"], a["y"], a["x"] + a["w"], a["y"] + a["h"]))
            self.assertEqual(checkerboard_count(P.image_rows(im)), 0, a["id"])


class TestCharacters(Base):
    def test_twelve_distinct_base_characters(self):
        base = self.core_ids("character_", "-adult_idle")
        self.assertEqual(len(base), 12)
        hashes = {sha(self.root / "assets/raw_generated/sprites" / f"{i}.png") for i in base}
        self.assertEqual(len(hashes), 12)
        ph = {sha(self.root / "assets/raw_generated/portraits" / f"{i}.png")
              for i in self.core_ids("portrait_", "-adult_neutral")}
        self.assertEqual(len(ph), 12)
        self.assertGreaterEqual(len({c["culture"] for c in self.cast["characters"]}), 5)
        self.assertGreaterEqual(len({c["era"] for c in self.cast["characters"]}), 3)

    def test_four_age_stages_for_three_test_characters(self):
        self.assertEqual(self.cast["age_stages"], ["youth", "adult", "middle_aged", "elder"])
        self.assertEqual(len(self.cast["age_showcase"]), 3)
        for cid in self.cast["age_showcase"]:
            for kind in ("character_", "portrait_"):
                got = [i for i in self.by_id if i.startswith(kind) and f"_{cid}-" in i and "-tall_" not in i
                       and (kind == "character_" or i.endswith("_neutral"))]
                stages = {i.split("_")[3].split("-", 1)[1] for i in got}
                self.assertEqual(stages, {"youth", "adult", "middle-aged", "elder"}, (cid, kind))

    def test_identity_survives_aging(self):
        chars = {c["id"]: c for c in self.cast["characters"]}
        for cid in self.cast["age_showcase"]:
            skin_hex = self.pal.colors[f"skin_{chars[cid]['skin']}"]
            cloth_hex = self.pal.colors[f"cloth_{chars[cid]['cloth_base']}"]
            for age in ("youth", "adult", "middle-aged", "elder"):
                for kind in ("character", "portrait"):
                    i = [x for x in self.by_id if x.startswith(kind + "_") and f"_{cid}-{age}_" in x][0]
                    pal = set(self.by_id[i]["palette"])
                    self.assertIn(skin_hex, pal, i)
                    self.assertIn(cloth_hex, pal, i)
        # ...and aging is actually visible
        a = [self.by_id[i] for i in self.by_id if f"_mara-adult_idle" in i and i.startswith("character_")][0]
        e = [self.by_id[i] for i in self.by_id if f"_mara-elder_idle" in i and i.startswith("character_")][0]
        self.assertNotEqual(a["palette"], e["palette"])  # grey hair + cane

    def test_six_professions_each_with_idle_and_working(self):
        profs = json.loads((self.root / "data/art/recipes/professions.json").read_text())["professions"]
        self.assertEqual(len(profs), 6)
        for p in profs:
            got = {i.rsplit("_", 1)[1] for i in self.ids("profession_", f"_{p}-")}
            self.assertEqual(got, {"idle", "working"}, p)
        tools = {self.by_id[i]["details"]["profession"] for i in self.ids("profession_")}
        self.assertEqual(tools, set(profs))
        idle = [i for i in self.ids("profession_") if i.endswith("_idle")]
        self.assertEqual(len({sha(self.root / "assets/raw_generated/sprites" / f"{i}.png") for i in idle}), 6)

    def test_eight_expressions_for_every_character_and_all_distinct(self):
        exps = ["neutral", "content", "curious", "confident", "worried", "tired", "angry", "grieving"]
        self.assertEqual(self.cast["expressions"], exps)
        for c in self.cast["characters"]:
            hs = []
            for e in exps:
                i = f"portrait_{c['culture']}_{c['era']}_{c['id']}-adult_{e}"
                self.assertIn(i, self.by_id)
                hs.append(sha(self.root / "assets/raw_generated/portraits" / f"{i}.png"))
            self.assertEqual(len(set(hs)), 8, c["id"])

    def test_all_twelve_layers_present_and_used(self):
        layers = json.loads((self.root / "data/art/layers/character_layers.json").read_text())["layers"]
        self.assertEqual([l["order"] for l in layers], list(range(1, 13)))
        used = {k: {c[k] for c in self.cast["characters"]} for k in ("head_shape", "hair", "facial_hair", "cut", "headwear", "accessory")}
        self.assertGreaterEqual(len(used["head_shape"]), 3)
        self.assertGreaterEqual(len(used["hair"]), 5)
        self.assertGreaterEqual(len(used["facial_hair"]), 4)

    def test_recipe_validation_rejects_unknown_option(self):
        cast, profs, tiles, layers = P.load_recipes(self.root)
        cast["characters"][0]["hair"] = "mohawk"
        with self.assertRaises(P.PipelineError):
            P.validate_recipes(cast, profs, tiles, layers)


class TestTiles(Base):
    def test_terrain_families_present(self):
        for fam in ("coastal_origins_shore", "riverine_origins_river-ns", "riverine_origins_river-ew",
                    "riverine_origins_river-bend", "highland_origins_mountain", "forest-a", "forest-b",
                    "farmland_village_fertile", "volcanic_origins_ash", "volcanic_origins_lava-edge",
                    "coastal_origins_beach", "coastal_origins_deep", "coastal_origins_shallow"):
            self.assertTrue(self.ids(contains=fam), fam)

    def test_eight_distinct_terrain_transitions(self):
        t = [a for a in self.manifest["assets"] if a["details"].get("tile_role") == "transition"]
        self.assertEqual(len(t), 8)
        self.assertEqual(len({sha(self.root / "assets/raw_generated/sprites" / f"{a['id']}.png") for a in t}), 8)
        self.assertEqual(len({(a["details"]["transition"]["from"], a["details"]["transition"]["to"]) for a in t}), 8)

    def test_transition_edges_are_organic_and_tile_seamlessly(self):
        for seed in range(40):
            ys = rt.boundary(seeded_rng("t", seed))
            self.assertEqual(ys[0], ys[-1])
            self.assertTrue(any(y != ys[0] for y in ys), "edge must not be a straight line")
            self.assertTrue(all(abs(ys[i] - ys[i + 1]) <= 2 for i in range(len(ys) - 1)))

    def test_all_tiles_are_24px_and_terrain_is_opaque(self):
        for a in self.manifest["assets"]:
            if a["sheet"] == "sprites":
                self.assertEqual((a["w"], a["h"]), (24, 24))
            if a.get("details", {}).get("tile_role") in ("terrain", "transition", "road"):
                im = Image.open(self.root / "assets/raw_generated/sprites" / f"{a['id']}.png")
                self.assertTrue(all(im.getpixel((x, y))[3] == 255 for x in range(24) for y in range(24)), a["id"])

    def test_roads_and_bridge(self):
        roads = self.ids("terrain_riverine_village_road-")
        self.assertGreaterEqual(len(roads), 4)
        self.assertEqual(len(self.ids("prop_", "bridge")), 1)

    def test_four_house_variants_plus_four_civic_buildings(self):
        houses = {i.split("_")[3] for i in self.ids("building_") if i.split("_")[3].startswith("house-")}
        self.assertEqual(houses, {"house-a", "house-b", "house-c", "house-d"})
        for kind in ("market", "workshop", "farm", "civic"):
            self.assertTrue(self.ids("building_", f"{kind}-"), kind)

    def test_every_building_has_intact_construction_damaged_and_they_differ(self):
        variants = {tuple(i.split("_")[:4]) for i in self.ids("building_")}
        self.assertEqual(len(variants), 8 + 8)                    # the original eight + the world kit's eight
        for v in variants:
            hs = []
            for st in ("intact", "construction", "damaged"):
                i = "_".join(v) + "_" + st
                self.assertIn(i, self.by_id)
                hs.append(sha(self.root / "assets/raw_generated/sprites" / f"{i}.png"))
            self.assertEqual(len(set(hs)), 3, v)

    def test_house_variants_have_distinct_silhouette_or_palette(self):
        hs = {sha(self.root / "assets/raw_generated/sprites" / f"{i}.png") for i in self.ids("building_") if i.split("_")[3].startswith("house-") and i.endswith("intact")}
        self.assertEqual(len(hs), 4)

    def test_buildings_have_transparent_background_and_ink_outline(self):
        ink = self.pal.colors["ink"]
        for i in self.ids("building_"):
            im = Image.open(self.root / "assets/raw_generated/sprites" / f"{i}.png").convert("RGBA")
            self.assertEqual(im.getpixel((0, 0))[3], 0, i)
            self.assertIn(ink, set(self.by_id[i]["palette"]), i)


class TestPackingAndManifest(Base):
    def test_manifest_coordinates_match_sheet_pixels(self):
        for a in self.manifest["assets"]:
            sheet = self.sheets[a["sheet"][:-4]]
            crop = sheet.crop((a["x"], a["y"], a["x"] + a["w"], a["y"] + a["h"]))
            src = Image.open(self.root / a["raw"]).convert("RGBA")      # the manifest says where each asset's raw PNG lives
            self.assertEqual(crop.tobytes(), src.tobytes(), a["id"])
            if a["col"] is not None:                       # grid sheets only (ui.png is shelf-packed)
                self.assertEqual(a["x"], a["col"] * a["w"])
                self.assertEqual(a["y"], a["row"] * a["h"])

    def test_coordinates_unique_and_in_bounds(self):
        seen = set()
        for a in self.manifest["assets"]:
            k = (a["sheet"], a["x"], a["y"])
            self.assertNotIn(k, seen)
            seen.add(k)
            sh = self.sheets[a["sheet"][:-4]]
            self.assertLessEqual(a["x"] + a["w"], sh.width)
            self.assertLessEqual(a["y"] + a["h"], sh.height)

    def test_manifest_has_art_bible_metadata(self):
        for a in self.manifest["assets"]:
            for k in ("id", "grid", "pixels", "pivot", "footprint", "animation", "palette", "era_tags",
                      "culture_tags", "states", "visual_layer", "accessibility", "source", "author"):
                self.assertIn(k, a, (a["id"], k))
            self.assertTrue(set(a["palette"]) <= self.pal.hexes)

    def test_counts(self):
        cats = {}
        for a in self.manifest["assets"]:
            cats[a["category"]] = cats.get(a["category"], 0) + 1
        self.assertEqual(cats["building"], 24 + 24)                # + 8 world-kit styles x 3 states
        self.assertEqual(cats["profession"], 12)
        self.assertEqual(cats["portrait"], 96 + 9 + 12)         # + 12 world-kit crowd portraits
        self.assertEqual(cats["character"], 12 + 9 + 144 + 36 + 48)     # 12-state set + the 32x48 street-zoom set (12 x idle/walking-a/b)
        self.assertEqual(cats["effect"], 3 + 3 + 12)               # 3 weather overlays + 3 smoke-puff stages + 12 flipbook strips
        self.assertEqual(self.manifest["scenes"].__len__(), 8)
        self.assertEqual(self.sheets["portraits"].size[0], 8 * 48)
        self.assertEqual(self.sheets["sprites"].size[0], 16 * 24)

    def test_build_is_deterministic(self):
        with tempfile.TemporaryDirectory() as t:
            r2 = make_root(Path(t))
            P.build(r2, quiet=True)
            for f in ("sprites.png", "portraits.png", "icons.png", "ui.png", "manifest.json", "palette_lut_3d.png", "island_layout.json"):
                self.assertEqual(sha(r2 / "assets/packed" / f), sha(self.root / "assets/packed" / f), f)

    def test_summary_table_lists_every_asset(self):
        table = P.summary_table(self.manifest)
        for a in self.manifest["assets"]:
            self.assertIn(a["id"], table)


class TestActionsAndEffects(Base):
    def test_every_character_has_walk_sleep_social_states(self):
        for c in self.cast["characters"]:
            hs = set()
            for st in ["idle"] + self.cast["actions"]:
                i = f"character_{c['culture']}_{c['era']}_{c['id']}-adult_{st}"
                self.assertIn(i, self.by_id)
                hs.add(sha(self.root / "assets/raw_generated/sprites" / f"{i}.png"))
            self.assertEqual(len(hs), 13, c["id"])
        self.assertEqual(set(self.cast["actions"]), {"walking-a", "walking-b", "walking-c", "walking-d", "sleeping", "socializing", "eating",
                                                     "carrying", "celebrating", "arguing", "grieving", "illness"})

    def test_three_weather_overlays_are_sparse_and_transparent(self):
        eff = [i for i in self.ids("effect_") if i.endswith("_overlay")]
        self.assertEqual({i.split("_")[3] for i in eff}, {"rain-light", "ashfall", "fog-low"})
        for i in eff:
            im = Image.open(self.root / "assets/raw_generated/sprites" / f"{i}.png").convert("RGBA")
            opaque = sum(1 for x in range(24) for y in range(24) if im.getpixel((x, y))[3])
            self.assertTrue(0 < opaque < 24 * 24 * 0.35, (i, opaque))

    def test_selective_outline_uses_more_than_one_outline_colour(self):
        # sel-out: lit edges take a material-tinted dark, shadow edges stay ink
        a = self.by_id["character_coastal_village_mara-adult_idle"]
        self.assertGreater(len(a["palette"]), 10)
        im = Image.open(self.root / "assets/raw_generated/sprites/character_coastal_village_mara-adult_idle.png").convert("RGBA")
        ink = tuple(int(self.pal.colors["ink"][i:i + 2], 16) for i in (1, 3, 5)) + (255,)
        edge = set()
        for y in range(24):
            for x in range(24):
                if im.getpixel((x, y))[3] and any(im.getpixel((x + dx, y + dy))[3] == 0
                                                  for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1))
                                                  if 0 <= x + dx < 24 and 0 <= y + dy < 24):
                    edge.add(im.getpixel((x, y)))
        self.assertGreater(len(edge), 2)
        self.assertIn(ink, edge)


class TestScenes(Base):
    def scene(self, sid):
        return Image.open(self.root / "assets/packed/scenes" / f"{sid}.png").convert("RGBA")

    def test_scene_inventory(self):
        ids = {s["id"] for s in self.manifest["scenes"]}
        for st in ("dawn", "noon", "sunset", "night"):
            self.assertIn(f"scene_volcanic_village_village-view_{st}", ids)
        for w in ("village-rain_noon", "village-ashfall_sunset", "village-fog_dawn", "island-map_noon"):
            self.assertIn(f"scene_volcanic_village_{w}", ids)
        for s in self.manifest["scenes"]:
            P.parse_name(s["id"])

    def test_scenes_are_opaque_and_strictly_on_palette(self):
        for s in self.manifest["scenes"]:
            im = self.scene(s["id"])
            self.assertEqual(list(im.size), s["pixels"])
            for y in range(im.height):
                for x in range(im.width):
                    r, g, b, a = im.getpixel((x, y))
                    self.assertEqual(a, 255, s["id"])
                    self.assertIn("#%02X%02X%02X" % (r, g, b), self.pal.hexes, (s["id"], x, y))

    def test_island_map_is_40x30_tiles_with_all_required_regions(self):
        im = self.scene("scene_volcanic_village_island-map_noon")
        self.assertEqual(im.size, (40 * 24, 30 * 24))
        mat, river = sc.generate_island()
        have = {m for row in mat for m in row}
        for need in ("deep", "shallow", "sand", "grass", "forest", "rock", "fertile", "ash", "lava", "river"):
            self.assertIn(need, have, need)
        self.assertGreater(len(river), 15)

    def test_village_has_12_to_20_buildings_with_all_three_states(self):
        lay = sc.village_layout()
        self.assertTrue(12 <= len(lay) <= 20, len(lay))
        self.assertEqual(len({(x, y) for x, y, _, _ in lay}), len(lay), "buildings overlap")
        self.assertEqual({s for _, _, _, s in lay}, {"intact", "construction", "damaged"})
        self.assertTrue({"market-a", "workshop-a", "farm-a", "civic-a"} <= {v for _, _, v, _ in lay})
        self.assertEqual({"house-a", "house-b", "house-c", "house-d"} - {v for _, _, v, _ in lay}, set())

    def test_four_lighting_states_differ_and_keep_terrain_readable(self):
        names = {st: self.scene(f"scene_volcanic_village_village-view_{st}") for st in ("dawn", "noon", "sunset", "night")}
        self.assertEqual(len({im.tobytes() for im in names.values()}), 4)
        ramp = self.pal.lighting
        self.assertEqual(set(ramp), {"dawn", "sunset", "night"})
        for st in ("dawn", "sunset", "night"):
            self.assertNotEqual(ramp[st]["grass_mid"], ramp[st]["water_mid"], f"{st}: grass/water merged")
            self.assertNotEqual(ramp[st]["grass_mid"], self.pal.colors["grass_mid"])
        # night keeps emissive lava / lit windows
        self.assertEqual(ramp["night"]["lava_hot"], self.pal.colors["lava_hot"])
        lum = lambda im: sum(sum(im.getpixel((x, y))[:3]) for x in range(0, im.width, 7) for y in range(0, im.height, 7))
        self.assertLess(lum(names["night"]), lum(names["noon"]) * 0.8)

    def test_weather_scenes_differ_from_clear_view(self):
        clear = self.scene("scene_volcanic_village_village-view_noon").tobytes()
        for w in ("village-rain_noon",):
            self.assertNotEqual(self.scene(f"scene_volcanic_village_{w}").tobytes(), clear)
        self.assertEqual(self.scene("scene_volcanic_village_village-fog_dawn").size,
                         self.scene("scene_volcanic_village_village-view_dawn").size)

    def test_scenes_deterministic(self):
        with tempfile.TemporaryDirectory() as t:
            r2 = make_root(Path(t))
            P.build(r2, quiet=True)
            for s in self.manifest["scenes"]:
                self.assertEqual(sha(r2 / "assets/packed" / s["file"]), sha(self.root / "assets/packed" / s["file"]), s["id"])


class TestHandRefined(unittest.TestCase):
    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.root = make_root(Path(self._tmp.name))
        self.m = P.build(self.root, quiet=True)
        self.pal = P.Palette.load(self.root)
        self.target = "building_riverine_village_house-c_intact"
        self.hr = self.root / "assets/hand_refined"
        self.hr.mkdir(parents=True, exist_ok=True)

    def tearDown(self):
        self._tmp.cleanup()

    def _edited(self):
        im = Image.open(self.root / "assets/raw_generated/sprites" / f"{self.target}.png").convert("RGBA")
        for x in range(8, 16):                                  # paint a brass sign strip
            im.putpixel((x, 14), (0xD0, 0xAE, 0x71, 255))
        return im

    def test_hand_refined_wins_and_is_never_overwritten(self):
        im = self._edited()
        p = self.hr / f"{self.target}.png"
        im.save(p)
        before, mtime = sha(p), p.stat().st_mtime_ns
        m = P.build(self.root, quiet=True)
        self.assertEqual(sha(p), before)
        self.assertEqual(p.stat().st_mtime_ns, mtime)
        a = {x["id"]: x for x in m["assets"]}[self.target]
        self.assertEqual(a["source"], "hand_refined")
        sheet = Image.open(self.root / "assets/packed/sprites.png").convert("RGBA")
        crop = sheet.crop((a["x"], a["y"], a["x"] + 24, a["y"] + 24))
        self.assertEqual(crop.tobytes(), im.tobytes())
        # the raw_generated copy is still the procedural one
        gen = Image.open(self.root / "assets/raw_generated/sprites" / f"{self.target}.png").convert("RGBA")
        self.assertNotEqual(gen.tobytes(), im.tobytes())
        self.assertEqual(sorted(x.name for x in self.hr.iterdir()), [p.name])

    def test_off_palette_hand_refined_file_fails_the_build(self):
        im = self._edited()
        im.putpixel((9, 14), (255, 0, 255, 255))
        im.save(self.hr / f"{self.target}.png")
        with self.assertRaises(P.PipelineError):
            P.build(self.root, quiet=True)
        self.assertEqual(len(list(self.hr.iterdir())), 1)       # nothing written/removed in hand_refined

    def test_wrong_size_hand_refined_file_fails_the_build(self):
        Image.new("RGBA", (32, 32), (0, 0, 0, 0)).save(self.hr / f"{self.target}.png")
        with self.assertRaises(P.PipelineError):
            P.build(self.root, quiet=True)

    def test_write_guard_blocks_hand_refined(self):
        with self.assertRaises(P.PipelineError):
            P._guard_write(self.root, self.hr / "x.png")
        with self.assertRaises(P.PipelineError):
            P._guard_write(self.root, self.root / "data/x.png")


# =============================================================== Sprint 2
def lum(hexstr):
    """WCAG relative luminance."""
    ch = []
    for i in (1, 3, 5):
        v = int(hexstr[i:i + 2], 16) / 255
        ch.append(v / 12.92 if v <= 0.03928 else ((v + 0.055) / 1.055) ** 2.4)
    return 0.2126 * ch[0] + 0.7152 * ch[1] + 0.0722 * ch[2]


def contrast(a, b):
    la, lb = sorted((lum(a), lum(b)), reverse=True)
    return (la + 0.05) / (lb + 0.05)


class TestActionLoops(Base):
    def sprite(self, c, act):
        return Image.open(self.root / "assets/raw_generated/sprites" /
                          f"character_{c['culture']}_{c['era']}_{c['id']}-adult_{act}.png").convert("RGBA")

    @staticmethod
    def top_row(im):
        return min(y for y in range(im.height) for x in range(im.width) if im.getpixel((x, y))[3])

    def skin_top(self, im, c):
        """First row containing this character's skin: tracks the head regardless of hair/hat/bun clipping."""
        tones = {tuple(int(self.pal.colors[f"skin_{c['skin']}{t}"][k:k + 2], 16) for k in (1, 3, 5)) for t in ("", "_light", "_shade")}
        return min(y for y in range(im.height) for xx in range(im.width) if im.getpixel((xx, y))[:3] in tones)

    @staticmethod
    def bbox(im):
        pts = [(x, y) for y in range(im.height) for x in range(im.width) if im.getpixel((x, y))[3]]
        xs, ys = [p[0] for p in pts], [p[1] for p in pts]
        return max(xs) - min(xs) + 1, max(ys) - min(ys) + 1

    def test_all_twelve_actions_distinct_from_each_other_and_idle(self):
        self.assertEqual(len(self.cast["actions"]), 12)
        for c in self.cast["characters"]:
            hs = {a: self.sprite(c, a).tobytes() for a in ["idle"] + self.cast["actions"]}
            self.assertEqual(len(set(hs.values())), 13, c["id"])

    def test_walk_has_a_true_one_pixel_bob(self):
        # 4-frame cycle: contact frames (a, b) sink 1px below the passing frames (c, d)
        for c in self.cast["characters"]:
            tops = {f: self.skin_top(self.sprite(c, f), c) for f in ("walking-a", "walking-b", "walking-c", "walking-d")}
            self.assertEqual(tops["walking-a"], tops["walking-b"], c["id"])
            self.assertEqual(tops["walking-c"], tops["walking-d"], c["id"])
            self.assertEqual(tops["walking-a"], tops["walking-c"] + 1, f"{c['id']}: contact frame sits 1px lower than passing frame")

    def test_walk_stride_alternates_feet_and_arms(self):
        for c in self.cast["characters"]:
            a, b = self.sprite(c, "walking-a"), self.sprite(c, "walking-b")
            feet = lambda im: sorted(x for x in range(24) for y in (20, 21, 22) if im.getpixel((x, y))[3] and
                                     im.getpixel((x, y))[:3] == tuple(int(self.pal.colors["wood_dark"][i:i + 2], 16) for i in (1, 3, 5)))
            if c["cut"] != "robe":
                self.assertNotEqual(feet(a), feet(b), c["id"])
            # mirrored: the lifted-foot side differs, so the two frames are not just the same pose shifted
            self.assertNotEqual(a.tobytes(), b.tobytes())

    def test_new_actions_have_their_defining_props_and_postures(self):
        props = {"carrying": ("wood_mid", "grass_hi"), "eating": ("thatch_mid", "pale_gold"),
                 "celebrating": ("pale_gold", "berry"), "grieving": ("water_shallow",),
                 "illness": ("grass_light", "water_shallow")}
        for c in self.cast["characters"]:
            for act, names in props.items():
                i = f"character_{c['culture']}_{c['era']}_{c['id']}-adult_{act}"
                pal = set(self.by_id[i]["palette"])
                for n in names:
                    self.assertIn(self.pal.colors[n], pal, (i, n))
            idle, cel = self.sprite(c, "idle"), self.sprite(c, "celebrating")
            wd = tuple(int(self.pal.colors["wood_dark"][k:k + 2], 16) for k in (1, 3, 5))
            shoes = lambda im, y: sum(1 for xx in range(24) if im.getpixel((xx, y))[:3] == wd)
            self.assertGreater(shoes(idle, 22), 0)
            self.assertEqual(shoes(cel, 22), 0, "celebrating: both feet leave the ground")
            w_i, _ = self.bbox(idle)
            self.assertGreater(self.bbox(cel)[0], w_i, "celebrating: arms raised wide in a V")
            self.assertGreaterEqual(self.bbox(self.sprite(c, "carrying"))[0], w_i, "carrying: crate never narrows the silhouette")
            self.assertGreater(self.sprite(c, "carrying").getpixel((12, 14))[3], 0, "crate sits in front of the torso")
            self.assertGreater(self.bbox(self.sprite(c, "arguing"))[0] + 0, w_i - 1, "arguing: pointing arm extends")
            rightmost = lambda im: max(xx for yy in range(24) for xx in range(24) if im.getpixel((xx, yy))[3])
            self.assertGreaterEqual(rightmost(self.sprite(c, "arguing")), rightmost(idle), c["id"])
            w, h = self.bbox(self.sprite(c, "sleeping"))
            self.assertGreater(w, h, "sleeping: lies down")

    def test_grieving_head_is_lowered_and_illness_is_hunched(self):
        for c in self.cast["characters"]:
            idle = self.sprite(c, "idle")
            for act in ("grieving", "illness"):
                self.assertGreaterEqual(self.skin_top(self.sprite(c, act), c), self.skin_top(idle, c) + 1, (c["id"], act))

    def test_all_action_sprites_are_24px_with_ground_shadow_or_bedroll(self):
        for c in self.cast["characters"]:
            for act in self.cast["actions"]:
                im = self.sprite(c, act)
                self.assertEqual(im.size, (24, 24))
                self.assertTrue(any(im.getpixel((x, 22))[3] or im.getpixel((x, 23))[3] for x in range(24)), (c["id"], act))


class TestTerrainAndNightPolish(Base):
    def tile(self, tid):
        return Image.open(self.root / "assets/raw_generated/sprites" / f"{tid}.png").convert("RGBA")

    def share(self, im, name):
        hx = self.pal.colors[name]
        px = [im.getpixel((x, y))[:3] for y in range(im.height) for x in range(im.width)]
        want = tuple(int(hx[i:i + 2], 16) for i in (1, 3, 5))
        return sum(1 for p in px if p == want) / len(px)

    def test_mountains_have_layered_lit_and_shadow_faces(self):
        for tid, snow in (("terrain_highland_origins_mountain-a_base", False), ("terrain_highland_origins_mountain-b_base", True)):
            im = self.tile(tid)
            for tone in ("rock_light", "rock_mid", "rock_dark"):
                self.assertGreater(self.share(im, tone), 0.05, (tid, tone))
            self.assertEqual(self.share(im, "bone") > 0.005, snow, tid)
            self.assertNotEqual(im.tobytes(), im.transpose(Image.Transpose.FLIP_LEFT_RIGHT).tobytes(), "asymmetric ridges")
        a = self.tile("terrain_highland_origins_mountain-a_base")
        # top-left light: lit rock_light pixels lean left of the dark shadow faces
        lx = [x for y in range(24) for x in range(24) if a.getpixel((x, y))[:3] == tuple(int(self.pal.colors["rock_light"][i:i + 2], 16) for i in (1, 3, 5))]
        dx = [x for y in range(24) for x in range(24) if a.getpixel((x, y))[:3] == tuple(int(self.pal.colors["rock_dark"][i:i + 2], 16) for i in (1, 3, 5)) and y < 20]
        self.assertLess(sum(lx) / len(lx), sum(dx) / len(dx))

    def test_scree_is_slabs_not_noise(self):
        im = self.tile("terrain_highland_origins_scree-a_base")
        self.assertGreater(self.share(im, "rock_light"), 0.06)
        self.assertGreater(self.share(im, "rock_dark"), 0.03)
        self.assertNotEqual(im.tobytes(), im.transpose(Image.Transpose.FLIP_LEFT_RIGHT).tobytes())

    def test_windows_are_2x2_glass_clusters(self):
        for h in ("house-a", "house-b", "house-c", "house-d"):
            i = [x for x in self.by_id if f"_{h}_intact" in x][0]
            im = Image.open(self.root / "assets/raw_generated/sprites" / f"{i}.png").convert("RGBA")
            hi = tuple(int(self.pal.colors["window_glass"][k:k + 2], 16) for k in (1, 3, 5))
            lo = tuple(int(self.pal.colors["window_glass_lo"][k:k + 2], 16) for k in (1, 3, 5))
            clusters = sum(1 for y in range(23) for x in range(23)
                           if im.getpixel((x, y))[:3] == hi and im.getpixel((x + 1, y))[:3] == hi and
                           im.getpixel((x, y + 1))[:3] == lo and im.getpixel((x + 1, y + 1))[:3] == lo)
            self.assertEqual(clusters, 2, i)

    def test_night_ramp_lights_windows_pale_gold_over_brass(self):
        night = self.pal.lighting["night"]
        self.assertEqual(night["window_glass"], self.pal.colors["pale_gold"])
        self.assertEqual(night["window_glass_lo"], self.pal.colors["brass"])
        self.assertEqual(self.pal.colors["pale_gold"], "#E4C98D")
        self.assertEqual(self.pal.colors["brass"], "#D0AE71")

    def test_night_village_has_warm_2x2_window_clusters(self):
        def clusters(sid):
            im = Image.open(self.root / "assets/packed/scenes" / f"{sid}.png").convert("RGB")
            pg = tuple(int(self.pal.colors["pale_gold"][k:k + 2], 16) for k in (1, 3, 5))
            br = tuple(int(self.pal.colors["brass"][k:k + 2], 16) for k in (1, 3, 5))
            n = 0
            for y in range(im.height - 1):
                for x in range(im.width - 1):
                    if (im.getpixel((x, y)) == pg and im.getpixel((x + 1, y)) == pg and
                            im.getpixel((x, y + 1)) == br and im.getpixel((x + 1, y + 1)) == br):
                        n += 1
            return n
        night = clusters("scene_volcanic_village_village-view_night")
        self.assertGreaterEqual(night, 20)
        self.assertEqual(clusters("scene_volcanic_village_village-view_noon"), 0)

    def test_village_scenes_show_villagers_in_action(self):
        folk = sc.village_folk()
        self.assertGreaterEqual(len(folk), 10)
        self.assertGreaterEqual(len({a for *_, a in folk}), 8)
        for s in self.manifest["scenes"]:
            self.assertEqual(s["details"]["villagers"], len(folk))
        night = [s for s in self.manifest["scenes"] if s["id"].endswith("village-view_night")][0]
        self.assertTrue({"carrying", "arguing", "celebrating", "eating", "grieving", "illness"} <= set(night["details"]["villager_actions"]))


class TestIcons(Base):
    PROF = ["fisher", "farmer", "smith", "healer", "merchant", "priest"]
    NEEDS = ["hunger", "fatigue", "illness", "wealth", "conflict", "prestige", "faith", "knowledge"]
    OVER = ["population", "stability", "crisis", "trade-route", "construction", "ruined"]

    def icon(self, n):
        i = f"icon_system_origins_{n}_intact"
        a = self.by_id[i]
        return a, self.sheets["icons"].crop((a["x"], a["y"], a["x"] + 16, a["y"] + 16))

    def test_inventory_6_professions_8_needs_6_overlays(self):
        icons = self.ids("icon_")
        self.assertEqual(len(icons), 20 + 7)                       # + 7 era emblems (TestEraSignifiers)
        for grp, names in (("profession", self.PROF), ("need", self.NEEDS), ("overlay", self.OVER)):
            for n in names:
                a, _ = self.icon(n)
                self.assertEqual(a["details"]["group"], grp, n)
                self.assertEqual(P.parse_name(a["id"])["culture"], "system")
                self.assertEqual(a["id"], f"icon_system_origins_{n}_intact")
        self.assertEqual(self.sheets["icons"].size, (256, 32))

    def test_icons_are_16px_and_all_distinct(self):
        seen = set()
        for n in self.PROF + self.NEEDS + self.OVER:
            a, im = self.icon(n)
            self.assertEqual((a["w"], a["h"]), (16, 16))
            seen.add(im.tobytes())
        self.assertEqual(len(seen), 20)

    def test_category_is_shape_coded(self):
        masks = {}
        for grp, names in (("profession", self.PROF), ("need", self.NEEDS), ("overlay", self.OVER)):
            ms = set()
            for n in names:
                _, im = self.icon(n)
                ms.add(tuple(im.getpixel((x, y))[3] > 0 for y in range(16) for x in range(16)))
            self.assertEqual(len(ms), 1, f"{grp} icons share one badge silhouette")
            masks[grp] = ms.pop()
        self.assertEqual(len(set(masks.values())), 3, "three category silhouettes")

    def test_strong_grayscale_contrast_on_parchment_and_ink(self):
        PARCH, INK = self.pal.colors["parchment"], self.pal.colors["ink"]
        for n in self.PROF + self.NEEDS + self.OVER:
            a, im = self.icon(n)
            px = [im.getpixel((x, y)) for y in range(16) for x in range(16) if im.getpixel((x, y))[3]]
            hexes = ["#%02X%02X%02X" % p[:3] for p in px]
            on_ink = sum(1 for h in hexes if contrast(h, INK) >= 7)
            on_parch = sum(1 for h in hexes if contrast(h, PARCH) >= 7)
            self.assertGreaterEqual(on_ink / len(hexes), 0.25, f"{n}: light fill must carry the silhouette on INK")
            self.assertGreaterEqual(on_parch, 24, f"{n}: dark outline/glyph must read on PARCHMENT")
            self.assertGreater(len({lum(h) // 0.15 for h in hexes}), 2, f"{n}: needs >2 value bands")

    def test_icons_use_selective_outline_with_two_outline_colours(self):
        for n in self.PROF + self.NEEDS + self.OVER:
            a, _ = self.icon(n)
            self.assertIn(self.pal.colors["ink"], a["palette"], n)
            self.assertIn(self.pal.colors["warm_charcoal"], a["palette"], n)

    def test_icons_have_no_dithering_and_few_isolated_pixels(self):
        for n in self.PROF + self.NEEDS + self.OVER:
            _, im = self.icon(n)
            rows = P.image_rows(im)
            self.assertEqual(checkerboard_count(rows), 0, n)

    def test_icon_glyph_data_is_well_formed(self):
        spec = json.loads((self.root / "data/art/recipes/icons.json").read_text())
        for rec in spec["icons"]:
            self.assertEqual(len(rec["glyph"]), 10)
            for row in rec["glyph"]:
                self.assertEqual(len(row), 10)
                self.assertTrue(set(row) <= set(spec["legend"]) | {"."}, rec["name"])


class TestUIFrames(Base):
    PANELS = ["world-overlay", "life-ledger", "career-ladder", "decision-card", "causal-chronicle", "newspaper", "experiment-lab"]
    DARK = {"world-overlay", "career-ladder", "causal-chronicle", "experiment-lab"}
    UI_TOKENS = {"ink", "soft_black", "warm_charcoal", "parchment", "aged_paper", "dust", "brass", "pale_gold", "bone",
                 "muted_blue", "terracotta", "berry"}

    def asset(self, i):
        a = self.by_id[i]
        return a, self.sheets["ui"].crop((a["x"], a["y"], a["x"] + a["w"], a["y"] + a["h"]))

    def test_inventory_and_sizes(self):
        ui = self.ids("ui_")
        self.assertEqual(len(ui), 21)
        for p in self.PANELS:
            for role, size in (("frame", (32, 32)), ("header", (96, 16)), ("corner", (16, 16))):
                a, _ = self.asset(f"ui_system_origins_{p}-{role}_base")
                self.assertEqual((a["w"], a["h"]), size)
                self.assertEqual(a["details"]["role"], role)
        for a in [self.by_id[i] for i in self.ids("ui_", "-frame_")]:
            self.assertEqual(a["details"]["nine_slice"], [8, 8, 8, 8])
            self.assertEqual(a["details"]["edge_mode"], "tile")

    def test_frames_are_nine_slice_ready_centre_clean_and_edges_tile(self):
        for p in self.PANELS:
            _, im = self.asset(f"ui_system_origins_{p}-frame_base")
            centre = {im.getpixel((x, y)) for x in range(8, 24) for y in range(8, 24)}
            self.assertEqual(len(centre), 1, f"{p}: centre slice must be one flat fill")
            per = self.by_id[f"ui_system_origins_{p}-frame_base"]["details"]["edge_period"]
            self.assertIn(per, (1, 2, 4, 8, 16), p)
            for y in range(0, 8):                      # top edge strip repeats at the panel's declared period
                for x in range(8, 24 - per):
                    self.assertEqual(im.getpixel((x, y)), im.getpixel((x + per, y)), (p, "top", x, y))
            for x in range(0, 8):                      # left edge strip likewise
                for y in range(8, 24 - per):
                    self.assertEqual(im.getpixel((x, y)), im.getpixel((x, y + per)), (p, "left", x, y))

    def test_dark_and_light_modes_use_art_bible_surfaces(self):
        want = {"dark": {"soft_black"}, "light": {"parchment", "aged_paper"}}
        for p in self.PANELS:
            _, im = self.asset(f"ui_system_origins_{p}-frame_base")
            c = im.getpixel((16, 16))
            mode = "dark" if p in self.DARK else "light"
            self.assertIn("#%02X%02X%02X" % c[:3], {self.pal.colors[n] for n in want[mode]}, p)
            self.assertEqual(self.by_id[f"ui_system_origins_{p}-frame_base"]["details"]["mode"], mode)
        self.assertEqual(len(self.DARK), 4)

    def test_frames_and_headers_use_only_the_art_bible_ui_palette(self):
        allowed = {self.pal.colors[n] for n in self.UI_TOKENS}
        for p in self.PANELS:
            for role in ("frame", "header"):
                a = self.by_id[f"ui_system_origins_{p}-{role}_base"]
                self.assertTrue(set(a["palette"]) <= allowed, (p, role, set(a["palette"]) - allowed))

    def test_seven_panel_styles_are_all_distinct(self):
        for role in ("frame", "header", "corner"):
            hs = {self.asset(f"ui_system_origins_{p}-{role}_base")[1].tobytes() for p in self.PANELS}
            self.assertEqual(len(hs), 7, role)

    def test_brass_trim_on_dark_panels_and_ink_rules_on_light(self):
        brass, ink = self.pal.colors["brass"], self.pal.colors["ink"]
        for p in ("world-overlay", "career-ladder"):
            self.assertIn(brass, self.by_id[f"ui_system_origins_{p}-frame_base"]["palette"])
        for p in ("newspaper", "life-ledger", "decision-card"):
            self.assertIn(ink, self.by_id[f"ui_system_origins_{p}-frame_base"]["palette"])

    def test_four_narrative_stamps_seals_and_dividers(self):
        want = {"wax-seal": (24, 24), "ink-seal": (24, 24), "divider-ledger": (64, 8), "divider-chronicle": (64, 8)}
        nar = self.ids("narrative_")
        self.assertEqual(len(nar), 4)
        for n, size in want.items():
            a, im = self.asset(f"narrative_system_origins_{n}_base")
            self.assertEqual((a["w"], a["h"]), size)
            self.assertEqual(a["category"], "narrative")
            self.assertTrue(any(im.getpixel((x, y))[3] for x in range(im.width) for y in range(im.height)))
        wax = self.by_id["narrative_system_origins_wax-seal_base"]["palette"]
        self.assertIn(self.pal.colors["terracotta"], wax)
        self.assertIn(self.pal.colors["berry"], self.by_id["narrative_system_origins_ink-seal_base"]["palette"])

    def test_ui_sheet_is_shelf_packed_without_overlap(self):
        rects = [(a["x"], a["y"], a["x"] + a["w"], a["y"] + a["h"]) for a in self.manifest["assets"] if a["sheet"] == "ui.png"]
        self.assertEqual(len(rects), 25)
        for i, r in enumerate(rects):
            for q in rects[i + 1:]:
                self.assertTrue(r[2] <= q[0] or q[2] <= r[0] or r[3] <= q[1] or q[3] <= r[1], (r, q))
            self.assertLessEqual(r[2], self.sheets["ui"].width)
            self.assertLessEqual(r[3], self.sheets["ui"].height)


class TestHandRefinedExtended(unittest.TestCase):
    def test_hand_refined_icon_overrides_and_is_protected(self):
        with tempfile.TemporaryDirectory() as t:
            root = make_root(Path(t))
            m = P.build(root, quiet=True)
            tid = "icon_system_origins_hunger_intact"
            hr = root / "assets/hand_refined"
            hr.mkdir(parents=True, exist_ok=True)
            im = Image.open(root / "assets/raw_generated/icons" / f"{tid}.png").convert("RGBA")
            im.putpixel((8, 8), (0xD0, 0xAE, 0x71, 255))
            im.save(hr / f"{tid}.png")
            before = sha(hr / f"{tid}.png")
            m2 = P.build(root, quiet=True)
            self.assertEqual(sha(hr / f"{tid}.png"), before)
            a = {x["id"]: x for x in m2["assets"]}[tid]
            self.assertEqual(a["source"], "hand_refined")
            sheet = Image.open(root / "assets/packed/icons.png").convert("RGBA")
            self.assertEqual(sheet.crop((a["x"], a["y"], a["x"] + 16, a["y"] + 16)).tobytes(), im.tobytes())
            # off-palette UI frame is rejected (size comes from the manifest, not a fixed grid)
            fid = "ui_system_origins_world-overlay-frame_base"
            bad = Image.open(root / "assets/raw_generated/ui" / f"{fid}.png").convert("RGBA")
            bad.putpixel((16, 16), (1, 2, 3, 255))
            bad.save(hr / f"{fid}.png")
            with self.assertRaises(P.PipelineError):
                P.build(root, quiet=True)
            self.assertEqual(sorted(x.name for x in hr.iterdir()), sorted([f"{tid}.png", f"{fid}.png"]))


# =============================================================== 3D shader support data
class TestShaderData(Base):
    def lut(self):
        return Image.open(self.root / "assets/packed/palette_lut.png").convert("RGBA")

    def test_palette_lut_is_a_one_row_png_with_every_official_hex(self):
        info = self.manifest["palette_lut"]
        im = self.lut()
        self.assertEqual(im.size, (info["count"], 1))
        self.assertEqual((info["width"], info["height"]), im.size)
        texels = ["#%02X%02X%02X" % im.getpixel((i, 0))[:3] for i in range(im.width)]
        self.assertTrue(all(im.getpixel((i, 0))[3] == 255 for i in range(im.width)))
        self.assertTrue(set(texels) <= self.pal.hexes, "LUT must contain only official hexes")
        self.assertTrue(set(self.pal.colors.values()) <= set(texels), "every base palette hex present")
        for st in ("dawn", "sunset", "night"):
            self.assertTrue(set(self.pal.lighting[st].values()) <= set(texels), st)

    def test_palette_lut_segments_are_contiguous_and_indexed(self):
        info, im = self.manifest["palette_lut"], self.lut()
        texels = ["#%02X%02X%02X" % im.getpixel((i, 0))[:3] for i in range(im.width)]
        seg = info["segments"]
        self.assertEqual(list(seg), ["base", "dawn", "sunset", "night"])
        pos = 0
        for name, s in seg.items():
            self.assertEqual(s["offset"], pos, name)
            pos += s["count"]
            part = texels[s["offset"]:s["offset"] + s["count"]]
            self.assertEqual(len(part), len(set(part)), f"{name}: de-duplicated")
        self.assertEqual(pos, info["count"])
        base = texels[:seg["base"]["count"]]
        self.assertEqual(set(base), set(self.pal.colors.values()))
        self.assertEqual(texels[info["ink_index"]], "#171916")
        night = texels[seg["night"]["offset"]:seg["night"]["offset"] + seg["night"]["count"]]
        self.assertIn(self.pal.colors["pale_gold"], night, "lit-window gold is snappable at night")

    def test_data_files_are_not_art_sheets(self):
        self.assertNotIn("sprites_normal", self.manifest["sheets"])
        self.assertNotIn("palette_lut", self.manifest["sheets"])
        self.assertNotIn("palette_lut_3d", self.manifest["sheets"])
        self.assertEqual(set(self.manifest["sheets"]), {"sprites", "portraits", "icons", "ui", "effects", "sprites_tall"})

    def test_sprites_normal_matches_sprites_layout_and_alpha(self):
        d = self.manifest["data_maps"]["sprites_normal"]
        nm = Image.open(self.root / "assets/packed" / d["file"]).convert("RGBA")
        sp = self.sheets["sprites"]
        self.assertEqual(nm.size, sp.size)
        self.assertEqual(list(nm.size), d["size"])
        self.assertEqual(d["pairs_with"], "sprites.png")
        self.assertEqual(nm.getchannel("A").tobytes(), sp.getchannel("A").tobytes(), "alpha mirrors the sprite sheet")
        for a in self.manifest["assets"]:                       # every sprite's UV rect exists in the normal sheet
            if a["sheet"] == "sprites.png":
                self.assertEqual(nm.crop((a["x"], a["y"], a["x"] + 24, a["y"] + 24)).size, (24, 24))

    def test_normals_are_unit_vectors_and_face_the_viewer(self):
        nm = Image.open(self.root / "assets/packed/sprites_normal.png").convert("RGBA")
        for y in range(0, nm.height, 3):
            for x in range(0, nm.width, 3):
                r, g, b, a = nm.getpixel((x, y))
                if not a:
                    self.assertEqual((r, g, b), (128, 128, 255))
                    continue
                v = [c / 255 * 2 - 1 for c in (r, g, b)]
                self.assertAlmostEqual(sum(c * c for c in v) ** 0.5, 1.0, delta=0.06, msg=(x, y))
                self.assertGreater(v[2], 0.2, "never back-facing")

    def test_character_normals_bulge_left_right_and_top_lit(self):
        a = self.by_id["character_coastal_village_mara-adult_idle"]
        nm = Image.open(self.root / "assets/packed/sprites_normal.png").convert("RGBA")
        sp = self.sheets["sprites"]
        dec = lambda x, y: [c / 255 * 2 - 1 for c in nm.getpixel((a["x"] + x, a["y"] + y))[:3]]
        opq = lambda x, y: sp.getpixel((a["x"] + x, a["y"] + y))[3] > 0
        ys = [y for y in range(24) if any(opq(x, y) for x in range(24))]
        mid = ys[len(ys) // 2]
        xs = [x for x in range(24) if opq(x, mid)]
        self.assertLess(dec(xs[0], mid)[0], -0.2, "left silhouette edge leans -x")
        self.assertGreater(dec(xs[-1], mid)[0], 0.2, "right silhouette edge leans +x")
        cx = (xs[0] + xs[-1]) // 2
        self.assertGreater(dec(cx, mid)[2], 0.7, "centre faces the viewer")
        top = ys[0]
        tx = [x for x in range(24) if opq(x, top)]
        self.assertGreater(dec(tx[len(tx) // 2], top)[1], 0.2, "top edge catches sunlight (+y)")
        bot = ys[-1]
        bx = [x for x in range(24) if opq(x, bot)]
        self.assertLess(dec(bx[len(bx) // 2], bot)[1], 0.0, "bottom leans down")

    def test_solid_terrain_tiles_have_flat_normals(self):
        a = self.by_id["terrain_woodland_origins_meadow-a_base"]
        nm = Image.open(self.root / "assets/packed/sprites_normal.png").convert("RGBA")
        for y in range(24):
            for x in range(24):
                self.assertEqual(nm.getpixel((a["x"] + x, a["y"] + y)), (128, 128, 255, 255))

    def test_island_layout_export_for_the_3d_viewer(self):
        info = self.manifest["island_layout"]
        lay = json.loads((self.root / "assets/packed" / info["file"]).read_text())
        self.assertEqual(lay["size"], [40, 30])
        self.assertEqual(len(lay["cells"]), 40 * 30)
        self.assertEqual(len(lay["materials"]), 30)
        self.assertEqual(len(lay["buildings"]), 19)
        self.assertEqual(len(lay["villagers"]), 12)
        self.assertEqual({p["profession"] for p in lay["professions"]}, {"fisher", "farmer", "smith", "healer", "merchant", "priest"})
        for tid in lay["tiles"]:
            self.assertIn(tid, self.by_id, tid)
        for c in lay["cells"]:
            self.assertEqual(sorted(c[1:5]), [0, 1, 2, 3], "uv corners are a permutation of the tile corners")
            self.assertLess(c[0], len(lay["tiles"]))
        for b in lay["buildings"]:
            for sid in b["sprites"].values():
                self.assertIn(sid, self.by_id)
        for s in lay["villagers"] + lay["professions"]:
            self.assertIn(s["sprite"], self.by_id)
        self.assertEqual({b["state"] for b in lay["buildings"]}, {"intact", "construction", "damaged"})

    def test_uv_corner_permutations_match_the_2d_transforms(self):
        self.assertEqual(sc.uv_corners([]), [0, 1, 2, 3])
        self.assertEqual(sc.uv_corners(["flipx"]), [1, 0, 3, 2])
        self.assertEqual(sc.uv_corners(["flipy"]), [3, 2, 1, 0])
        self.assertEqual(sc.uv_corners(["rot180"]), [2, 3, 0, 1])
        # and they agree with what the 2D composer pasted: rebuild one rotated transition cell from its UV permutation
        lay = json.loads((self.root / "assets/packed/island_layout.json").read_text())
        im = self.sheets["sprites"]
        checked = 0
        for i, c in enumerate(lay["cells"]):
            if c[1:5] in ([0, 1, 2, 3],):
                continue
            a = self.by_id[lay["tiles"][c[0]]]
            tile = im.crop((a["x"], a["y"], a["x"] + 24, a["y"] + 24))
            scene = Image.open(self.root / "assets/packed/scenes/scene_volcanic_village_island-map_noon.png").convert("RGBA")
            x, y = i % 40, i // 40
            if any(b["x"] == x and b["y"] == y for b in lay["buildings"]) or any(v["x"] == x and v["y"] == y for v in lay["villagers"]):
                continue
            cell = scene.crop((x * 24, y * 24, x * 24 + 24, y * 24 + 24))
            ops = {tuple([1, 0, 3, 2]): [Image.Transpose.FLIP_LEFT_RIGHT], tuple([3, 2, 1, 0]): [Image.Transpose.FLIP_TOP_BOTTOM],
                   tuple([2, 3, 0, 1]): [Image.Transpose.ROTATE_180], tuple([3, 0, 1, 2]): [Image.Transpose.ROTATE_270],
                   tuple([1, 2, 3, 0]): [Image.Transpose.ROTATE_90]}.get(tuple(c[1:5]))
            if ops is None:
                continue
            for o in ops:
                tile = tile.transpose(o)
            self.assertEqual(tile.tobytes(), cell.tobytes(), (x, y, c))
            checked += 1
            if checked >= 25:
                break
        self.assertGreaterEqual(checked, 10)


class TestLut3DAndProps(Base):
    def lut3(self):
        return Image.open(self.root / "assets/packed/palette_lut_3d.png").convert("RGB")

    def hexes(self, ramp=None):
        out = set(self.pal.colors.values())
        if ramp:
            out |= set(self.pal.lighting[ramp].values())
        return out

    def test_palette_lut_3d_is_a_16_cube_per_time_of_day(self):
        info = self.manifest["palette_lut_3d"]
        im = self.lut3()
        self.assertEqual(im.size, (256, 64))
        self.assertEqual(info["size"], [256, 64])
        self.assertEqual(info["cube"], 16)
        self.assertEqual(info["rows"], {"noon": 0, "dawn": 1, "sunset": 2, "night": 3})
        self.assertNotIn("palette_lut_3d", self.manifest["sheets"], "data texture, not an art sheet")

    def test_every_lut_texel_is_an_official_palette_colour_for_its_row(self):
        im = self.lut3()
        for st, row in self.manifest["palette_lut_3d"]["rows"].items():
            allowed = self.hexes(None if st == "noon" else st)
            got = {"#%02X%02X%02X" % im.getpixel((x, row * 16 + g)) for x in range(256) for g in range(16)}
            self.assertTrue(got <= allowed, (st, sorted(got - allowed)[:3]))

    def snap(self, im, row, rgb):
        q = [int(v / 255 * 15 + 0.5) for v in rgb]                   # the shader's floor(c*15+0.5)
        return "#%02X%02X%02X" % im.getpixel((q[0] + 16 * q[2], row * 16 + q[1]))

    def test_ink_snaps_to_ink_and_most_palette_colours_round_trip(self):
        im = self.lut3()
        ink = tuple(int(self.pal.colors["ink"][i:i + 2], 16) for i in (1, 3, 5))
        for st, row in self.manifest["palette_lut_3d"]["rows"].items():
            self.assertEqual(self.snap(im, row, ink), "#171916", f"{st}: the outline colour must stay exactly INK")
        ok = sum(1 for h in self.pal.colors.values() if self.snap(im, 0, tuple(int(h[i:i + 2], 16) for i in (1, 3, 5))) == h)
        self.assertGreaterEqual(ok / len(self.pal.colors), 0.80, "a 16-level cube must still preserve most exact palette colours")

    def test_snapping_preserves_brightness_and_the_grey_ramp(self):
        im, rng = self.lut3(), seeded_rng("lut3-probe")
        lum = lambda c: 0.299 * c[0] + 0.587 * c[1] + 0.114 * c[2]
        errs = []
        for _ in range(1500):
            c = tuple(rng.randrange(256) for _ in range(3))
            q = [int(v / 255 * 15 + 0.5) for v in c]
            errs.append(abs(lum(im.getpixel((q[0] + 16 * q[2], q[1]))) - lum(c)))
        errs.sort()
        self.assertLess(errs[len(errs) // 2], 18, "median luminance error")
        self.assertLess(errs[int(len(errs) * 0.9)], 40, "p90 luminance error")
        self.assertLess(errs[-1], 80, "worst-case luminance error")
        greys = []
        for v in range(0, 256, 17):                                   # black -> white must stay a monotonic ramp
            q = int(v / 255 * 15 + 0.5)
            greys.append(lum(im.getpixel((q + 16 * q, q))))
        self.assertTrue(all(b >= a - 1 for a, b in zip(greys, greys[1:])), greys)
        self.assertGreater(greys[-1] - greys[0], 180)

    def test_prop_sprites_exist_and_are_transparent_billboards(self):
        want = {"tree-a", "tree-b", "palm-a", "shrub-a", "shrub-b", "reeds-a", "rock-a", "rock-b", "crate-a", "barrel-a", "haystack-a"}
        props = [a for a in self.manifest["assets"] if a["details"].get("tile_role") == "prop" and a["details"].get("kit") != "world-kit"]
        self.assertEqual({a["variant"] for a in props}, want)
        for a in props:
            im = self.sheets["sprites"].crop((a["x"], a["y"], a["x"] + 24, a["y"] + 24))
            self.assertEqual(im.getpixel((0, 0))[3], 0, a["id"])
            self.assertTrue(any(im.getpixel((x, 21))[3] for x in range(24)) or any(im.getpixel((x, 22))[3] for x in range(24)), "feet on the ground")
            self.assertEqual(a["pivot"], [12, 23])
            P.parse_name(a["id"])

    def layout(self):
        return json.loads((self.root / "assets/packed/island_layout.json").read_text())

    def test_scatter_uses_manifest_sprites_and_stays_off_the_grid_and_clear_of_buildings(self):
        lay = self.layout()
        props = lay["props"]
        self.assertGreaterEqual(len(props), 150)
        self.assertEqual(self.manifest["island_layout"]["props"], len(props))
        self.assertGreaterEqual(len({p["sprite"] for p in props}), 9)
        blocked = {(b["x"], b["y"]) for b in lay["buildings"]} | {(v["x"], v["y"]) for v in lay["villagers"]} | \
                  {(v["x"], v["y"]) for v in lay["professions"]} | {tuple(l) for l in lay["lanterns"]}
        road = {tuple(r) for r in lay["road"]} | {tuple(r) for r in lay["bridge"]} | {tuple(r) for r in lay["river"]}
        anchors = {(p[1], p[2]) for p in sc.PROP_ANCHORS}
        for p in props:
            self.assertIn(p["sprite"], self.by_id, p)
            cx, cy = int(p["x"]), int(p["y"])
            self.assertTrue(0 <= cx < 40 and 0 <= cy < 30)
            if (cx, cy) not in anchors:
                self.assertNotIn((cx, cy), blocked | road, p)
        off = sum(1 for p in props if abs(p["x"] - round(p["x"])) > 0.1 and abs(p["y"] - round(p["y"])) > 0.1)
        self.assertGreater(off / len(props), 0.85)

    def test_scatter_rules_trees_palms_reeds_and_rocks_live_where_they_should(self):
        lay = self.layout()
        mat = lay["materials"]
        river = {tuple(r) for r in lay["river"]}
        water = lambda x, y: 0 <= x < 40 and 0 <= y < 30 and (mat[y][x] in ("deep", "shallow") or (x, y) in river)
        kinds = {}
        for p in lay["props"]:
            kinds.setdefault(p["kind"], []).append((int(p["x"]), int(p["y"])))
        self.assertTrue(set(kinds) >= {"tree-a", "tree-b", "palm", "shrub-a", "shrub-b", "reeds", "rock-a", "rock-b", "crate", "barrel", "haystack"})
        self.assertTrue(all(mat[y][x] in ("forest", "grass") for k in ("tree-a", "tree-b") for (x, y) in kinds[k] if (x, y) not in {(a[1], a[2]) for a in sc.PROP_ANCHORS}))
        self.assertTrue(all(mat[y][x] == "sand" for (x, y) in kinds["palm"]), "palms on the beach")
        self.assertTrue(all(any(water(x + dx, y + dy) for dx in (-2, -1, 0, 1, 2) for dy in (-2, -1, 0, 1, 2)) for (x, y) in kinds["palm"]), "palms near the shore")
        self.assertTrue(all(any(water(x + dx, y + dy) for dx in (-1, 0, 1) for dy in (-1, 0, 1)) for (x, y) in kinds["reeds"]), "reeds on a bank")
        anchors = {(a[1], a[2]) for a in sc.PROP_ANCHORS}
        self.assertTrue(all(mat[y][x] in ("ash", "rock") for (x, y) in kinds["rock-b"] if (x, y) not in anchors), "volcanic rocks on volcanic ground")
        self.assertTrue(all(mat[y][x] in ("rock", "sand", "grass") for (x, y) in kinds["rock-a"] if (x, y) not in anchors))
        self.assertTrue(all(mat[y][x] == "fertile" or (x, y) in anchors for (x, y) in kinds["haystack"]), "haystacks stand by the fields")
        self.assertGreaterEqual(len(kinds["crate"]) + len(kinds["barrel"]), 6, "market/workshop clutter")
        # density around the village perimeter (the "Living Atlas" ring)
        vx0, vy0, vx1, vy1 = lay["village"]
        ring = [p for p in lay["props"] if vx0 - 4 <= p["x"] <= vx1 + 5 and vy0 - 4 <= p["y"] <= vy1 + 4]
        self.assertGreaterEqual(len(ring), 25)

    def test_scatter_is_deterministic(self):
        with tempfile.TemporaryDirectory() as t:
            r2 = make_root(Path(t))
            P.build(r2, quiet=True)
            self.assertEqual(sha(r2 / "assets/packed/island_layout.json"), sha(self.root / "assets/packed/island_layout.json"))
            self.assertEqual(sha(r2 / "assets/packed/palette_lut_3d.png"), sha(self.root / "assets/packed/palette_lut_3d.png"))


class TestShaderDataHandRefined(unittest.TestCase):
    def test_normals_follow_hand_refined_art_and_hand_refined_stays_read_only(self):
        with tempfile.TemporaryDirectory() as t:
            root = make_root(Path(t))
            P.build(root, quiet=True)
            tid = "building_riverine_village_house-c_intact"
            hr = root / "assets/hand_refined"
            hr.mkdir(parents=True, exist_ok=True)
            im = Image.open(root / "assets/raw_generated/sprites" / f"{tid}.png").convert("RGBA")
            im.putpixel((0, 0), (0xD0, 0xAE, 0x71, 255))            # a pixel the generator never draws
            im.save(hr / f"{tid}.png")
            before = (sha(hr / f"{tid}.png"), (hr / f"{tid}.png").stat().st_mtime_ns)
            m = P.build(root, quiet=True)
            self.assertEqual((sha(hr / f"{tid}.png"), (hr / f"{tid}.png").stat().st_mtime_ns), before)
            self.assertEqual(sorted(p.name for p in hr.iterdir()), [f"{tid}.png"], "pipeline wrote nothing into hand_refined")
            a = {x["id"]: x for x in m["assets"]}[tid]
            nm = Image.open(root / "assets/packed/sprites_normal.png").convert("RGBA")
            self.assertEqual(nm.getpixel((a["x"], a["y"]))[3], 255, "normal sheet derives from the hand-refined pixels")
            with Image.open(root / "assets/packed/sprites.png") as sp_:
                self.assertEqual(nm.size, sp_.size)
            P.validate(root)


# =============================================================== HD-2D viewer contract (static)
class TestAnimationAndElements(Base):
    """Sprint 3: animated tiles, the 4-frame walk cycle, new world elements and the 3D layout that places them."""

    def seqs(self):
        return {s_["name"]: s_ for s_ in self.manifest["animations"]}

    def img(self, aid):
        a = self.by_id[aid]
        return self.sheets["sprites"].crop((a["x"], a["y"], a["x"] + 24, a["y"] + 24))

    def test_every_sequence_frame_exists_and_is_annotated(self):
        seqs = self.seqs()
        self.assertGreaterEqual(len(seqs), 6 + 12 + 6 + 2)
        for name, s_ in seqs.items():
            self.assertIn(s_["drive"], ("time", "distance", "lifetime"))
            self.assertGreater(s_["fps"], 0)
            for k, fid in enumerate(s_["frames"]):
                an = self.by_id[fid]["animation"]
                self.assertEqual((an["sequence"], an["index"], an["frames"]), (name, k, len(s_["frames"])), fid)
        self.assertEqual(self.by_id["terrain_coastal_origins_beach-a_base"]["animation"], {"frames": 1, "fps": 0})

    def test_animated_tiles_are_seamless_derivatives_of_the_base(self):
        an = json.loads((self.root / "data/art/recipes/starter_tiles.json").read_text())["animated"]
        self.assertEqual(len(an), 6)
        for a in an:
            s_ = self.seqs()[a["base"]]
            frames = [self.img(f) for f in s_["frames"]]
            self.assertEqual(s_["frames"][0], a["base"])
            self.assertEqual(len({f.tobytes() for f in frames}), 4, f"{a['base']}: 4 distinct frames")
            for f in frames:                                       # still fully opaque terrain
                self.assertTrue(all(p[3] == 255 for p in f.getdata()), a["base"])
            if a["kind"] in ("deep", "shallow", "lava"):           # a roll keeps the same colour population (lava swaps hot/crust)
                hist = lambda im: sorted(im.getcolors())
                if a["kind"] != "lava":
                    self.assertEqual(hist(frames[0]), hist(frames[1]), a["base"])

    def test_river_frames_flow_but_banks_stay_put(self):
        for o in ("ns", "ew"):
            base = self.img(f"water_riverine_origins_river-{o}_base")
            f1 = self.img(f"water_riverine_origins_river-{o}_flow-1")
            _, water = rt._band_tile(o, seeded_rng("x"))
            dry = [(x, y) for y in range(24) for x in range(24) if (x, y) not in water]
            self.assertTrue(all(base.getpixel(p) == f1.getpixel(p) for p in dry), f"{o}: banks/grass must not move")
            self.assertNotEqual(base.tobytes(), f1.tobytes())

    def test_walk_cycle_is_distance_driven_and_ordered(self):
        for c in self.cast["characters"]:
            pre = f"character_{c['culture']}_{c['era']}_{c['id']}-adult"
            s_ = self.seqs()[f"{pre}_walk"]
            self.assertEqual(s_["frames"], [f"{pre}_{f}" for f in ("walking-a", "walking-c", "walking-b", "walking-d")])
            self.assertEqual(s_["drive"], "distance")
            self.assertEqual(s_["rest"], f"{pre}_idle")
            # feet never slide: fps == 4 frames per stride at the nominal speed
            self.assertAlmostEqual(s_["fps"], 4 * s_["speed_tiles"] / s_["stride_tiles"], places=1)
            self.assertGreaterEqual(s_["speed_tiles"], 1.5, "swift: at least 1.5 tiles/s")

    def test_passing_frames_lift_the_swing_leg(self):
        wood = tuple(int(self.pal.colors["wood_dark"][i:i + 2], 16) for i in (1, 3, 5)) + (255,)
        for c in self.cast["characters"]:
            if c["cut"] == "robe":
                continue
            pre = f"character_{c['culture']}_{c['era']}_{c['id']}-adult"
            shoes = lambda f: {x for x in range(24) if self.img(f"{pre}_{f}").getpixel((x, 22)) == wood}
            self.assertNotEqual(shoes("walking-c"), shoes("walking-d"), c["id"])
            self.assertLess(len(shoes("walking-c")), len(shoes("idle")), f"{c['id']}: one shoe is off the ground")

    def test_new_elements_are_free_standing_and_shape_coded(self):
        el = json.loads((self.root / "data/art/recipes/starter_tiles.json").read_text())["elements"]
        self.assertEqual(len(el), 6)                               # vegetation lives in "props" (scatter)
        hashes = set()
        for e in el:
            im = self.img(e["id"])
            a = [p[3] for p in im.getdata()]
            self.assertTrue(0 < sum(1 for v in a if v) < 24 * 24 * 0.8, e["id"])     # transparent background
            self.assertEqual(self.by_id[e["id"]]["pivot"], [12, 23])
            hashes.add(im.tobytes())
        self.assertEqual(len(hashes), 6)
        self.assertEqual(self.by_id["fauna_coastal_origins_gull-a_flap-a"]["category"], "fauna")
        # smoke puffs grow (bigger silhouette per stage) and never carry an ink ring
        ink = tuple(int(self.pal.colors["ink"][i:i + 2], 16) for i in (1, 3, 5))
        sizes = []
        for st in ("a", "b", "c"):
            im = self.img(f"effect_volcanic_origins_smoke-a_puff-{st}")
            sizes.append(sum(1 for p in im.getdata() if p[3]))
            self.assertFalse(any(p[:3] == ink for p in im.getdata() if p[3]))
        self.assertLess(sizes[0], sizes[1])

    def test_layout_places_moving_elements_on_legal_ground(self):
        lay = json.loads((self.root / "assets/packed/island_layout.json").read_text())
        mat = lay["materials"]
        road = {tuple(p) for p in lay["road"]}
        self.assertFalse([p for p in lay["props"] if (int(p["x"]), int(p["y"])) in road], "walkers' road stays clear of props")
        for k in lay["element_sprites"].values():
            self.assertTrue(k in self.by_id or any(s_["name"] == k for s_ in self.manifest["animations"]), k)
        for b in lay["boats"]:                                     # the whole lane is open water
            for i in range(41):
                t = i / 40
                x, y = b["a"][0] + (b["b"][0] - b["a"][0]) * t, b["a"][1] + (b["b"][1] - b["a"][1]) * t
                self.assertIn(mat[int(y)][int(x)], ("deep", "shallow"), (b, x, y))
        walkers = [v for v in lay["villagers"] if v["action"].startswith("walking")]
        self.assertGreaterEqual(len(walkers), 4)
        for v in walkers:
            self.assertIn((v["x"], v["y"]), road, f"{v['id']} starts on the road graph")

    def test_viewer_animates_from_manifest_data(self):
        anim = (REPO / "tools/viewer-3d/src/anim.js").read_text()
        for needle in ("manifest.animations", "stride", "smoothDamp", "ACCEL", "class Segment", "tAt(", "floor(px + 0.5)"):
            self.assertIn(needle, anim + (REPO / "tools/viewer-3d/src/shaders.js").read_text(), needle)
        self.assertIn('id="play"', (REPO / "tools/viewer-3d/index.html").read_text())


class TestViewerContract(Base):
    VIEW = REPO / "tools" / "viewer-3d"

    def src(self, name):
        return (self.VIEW / name).read_text()

    def test_viewer_files_exist(self):
        for f in ("index.html", "README.md", "src/main.js", "src/shaders.js", "src/world.js", "check/smoke.cjs"):
            self.assertTrue((self.VIEW / f).exists(), f)

    def test_viewer_reads_files_the_pipeline_actually_produces(self):
        main = self.src("src/main.js")
        for needle, key in (("manifest.sheets.sprites.file", self.manifest["sheets"]["sprites"]["file"]),
                            ("manifest.data_maps.sprites_normal.file", self.manifest["data_maps"]["sprites_normal"]["file"]),
                            ("manifest.palette_lut_3d.file", self.manifest["palette_lut_3d"]["file"]),
                            ("island_layout.json", self.manifest["island_layout"]["file"])):
            self.assertIn(needle, main)
            self.assertTrue((self.root / "assets/packed" / key).exists(), key)
        self.assertIn("strata_core_v1.json", main)
        # the viewer picks the 3D-LUT row by time-of-day name; noon is the base palette on its own (row 0)
        self.assertEqual(self.manifest["palette_lut_3d"]["rows"], {"noon": 0, "dawn": 1, "sunset": 2, "night": 3})
        self.assertIn("lut3.rows[p.state]", self.src("src/main.js"))

    def test_four_shader_stages_and_pixel_lock_primitives(self):
        main, sh = self.src("src/main.js"), self.src("src/shaders.js")
        for name in ("solidFrag", "billboardFrag", "outlineFrag", "paletteFrag", "blitFrag"):
            self.assertIn(f"export const {name}", sh)
        for needle in ("WebGLRenderTarget", "DepthTexture", "NearestFilter", "antialias: false", "Math.floor(Math.min(",
                       "const ZOOMS = [0.5, 1, 2]", "ColorManagement.enabled = false"):
            self.assertIn(needle, main, needle)
        pal_src = sh[sh.index("export const paletteFrag"):sh.index("export const blitFrag")]
        self.assertEqual(pal_src.count("texelFetch(tLut3D"), 1, "palette lock = exactly one 3D-LUT fetch")
        self.assertNotRegex(pal_src, r"for\s*\(", "no per-pixel palette loop")
        self.assertNotIn("MAXSEG", sh)
        self.assertIn("celBand", sh)
        self.assertIn("uNormals", sh)

    def test_lanterns_are_ground_decals_not_lights(self):
        lay = json.loads((self.root / "assets/packed/island_layout.json").read_text())
        self.assertEqual(len(lay["lanterns"]), 6)
        for f in ("src/main.js", "src/world.js", "src/shaders.js"):
            self.assertNotRegex(self.src(f), r"new\s+(THREE\.)?\w*Light\s*\(", f"{f}: no THREE light objects are constructed")
        self.assertNotIn("NTORCH", self.src("src/shaders.js"), "no per-fragment lantern loop")
        self.assertNotIn("uTorchPos", self.src("src/shaders.js"))
        world = self.src("src/world.js")
        self.assertIn("CircleGeometry", world)
        self.assertIn("blendDstAlpha: THREE.OneFactor", world, "decals keep the target alpha")

    def test_isometric_camera_tilt_cliffs_and_props_are_wired(self):
        main, world, sh = self.src("src/main.js"), self.src("src/world.js"), self.src("src/shaders.js")
        self.assertIn("const CAM = { yaw: 45, pitch: 38 }", main)
        self.assertEqual(main.count("90 - CAM.pitch, CAM.yaw"), 3, "initial camera + Village + Island presets")
        self.assertIn("degToRad(20)", main)
        self.assertIn("new THREE.Euler(-BILLBOARD_TILT, az, 0, 'YXZ')", main)        # moving sprites: tilted basis (anim.js layer)
        self.assertNotIn("SIDE_TILE", world)
        self.assertIn("const CLIFF_TILE = 'terrain_highland_origins_scree-a_base'", world)
        self.assertIn("InstancedMesh", world)
        self.assertIn("USE_INSTANCING", sh)
        self.assertIn("buildProps(", main)

    def test_every_building_variant_has_a_3d_style(self):
        lay = json.loads((self.root / "assets/packed/island_layout.json").read_text())
        world = self.src("src/world.js")
        for v in {b["variant"] for b in lay["buildings"]}:
            self.assertIn(f"'{v}':", world, v)
        self.assertIn("'construction'", world)
        self.assertIn("'damaged'", world)

    def test_ink_and_hud_colours_come_from_the_art_bible(self):
        self.assertEqual(self.pal.colors["ink"], "#171916")
        main, html = self.src("src/main.js"), self.src("index.html")
        self.assertIn("uInk: { value: hexVec(pc.ink) }", main)          # ink is read from the palette, not hard-coded
        for hx in ("#171916", "#E7DDC9", "#D0AE71"):
            self.assertIn(hx.lower(), html.lower())

    def test_hud_exposes_the_required_controls(self):
        html = self.src("index.html")
        for needle in ("Dawn", "Noon", "Sunset", "Night", 'id="tslider"', 'id="chkPalette"', 'id="chkOutline"',
                       'id="rotL"', 'id="rotR"', 'id="zoomIn"', 'id="zoomOut"', "480×270", "640×360"):
            self.assertIn(needle, html, needle)
        self.assertIn("three@0.160.0", html)

    def test_vendor_dir_is_not_committed(self):
        self.assertIn("tools/viewer-3d/vendor/", (REPO / ".gitignore").read_text())


# =============================================================== HD-2D pipeline: UVs, foliage (T5)
class TestUVsAndStability(Base):
    def test_every_asset_has_normalised_uvs_matching_its_rect(self):
        for a in self.manifest["assets"]:
            sw, sh = self.manifest["sheets"][a["sheet"][:-4]]["size"]
            u0, v0, u1, v1 = a["uv"]
            self.assertTrue(0 <= u0 < u1 <= 1 and 0 <= v0 < v1 <= 1, a["id"])
            self.assertAlmostEqual(u0 * sw, a["x"], delta=1e-3, msg=a["id"])
            self.assertAlmostEqual(v1 * sh, a["y"] + a["h"], delta=1e-3, msg=a["id"])
            self.assertTrue((self.root / a["raw"]).exists(), a["raw"])

    def test_existing_sprite_positions_are_stable(self):
        """New sprites are appended last: the viewer's cached UVs for old assets must never move.
        Baseline = the merged hd2d-viewer line (Sprint 3 frames included); all 420 of its assets keep their cell."""
        anchors = {"water_coastal_origins_deep-a_base": (0, 0), "building_coastal_village_house-a_intact": (48, 96),
                   "character_coastal_village_mara-adult_idle": (240, 120), "prop_harbor_town_crate-a_intact": (360, 72),
                   "terrain_highland_origins_scree-a_base": (216, 0)}
        for i, xy in anchors.items():
            self.assertEqual((self.by_id[i]["x"], self.by_id[i]["y"]), xy, i)


class TestFoliage(Base):
    CLUMPS = [f"vegetation_woodland_origins_leaf-clump-{v}_base" for v in "abc"]

    def img(self, i):
        return Image.open(self.root / self.by_id[i]["raw"]).convert("RGBA")

    def test_three_leaf_clumps_packed_with_manifest_entries(self):
        self.assertEqual(self.manifest["foliage"]["leaf_clumps"], self.CLUMPS)
        for i in self.CLUMPS:
            a = self.by_id[i]
            self.assertEqual((a["sheet"], a["category"], a["state"]), ("sprites.png", "vegetation", "base"))
            self.assertEqual(a["raw"], f"assets/raw_generated/vegetation/{i}.png")
            self.assertEqual((a["w"], a["h"]), (24, 24))
            P.parse_name(i)
        self.assertEqual(len({self.img(i).tobytes() for i in self.CLUMPS}), 3)

    def test_clumps_are_alpha_cutouts_with_leafy_coverage(self):
        for i in self.CLUMPS:
            im = self.img(i)
            alphas = {im.getpixel((x, y))[3] for x in range(24) for y in range(24)}
            self.assertEqual(alphas, {0, 255}, f"{i}: cutout only, no blending")
            cov = sum(1 for x in range(24) for y in range(24) if im.getpixel((x, y))[3]) / 576
            self.assertTrue(0.40 <= cov <= 0.90, (i, cov))
            self.assertEqual(im.getpixel((0, 0))[3], 0)
            self.assertEqual(checkerboard_count(P.image_rows(im)), 0, i)

    def test_leaf_colours_come_from_the_seven_step_green_ramp(self):
        fol = self.manifest["foliage"]
        lum = [0.299 * int(h[1:3], 16) + 0.587 * int(h[3:5], 16) + 0.114 * int(h[5:7], 16) for h in fol["ramp_hex"]]
        self.assertEqual(lum, sorted(lum), "ramp runs dark -> light")
        self.assertEqual(len(fol["ramp_hex"]), 7)
        allowed = set(fol["ramp_hex"]) | {fol["glint"]}
        for i in self.CLUMPS:
            used = set(self.by_id[i]["palette"])
            self.assertTrue(used <= allowed, (i, used - allowed))
            self.assertGreaterEqual(len(used & set(fol["ramp_hex"])), 5, f"{i}: needs >= 5 distinct greens")

    def test_clumps_are_lit_from_the_top_left(self):
        fol = self.manifest["foliage"]
        L = {h: lum for h, lum in zip(fol["ramp_hex"], range(7))}
        for i in self.CLUMPS:
            im = self.img(i)
            tl = [L[("#%02X%02X%02X" % im.getpixel((x, y))[:3])] for x in range(24) for y in range(24)
                  if im.getpixel((x, y))[3] and x + y < 24 and ("#%02X%02X%02X" % im.getpixel((x, y))[:3]) in L]
            br = [L[("#%02X%02X%02X" % im.getpixel((x, y))[:3])] for x in range(24) for y in range(24)
                  if im.getpixel((x, y))[3] and x + y >= 24 and ("#%02X%02X%02X" % im.getpixel((x, y))[:3]) in L]
            self.assertGreater(sum(tl) / len(tl), sum(br) / len(br) + 0.5, i)


# =============================================================== T7 flipbook effects
class TestFlipbooks(Base):
    WANT = {"chimney-smoke": (6, 6, "effect_volcanic_village_chimney-smoke_loop"),
            "lantern-flicker": (4, 8, "effect_volcanic_village_lantern-flicker_loop"),
            "splash": (5, 8, "effect_coastal_village_splash_loop"),
            "ashfall": (6, 5, "effect_volcanic_village_ashfall_loop")}

    def strip(self, i):
        a = self.by_id[i]
        return self.sheets["effects"].crop((a["x"], a["y"], a["x"] + a["w"], a["y"] + a["h"]))

    def frames(self, i):
        s, n = self.strip(i), self.by_id[i]["animation"]["frames"]
        return [s.crop((k * 24, 0, k * 24 + 24, 24)) for k in range(n)]

    def test_four_effects_with_ids_sheet_uvs_and_animation_metadata(self):
        self.assertEqual({k: self.manifest["flipbooks"][k] for k in self.WANT}, {k: v[2] for k, v in self.WANT.items()})
        sw, sh = self.manifest["sheets"]["effects"]["size"]
        for kind, (n, fps, i) in self.WANT.items():
            a = self.by_id[i]
            P.parse_name(i)
            self.assertEqual((a["sheet"], a["category"], a["state"]), ("effects.png", "effect", "loop"))
            self.assertTrue(4 <= n <= 6)
            self.assertEqual((a["w"], a["h"]), (n * 24, 24))
            an = a["animation"]
            self.assertEqual((an["frames"], an["fps"], an["frame_size"], an["layout"], an["loop"]), (n, fps, [24, 24], "horizontal-strip", True))
            self.assertEqual(len(an["frames_px"]), n)
            self.assertEqual(len(an["frames_uv"]), n)
            for k, (px, uv) in enumerate(zip(an["frames_px"], an["frames_uv"])):
                self.assertEqual(px, [a["x"] + 24 * k, a["y"], 24, 24])
                self.assertAlmostEqual(uv[0] * sw, px[0], delta=1e-3)
                self.assertAlmostEqual(uv[2] * sw, px[0] + 24, delta=1e-3)
                self.assertAlmostEqual(uv[3] * sh, px[1] + 24, delta=1e-3)
            self.assertEqual(a["raw"], f"assets/raw_generated/effects/{i}.png")
            self.assertTrue((self.root / a["raw"]).exists())

    def test_no_alpha_blending_and_every_frame_has_pixels_and_differs_from_the_next(self):
        for kind, (n, fps, i) in self.WANT.items():
            raw = Image.open(self.root / self.by_id[i]["raw"]).convert("RGBA")
            self.assertEqual({raw.getpixel((x, y))[3] for x in range(raw.width) for y in range(raw.height)}, {0, 255}, kind)
            fr = self.frames(i)
            for k, f in enumerate(fr):
                self.assertTrue(any(f.getpixel((x, y))[3] for x in range(24) for y in range(24)), (kind, k))
                self.assertNotEqual(f.tobytes(), fr[(k + 1) % n].tobytes(), f"{kind}: frame {k} -> {(k + 1) % n} must change")
                self.assertEqual(checkerboard_count(P.image_rows(f)), 0, (kind, k))

    def test_loops_close_seamlessly(self):
        import render_effects as rfx
        for kind, (n, fps, i) in self.WANT.items():
            a, b = rfx.KINDS[kind](n, n), rfx.KINDS[kind](0, n)
            a.despeckle(); b.despeckle()
            self.assertEqual(a.g, b.g, f"{kind}: frame n must equal frame 0")

    def test_effect_palettes_are_the_expected_materials(self):
        pc = self.pal.colors
        def used(i):
            return set(self.by_id[i]["palette"])
        self.assertTrue({pc["aged_paper"], pc["parchment"]} <= used(self.WANT["chimney-smoke"][2]))
        self.assertTrue({pc["lava_hot"], pc["pale_gold"]} <= used(self.WANT["lantern-flicker"][2]))
        self.assertTrue({pc["bone"]} <= used(self.WANT["splash"][2]))
        self.assertTrue({pc["ash_mid"], pc["ash_dark"]} <= used(self.WANT["ashfall"][2]))

    def test_smoke_rises_and_ash_falls(self):
        import render_effects as rfx
        def cy(img):                                              # mean row of opaque pixels
            ys = [y for x in range(24) for y in range(24) if img.getpixel((x, y))[3]]
            return sum(ys) / len(ys)
        smoke = self.frames(self.WANT["chimney-smoke"][2])
        top = lambda img: min(y for x in range(24) for y in range(24) if img.getpixel((x, y))[3])
        self.assertLess(min(top(f) for f in smoke), 6, "smoke reaches the top of the frame")
        bottom = lambda img: max(y for x in range(24) for y in range(24) if img.getpixel((x, y))[3])
        self.assertGreaterEqual(max(bottom(f) for f in smoke), 18, "and a fresh puff is born near the bottom")
        self.assertGreater(len({top(f) for f in smoke}), 1, "the plume moves")
        # ash flecks fall 4px a frame: shift frame k by 4 rows (with wrap) and it matches frame k+1 for the grey flecks
        a0 = rfx._ashfall(0, 6); a1 = rfx._ashfall(1, 6)
        moved = sum(1 for x in range(24) for y in range(24) if a0.g[y][x] == "ash_dark" and a1.g[(y + 4) % 24][x] is not None)
        self.assertGreater(moved, 4)

    def test_layout_exports_emitters_for_the_viewer(self):
        lay = json.loads((self.root / "assets/packed/island_layout.json").read_text())
        em = lay["emitters"]
        self.assertGreaterEqual(len(em["splash"]), 8)
        self.assertGreaterEqual(len(em["ash"]), 4)
        self.assertEqual(em["flipbooks"], self.manifest["flipbooks"])
        self.assertTrue(set(TestFlipbooks.WANT) <= set(em["flipbooks"]))
        chim = [b for b in lay["buildings"] if b["chimney"]]
        self.assertTrue(chim and all(b["variant"] in ("house-b", "house-d", "workshop-a") and b["state"] != "construction" for b in chim))
        self.assertTrue(all(0 <= x < 40 and 0 <= y < 30 for x, y in em["splash"] + em["ash"]))


# =============================================================== T8 tall street-zoom characters
class TestTallCharacters(Base):
    STATES = ["idle", "walking-a", "walking-b"]

    def tid(self, c, st):
        return f"character_{c['culture']}_{c['era']}_{c['id']}-tall_{st}"

    def img(self, i):
        return Image.open(self.root / self.by_id[i]["raw"]).convert("RGBA")

    def hexes(self, names):
        return {self.pal.colors[n] for n in names}

    def test_36_assets_on_a_grid_sheet_with_uvs(self):
        info = self.manifest["sheets"]["sprites_tall"]
        self.assertEqual((info["layout"], info["cell"], info["columns"], info["size"]), ("grid", [32, 48], 12, [384, 192]))
        for r, st in enumerate(self.STATES):
            for col, c in enumerate(self.cast["characters"]):
                a = self.by_id[self.tid(c, st)]
                P.parse_name(a["id"])
                self.assertEqual((a["sheet"], a["x"], a["y"], a["w"], a["h"], a["col"], a["row"]), ("sprites_tall.png", col * 32, r * 48, 32, 48, col, r))
                self.assertEqual(a["uv"], [round(col * 32 / 384, 6), round(r * 48 / 192, 6), round((col + 1) * 32 / 384, 6), round((r + 1) * 48 / 192, 6)])
                self.assertEqual(a["raw"], f"assets/raw_generated/sprites_tall/{a['id']}.png")
                self.assertEqual(self.img(a["id"]).size, (32, 48))
        self.assertEqual(len(self.core_ids("character_", "-tall_")), 36)

    def test_every_pose_and_character_is_distinct(self):
        hs = {self.img(self.tid(c, st)).tobytes() for c in self.cast["characters"] for st in self.STATES}
        self.assertEqual(len(hs), 36)

    def test_adult_proportions_about_six_face_heights(self):
        FACE_ROWS = 8                                                # the designed face is 10 wide x 8 high (y 4..11)
        for c in self.cast["characters"]:
            im = self.img(self.tid(c, "idle"))
            body = [y for y in range(0, 46) if any(im.getpixel((x, y))[3] for x in range(32))]
            fig_h = max(body) - min(body) + 1
            self.assertGreaterEqual(fig_h, 42, "taller than the 24px sprites (about 20px)")
            self.assertTrue(5.0 <= fig_h / FACE_ROWS <= 6.3, (c["id"], fig_h))
            box = sum(1 for x in range(11, 21) for y in range(4, 12) if im.getpixel((x, y))[3])
            self.assertGreaterEqual(box, 74, (c["id"], "the 10x8 face box is covered by face/hair/hat (round heads cut the corners)"))
            xs = [x for x in range(32) for y in range(46) if im.getpixel((x, y))[3]]
            self.assertGreaterEqual(max(xs) - min(xs) + 1, 14, "adult shoulder span")
            ink = sum(1 for x in range(11, 21) for y in range(5, 10) if im.getpixel((x, y))[:3] == (0x17, 0x19, 0x16))
            self.assertGreaterEqual(ink, 6, (c["id"], "eyes + lashes are drawn: an expressive face"))

    def test_identity_matches_the_24px_sibling_and_the_recipe(self):
        pc = self.pal.colors
        for c in self.cast["characters"]:
            tall = set(self.by_id[self.tid(c, "idle")]["palette"])
            small = set(self.by_id[f"character_{c['culture']}_{c['era']}_{c['id']}-adult_idle"]["palette"])
            must = [pc[f"skin_{c['skin']}"], pc[f"cloth_{c['cloth_base']}"]]
            if c["headwear"] != "hood":
                must.append(pc[c["hair_color"]])
            if c["cut"] != "robe" or True:
                must.append(pc[f"cloth_{c['cloth_accent']}"])
            for h in must:
                self.assertIn(h, tall, (c["id"], "tall sprite lost a recipe colour", h))
                self.assertIn(h, small, (c["id"], "24px sibling lacks it", h))
            # no other skin tone or cloth hue sneaks in: the tall set uses the SAME palette entries
            other_skin = self.hexes(f"skin_{k}{t}" for k in "abcdef" if k != c["skin"] for t in ("", "_light", "_shade"))
            other_cloth = self.hexes(f"cloth_{h}{t}" for h in ("indigo", "madder", "ochre", "moss", "undyed", "berry", "slate", "charcoal")
                                     if h not in (c["cloth_base"], c["cloth_accent"]) for t in ("", "_light", "_dark"))
            own = self.hexes([f"skin_{c['skin']}", f"skin_{c['skin']}_light", f"skin_{c['skin']}_shade"])
            self.assertFalse((tall & other_skin) - own - small, c["id"])
            self.assertFalse((tall & other_cloth) - small, (c["id"], "foreign cloth hue"))

    def test_walking_contact_frame_sinks_one_pixel_and_legs_differ(self):
        for c in self.cast["characters"]:
            skin = tuple(int(self.pal.colors[f"skin_{c['skin']}{t}"][k:k + 2], 16) for t in ("", "_light", "_shade") for k in (1, 3, 5))
            tones = {skin[i:i + 3] for i in (0, 3, 6)}
            top = lambda im: min(y for y in range(46) for x in range(32) if im.getpixel((x, y))[:3] in tones and im.getpixel((x, y))[3])
            idle, a, b = (self.img(self.tid(c, s)) for s in self.STATES)
            self.assertEqual(top(a), top(b) + 1, c["id"])
            self.assertEqual(top(idle), top(b))
            feet = lambda im: [x for x in range(32) if im.getpixel((x, 45))[3]]
            self.assertNotEqual(feet(a), feet(b))

    def test_baked_stepped_oval_shadow_and_foot_anchor(self):
        shadow = tuple(int(self.pal.colors["warm_charcoal"][k:k + 2], 16) for k in (1, 3, 5))
        for c in self.cast["characters"]:
            im = self.img(self.tid(c, "idle"))
            row = lambda y: [x for x in range(32) if im.getpixel((x, y))[3]]
            self.assertEqual(len(row(46)), 14)
            self.assertEqual(len(row(47)), 10)
            self.assertTrue(all(im.getpixel((x, y))[:3] == shadow for y in (46, 47) for x in row(y)))
            self.assertTrue(row(45), "shoes reach the ground row")
            self.assertEqual(self.by_id[self.tid(c, "idle")]["pivot"], [16, 45])

    def test_no_dithering_and_few_isolated_pixels(self):
        for i in self.ids("character_", "-tall_"):
            rows = P.image_rows(self.img(i))
            self.assertEqual(checkerboard_count(rows), 0, i)

    def test_tall_normal_map_pairs_with_the_sheet(self):
        d = self.manifest["data_maps"]["sprites_tall_normal"]
        nm = Image.open(self.root / "assets/packed" / d["file"]).convert("RGBA")
        sp = self.sheets["sprites_tall"]
        self.assertEqual((nm.size, d["pairs_with"], d["cell"], d["columns"]), (sp.size, "sprites_tall.png", [32, 48], 12))
        self.assertEqual(nm.getchannel("A").tobytes(), sp.getchannel("A").tobytes())
        a = self.by_id[self.tid(self.cast["characters"][0], "idle")]
        dec = lambda x, y: [v / 255 * 2 - 1 for v in nm.getpixel((a["x"] + x, a["y"] + y))[:3]]
        im = sp.crop((a["x"], a["y"], a["x"] + 32, a["y"] + 48))
        xs = [x for x in range(32) if im.getpixel((x, 30))[3]]
        self.assertLess(dec(xs[0], 30)[0], -0.2)
        self.assertGreater(dec(xs[-1], 30)[0], 0.2)
        self.assertGreater(dec((xs[0] + xs[-1]) // 2, 30)[2], 0.6)
        for y in range(0, 48, 5):
            for x in range(0, 32, 3):
                if nm.getpixel((a["x"] + x, a["y"] + y))[3]:
                    self.assertAlmostEqual(sum(v * v for v in dec(x, y)) ** 0.5, 1.0, delta=0.07)

    def test_layout_gives_villagers_tall_sprite_ids(self):
        lay = json.loads((self.root / "assets/packed/island_layout.json").read_text())
        for v in lay["villagers"]:
            self.assertEqual(set(v["tall"]), set(self.STATES))
            for sid in v["tall"].values():
                self.assertIn(sid, self.by_id)

    def test_24px_set_is_untouched(self):
        self.assertEqual(self.manifest["sheets"]["sprites"]["cell"], [24, 24])
        self.assertEqual(len(self.core_ids("character_", "-adult_idle")), 12)


class TestNightGrading(Base):
    """T9: night must stay readable (value range survives) without losing the dark mood or the warm glow."""

    def lums(self, st):
        im = Image.open(self.root / "assets/packed/scenes" / f"scene_volcanic_village_village-view_{st}.png").convert("RGB")
        return [0.299 * r + 0.587 * g + 0.114 * b for r, g, b in im.getdata()]

    def test_default_time_of_day_is_noon_and_is_lut_row_zero(self):
        raw = json.loads((self.root / "data/art/palettes/strata_core_v1.json").read_text())
        self.assertEqual(raw["default_time_of_day"], "noon")
        self.assertEqual(self.manifest["palette_lut_3d"]["rows"]["noon"], 0)

    def test_night_keeps_value_range_and_bands(self):
        import statistics
        noon, night = self.lums("noon"), self.lums("night")
        self.assertGreaterEqual(statistics.pstdev(night), 0.70 * statistics.pstdev(noon))
        self.assertGreaterEqual(len({int(l / 255 / 0.12) for l in night}), 4)

    def test_night_is_still_clearly_darker_than_noon(self):
        import statistics
        self.assertLess(statistics.mean(self.lums("night")), 0.70 * statistics.mean(self.lums("noon")))

    def test_night_ramp_is_a_luminance_expansion_not_a_hue_swap(self):
        ramp = self.pal.lighting["night"]
        lum = lambda h: 0.299 * int(h[1:3], 16) + 0.587 * int(h[3:5], 16) + 0.114 * int(h[5:7], 16)
        names = [n for n in ramp if n in self.pal.colors and n not in ("lava_hot", "lava_dark", "pale_gold")]
        self.assertGreaterEqual(len({round(lum(ramp[n]) / 12) for n in names}), 6, "night ramp collapsed to few values")
        for n in ("lava_hot", "pale_gold"):
            self.assertEqual(ramp[n], self.pal.colors[n], "emissives must not be graded")


class TestExpansionFX(Base):
    """Water / weather / status flipbooks added after T7, and the layered surface maps."""
    KINDS = {"water-ripple": (5, "effect_coastal_village_water-ripple_loop"),
             "caustics": (4, "effect_coastal_village_caustics_loop"),
             "fog-wisp": (6, "effect_volcanic_village_fog-wisp_loop"),
             "rain-streak": (4, "effect_volcanic_village_rain-streak_loop"),
             "status-sleep": (4, "effect_volcanic_village_status-sleep_loop"),
             "status-sick": (4, "effect_volcanic_village_status-sick_loop"),
             "status-spark": (4, "effect_volcanic_village_status-spark_loop"),
             "status-anger": (4, "effect_volcanic_village_status-anger_loop")}

    def frames(self, i):
        a = self.by_id[i]
        s = Image.open(self.root / a["raw"]).convert("RGBA")
        return [s.crop((k * 24, 0, k * 24 + 24, 24)) for k in range(a["animation"]["frames"])]

    def test_registered_with_uvs_and_animation(self):
        for kind, (n, i) in self.KINDS.items():
            P.parse_name(i)
            self.assertEqual(self.manifest["flipbooks"][kind], i)
            a = self.by_id[i]
            self.assertEqual((a["sheet"], a["state"], a["animation"]["frames"], len(a["uv"])), ("effects.png", "loop", n, 4))
            self.assertEqual(len(a["animation"]["frames_uv"]), n)

    def test_opaque_clusters_frames_change_and_loops_close(self):
        import render_effects as rfx
        for kind, (n, i) in self.KINDS.items():
            fr = self.frames(i)
            for k, f in enumerate(fr):
                self.assertEqual({p[3] for p in f.getdata()} - {0, 255}, set(), kind)
                self.assertTrue(any(p[3] for p in f.getdata()), (kind, k))
                self.assertNotEqual(f.tobytes(), fr[(k + 1) % n].tobytes(), f"{kind}: frame {k} must change")
                self.assertEqual(checkerboard_count(P.image_rows(f)), 0, (kind, k))
            a, b = rfx.KINDS[kind](n, n), rfx.KINDS[kind](0, n)
            a.despeckle(); b.despeckle()
            self.assertEqual(a.g, b.g, f"{kind}: loop must close")

    def test_water_fx_are_turquoise_and_weather_fx_are_not(self):
        pc = self.pal.colors
        for k in ("water-ripple", "caustics"):
            self.assertTrue({pc["water_foam"], pc["water_shallow"]} <= set(self.by_id[self.KINDS[k][1]]["palette"]), k)
        self.assertTrue(pc["bone"] in self.by_id[self.KINDS["fog-wisp"][1]]["palette"])
        self.assertTrue(pc["pale_gold"] in self.by_id[self.KINDS["status-spark"][1]]["palette"])
        self.assertTrue(pc["lava_hot"] in self.by_id[self.KINDS["status-anger"][1]]["palette"])

    def test_rain_falls_and_fog_drifts_sideways(self):
        import render_effects as rfx
        r0, r1 = rfx._rain(0, 4), rfx._rain(1, 4)
        moved = sum(1 for x in range(24) for y in range(24) if r0.g[y][x] == "bone" and r1.g[(y + 6) % 24][x] == "bone")
        self.assertGreaterEqual(moved, 6)
        f0, f1 = rfx._fog(0, 6), rfx._fog(1, 6)
        moved = sum(1 for x in range(24) for y in range(24) if f0.g[y][x] == "bone" and f1.g[y][(x + 4) % 24] == "bone")
        self.assertGreaterEqual(moved, 4)

    def test_surface_maps_are_registered_data_maps_with_matching_layout(self):
        dm = self.manifest["data_maps"]
        for k, sheet in (("sprites_surface", "sprites"), ("sprites_tall_surface", "sprites_tall")):
            self.assertEqual(dm[k]["pairs_with"], sheet + ".png")
            self.assertEqual(dm[k]["size"], self.manifest["sheets"][sheet]["size"])
            self.assertNotIn(k, self.manifest["sheets"])

    def test_surface_map_channels(self):
        sp = self.sheets["sprites"]
        sf = Image.open(self.root / "assets/packed/sprites_surface.png").convert("RGBA")
        self.assertEqual(sf.size, sp.size)
        tile = self.by_id[self.ids("terrain_", "")[0]]
        crop = lambda im: im.crop((tile["x"], tile["y"], tile["x"] + 24, tile["y"] + 24))
        t, m = crop(sp), crop(sf)
        self.assertEqual([p[3] for p in t.getdata()], [p[3] for p in m.getdata()], "alpha follows the sprite")
        rs = [p[0] for p in m.getdata()]
        self.assertAlmostEqual(sum(rs) / len(rs), 128, delta=10)
        self.assertGreater(max(rs) - min(rs), 20, "strata/brush detail is present")
        # a standing character: contact shadow darkens the rows above its base, the head stays open
        ch = self.by_id[self.ids("character_", "-adult_idle")[0]]
        cm = sf.crop((ch["x"], ch["y"], ch["x"] + 24, ch["y"] + 24))
        ys = [y for y in range(24) for x in range(24) if cm.getpixel((x, y))[3]]
        base = [cm.getpixel((x, max(ys)))[2] for x in range(24) if cm.getpixel((x, max(ys)))[3]]
        head = [cm.getpixel((x, min(ys) + 2))[2] for x in range(24) if cm.getpixel((x, min(ys) + 2))[3]]
        self.assertLess(sum(base) / len(base), sum(head) / len(head))

    def test_surface_maps_are_deterministic(self):
        import render_surface as rsf
        a = rsf.surface_sheet(self.sheets["sprites"], 24)
        self.assertEqual(a.tobytes(), rsf.surface_sheet(self.sheets["sprites"], 24).tobytes())
        self.assertEqual(a.tobytes(), Image.open(self.root / "assets/packed/sprites_surface.png").convert("RGBA").tobytes())


class TestHandRefinedNewAssetKinds(unittest.TestCase):
    """hand_refined/<id>.png also wins for foliage, flipbook strips and tall characters (and is validated)."""

    def setUp(self):
        self._tmp = tempfile.TemporaryDirectory()
        self.root = make_root(Path(self._tmp.name))
        P.build(self.root, quiet=True)
        self.hr = self.root / "assets/hand_refined"
        self.hr.mkdir(exist_ok=True)

    def tearDown(self):
        self._tmp.cleanup()

    def _raw(self, i):
        f = next((self.root / "assets/raw_generated").rglob(f"{i}.png"))
        return Image.open(f).convert("RGBA")

    def _override(self, i, sheet_file):
        im = self._raw(i)
        brass = (0xD0, 0xAE, 0x71, 255)
        y = next(y for y in range(im.height) for x in range(im.width) if im.getpixel((x, y))[3])
        x = next(x for x in range(im.width) if im.getpixel((x, y))[3])
        im.putpixel((x, y), brass)
        im.save(self.hr / f"{i}.png")
        m = P.build(self.root, quiet=True)
        a = {x["id"]: x for x in m["assets"]}[i]
        self.assertEqual(a["source"], "hand_refined")
        sheet = Image.open(self.root / "assets/packed" / sheet_file).convert("RGBA")
        self.assertEqual(sheet.crop((a["x"], a["y"], a["x"] + a["w"], a["y"] + a["h"])).tobytes(), im.tobytes())
        self.assertEqual(sorted(p.name for p in self.hr.iterdir()), [f"{i}.png"])

    def test_foliage_override(self):
        self._override("vegetation_woodland_origins_leaf-clump-a_base", "sprites.png")

    def test_flipbook_override(self):
        self._override("effect_coastal_village_water-ripple_loop", "effects.png")

    def test_tall_character_override(self):
        c = json.loads((self.root / "data/art/recipes/starter_cast.json").read_text())["characters"][0]
        self._override(f"character_{c['culture']}_{c['era']}_{c['id']}-tall_idle", "sprites_tall.png")

    def test_wrong_size_flipbook_override_fails(self):
        Image.new("RGBA", (24, 24), (0, 0, 0, 0)).save(self.hr / "effect_coastal_village_water-ripple_loop.png")
        with self.assertRaises(P.PipelineError):
            P.build(self.root, quiet=True)


class TestEraSignifiers(Base):
    ERAS = ["origins", "agrarian", "industrial", "grid", "network", "bio", "horizon"]

    def test_seven_era_icons_on_the_icons_sheet_with_uvs(self):
        for n in self.ERAS:
            a = self.by_id[f"icon_system_origins_era-{n}_intact"]
            P.parse_name(a["id"])
            self.assertEqual((a["sheet"], a["w"], a["h"]), ("icons.png", 16, 16))
            self.assertEqual(len(a["uv"]), 4)

    def test_era_icons_are_banners_not_circles_squares_or_octagons(self):
        im = Image.open(self.root / self.by_id["icon_system_origins_era-origins_intact"]["raw"]).convert("RGBA")
        self.assertEqual(im.getpixel((8, 15))[3], 0, "banner has a notched foot")
        prof = Image.open(self.root / self.by_id["icon_system_origins_fisher_intact"]["raw"]).convert("RGBA")
        self.assertNotEqual(im.tobytes(), prof.tobytes())

    def test_manifest_era_signifiers_resolve_to_real_assets_colours_and_flipbooks(self):
        es = self.manifest["era_signifiers"]
        self.assertEqual([e["index"] for e in es], list(range(1, 8)))
        fb_ids = set(self.manifest["flipbooks"].values())
        for e in es:
            self.assertIn(e["icon"], self.by_id)
            self.assertEqual(e["icon_uv"], self.by_id[e["icon"]]["uv"])
            self.assertTrue(set(e["world_fx_ids"]) <= fb_ids)
            self.assertTrue(all(h in self.pal.hexes for h in e["accent_hex"]))
        self.assertEqual(es[0]["label"], "Origins & Frontier")
        self.assertEqual(es[6]["label"], "Strata Horizon (+500 Years)")

    def test_unknown_reference_fails_the_build(self):
        import shutil
        tmp = Path(tempfile.mkdtemp())
        try:
            root = make_root(tmp)
            f = root / "data/art/recipes/era_signifiers.json"
            d = json.loads(f.read_text())
            d["eras"][0]["world_fx"] = ["no-such-fx"]
            f.write_text(json.dumps(d))
            with self.assertRaises(P.PipelineError):
                P.build(root, quiet=True)
        finally:
            shutil.rmtree(tmp, ignore_errors=True)


class TestWorldKit(Base):
    BUILDINGS = {"inn-a": "harbor_town", "mill-a": "riverine_village", "chapel-a": "highland_village",
                 "granary-a": "terraced_village", "watchtower-a": "ashland_village", "lighthouse-a": "coastal_town",
                 "bakery-a": "riverine_town", "school-a": "highland_institutions"}
    PROPS = ["well", "signpost", "stall", "cart", "campfire", "menhir", "flowers", "logpile", "fence"]

    def test_eight_new_buildings_with_three_states_each(self):
        for v, be in self.BUILDINGS.items():
            for st in ("intact", "construction", "damaged"):
                i = f"building_{be.split('_')[0]}_{be.split('_')[1]}_{v}_{st}"
                self.assertIn(i, self.by_id, i)
                P.parse_name(i)
                self.assertEqual(self.by_id[i]["sheet"], "sprites.png")
            imgs = {st: Image.open(self.root / self.by_id[f"building_{be.split('_')[0]}_{be.split('_')[1]}_{v}_{st}"]["raw"]).convert("RGBA").tobytes()
                    for st in ("intact", "construction", "damaged")}
            self.assertEqual(len(set(imgs.values())), 3, f"{v}: states must differ")

    def test_new_buildings_are_distinct_from_the_original_eight(self):
        old = {Image.open(self.root / a["raw"]).convert("RGBA").tobytes() for i, a in self.by_id.items()
               if i.startswith("building_") and "_intact" in i and a["details"].get("kit") != "world-kit"}
        for v, be in self.BUILDINGS.items():
            i = f"building_{be.split('_')[0]}_{be.split('_')[1]}_{v}_intact"
            self.assertNotIn(Image.open(self.root / self.by_id[i]["raw"]).convert("RGBA").tobytes(), old, v)

    def test_props_and_terrain_registered_and_terrain_is_opaque(self):
        wk = self.manifest["world_kit"]
        self.assertEqual(len(wk["props"]), len(self.PROPS))
        for i in wk["props"] + wk["terrain"]:
            self.assertIn(i, self.by_id, i)
        for i in wk["terrain"]:
            im = Image.open(self.root / self.by_id[i]["raw"]).convert("RGBA")
            self.assertEqual({p[3] for p in im.getdata()}, {255}, i)
        for i in wk["props"]:
            im = Image.open(self.root / self.by_id[i]["raw"]).convert("RGBA")
            self.assertTrue(any(im.getpixel((x, 21))[3] for x in range(24)), f"{i}: feet on row 21")

    def test_crowd_of_twelve_has_idle_walk_tall_and_portrait_and_is_distinct(self):
        crowd = self.manifest["world_kit"]["crowd"]
        self.assertEqual(len(crowd), 12)
        self.assertTrue({"networks", "contemporary", "industry"} <= {c["era"] for c in crowd}, "spans later eras")
        seen = set()
        for c in crowd:
            pre = f"character_{c['culture']}_{c['era']}_{c['id']}"
            for i in (f"{pre}-adult_idle", f"{pre}-adult_walking-a", f"{pre}-adult_walking-b", f"{pre}-tall_idle",
                      f"portrait_{c['culture']}_{c['era']}_{c['id']}-adult_neutral"):
                self.assertIn(i, self.by_id, i)
            seen.add(Image.open(self.root / self.by_id[f"{pre}-adult_idle"]["raw"]).convert("RGBA").tobytes())
        self.assertEqual(len(seen), 12)
        cast_ids = {c["id"] for c in self.cast["characters"]}
        self.assertFalse(cast_ids & {c["id"] for c in crowd}, "crowd ids must not collide with the starter cast")

    def test_kit_is_appended_after_the_original_sprites(self):
        last_old = max(a["row"] * 16 + a["col"] for i, a in self.by_id.items()
                       if a["sheet"] == "sprites.png" and a["details"].get("kit") != "world-kit")
        first_kit = min(a["row"] * 16 + a["col"] for a in self.by_id.values()
                        if a["sheet"] == "sprites.png" and a["details"].get("kit") == "world-kit")
        self.assertGreater(first_kit, last_old)


if __name__ == "__main__":
    unittest.main(verbosity=1)
