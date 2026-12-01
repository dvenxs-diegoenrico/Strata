#!/usr/bin/env python3
"""Tests for the STRATA art pipeline and the First Production Art Pack recipes.

    python3 tests/art/test_pipeline.py
Builds into temporary copies of data/art, so the repo's assets/ are never touched.
"""
import hashlib
import json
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
        base = self.ids("character_", "-adult_idle")
        self.assertEqual(len(base), 12)
        hashes = {sha(self.root / "assets/raw_generated/sprites" / f"{i}.png") for i in base}
        self.assertEqual(len(hashes), 12)
        ph = {sha(self.root / "assets/raw_generated/portraits" / f"{i}.png")
              for i in self.ids("portrait_", "-adult_neutral")}
        self.assertEqual(len(ph), 12)
        self.assertGreaterEqual(len({c["culture"] for c in self.cast["characters"]}), 5)
        self.assertGreaterEqual(len({c["era"] for c in self.cast["characters"]}), 3)

    def test_four_age_stages_for_three_test_characters(self):
        self.assertEqual(self.cast["age_stages"], ["youth", "adult", "middle_aged", "elder"])
        self.assertEqual(len(self.cast["age_showcase"]), 3)
        for cid in self.cast["age_showcase"]:
            for kind in ("character_", "portrait_"):
                got = [i for i in self.by_id if i.startswith(kind) and f"_{cid}-" in i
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
        houses = {i.split("_")[3] for i in self.ids("building_", "house-")}
        self.assertEqual(houses, {"house-a", "house-b", "house-c", "house-d"})
        for kind in ("market", "workshop", "farm", "civic"):
            self.assertTrue(self.ids("building_", f"{kind}-"), kind)

    def test_every_building_has_intact_construction_damaged_and_they_differ(self):
        variants = {tuple(i.split("_")[:4]) for i in self.ids("building_")}
        self.assertEqual(len(variants), 8)
        for v in variants:
            hs = []
            for st in ("intact", "construction", "damaged"):
                i = "_".join(v) + "_" + st
                self.assertIn(i, self.by_id)
                hs.append(sha(self.root / "assets/raw_generated/sprites" / f"{i}.png"))
            self.assertEqual(len(set(hs)), 3, v)

    def test_house_variants_have_distinct_silhouette_or_palette(self):
        hs = {sha(self.root / "assets/raw_generated/sprites" / f"{i}.png") for i in self.ids("building_", "house-") if i.endswith("intact")}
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
            src = Image.open(self.root / "assets/raw_generated" / a["sheet"][:-4] / f"{a['id']}.png").convert("RGBA")
            self.assertEqual(crop.tobytes(), src.tobytes(), a["id"])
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
        self.assertEqual(cats["building"], 24)
        self.assertEqual(cats["profession"], 12)
        self.assertEqual(cats["portrait"], 96 + 9)
        self.assertEqual(cats["character"], 12 + 9 + 48)
        self.assertEqual(cats["effect"], 3)
        self.assertEqual(self.manifest["scenes"].__len__(), 8)
        self.assertEqual(self.sheets["portraits"].size[0], 8 * 48)
        self.assertEqual(self.sheets["sprites"].size[0], 16 * 24)

    def test_build_is_deterministic(self):
        with tempfile.TemporaryDirectory() as t:
            r2 = make_root(Path(t))
            P.build(r2, quiet=True)
            for f in ("sprites.png", "portraits.png", "manifest.json"):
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
            self.assertEqual(len(hs), 5, c["id"])
        self.assertEqual(set(self.cast["actions"]), {"walking-a", "walking-b", "sleeping", "socializing"})

    def test_three_weather_overlays_are_sparse_and_transparent(self):
        eff = self.ids("effect_")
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


if __name__ == "__main__":
    unittest.main(verbosity=1)
