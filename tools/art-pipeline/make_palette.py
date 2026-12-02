"""Regenerates data/art/palettes/strata_core_v1.json (UI tokens = Art Bible §04; the rest are our ramps).

    python3 tools/art-pipeline/make_palette.py
"""
import json
from pathlib import Path

OUT = Path(__file__).resolve().parents[2] / "data/art/palettes/strata_core_v1.json"
ui = {  # Art Bible §04 (verbatim)
 "ink":"#171916","soft_black":"#242722","warm_charcoal":"#343832","parchment":"#E7DDC9",
 "aged_paper":"#CFC0A5","dust":"#A7A28E","forest":"#68765B","deep_forest":"#405443",
 "terracotta":"#B65A3C","muted_blue":"#54758A","brass":"#D0AE71","pale_gold":"#E4C98D",
 "berry":"#8A5362","bone":"#F2EBDD"}
world = {
 "water_deep":"#2F4A5C","water_mid":"#3E6277","water_shallow":"#6C93A3","water_foam":"#C9DAD6",
 "grass_dark":"#4F6347","grass_mid":"#68765B","grass_light":"#8B9A6B","grass_hi":"#A9B57F",
 "leaf_dark":"#2E4034","leaf_mid":"#405443","leaf_light":"#5A7350",
 "sand_dark":"#B79F78","sand_mid":"#D2BC8D","sand_light":"#E4D3A8",
 "soil_dark":"#4A3426","soil_mid":"#6B4A34","soil_light":"#8A6446",
 "rock_dark":"#4A4D49","rock_mid":"#6F716A","rock_light":"#9A9A8E",
 "ash_dark":"#2B2A28","ash_mid":"#4A4743","lava_dark":"#8A3A26","lava_hot":"#E08A4A",
 "wood_dark":"#4B3626","wood_mid":"#7A5A3C","wood_light":"#A47E52",
 "thatch_dark":"#8A7040","thatch_mid":"#B59A5C",
 "plaster_shadow":"#B8AC92",
 "roof_dark":"#8A3F2A","roof_light":"#C97A57",
 "road_dark":"#6B5F4C","road_mid":"#8E8068","road_light":"#B0A283",
 "window_glass":"#7FA3B0","window_glass_lo":"#5F8797"}
skin = {}
for k,(b,s,l) in {"a":("#F1CFA9","#D2A47F","#F8E2C6"),"b":("#E0B088","#BC8660","#EDC9A6"),
  "c":("#C58E63","#9E6B45","#D6A983"),"d":("#A06E48","#7D5035","#B58662"),
  "e":("#7A4F34","#5A3624","#92664A"),"f":("#5A3A28","#402719","#70503C")}.items():
    skin[f"skin_{k}_light"]=l; skin[f"skin_{k}"]=b; skin[f"skin_{k}_shade"]=s
hair = {"hair_black":"#1B1612","hair_brown":"#3D2A1E","hair_auburn":"#6B3A24",
        "hair_blond":"#B8934F","hair_gray":"#A7A28E","hair_white":"#E7DDC9"}
cloth = {}
for k,(l,m,d) in {"indigo":("#4A6A88","#34506A","#243A4E"),"madder":("#C06A54","#A04A38","#783428"),
  "ochre":("#D4B060","#C09A48","#946F2E"),"moss":("#7E8C6E","#68765B","#4C5A44"),
  "undyed":("#E4D9C0","#D8CCB0","#B8AC92"),"berry":("#A66F7C","#8A5362","#64394A"),
  "slate":("#6C8FA4","#54758A","#3E586A"),"charcoal":("#4A4E48","#343832","#242722")}.items():
    cloth[f"cloth_{k}_light"]=l; cloth[f"cloth_{k}"]=m; cloth[f"cloth_{k}_dark"]=d
colors = {}
for g in (ui,world,skin,hair,cloth): colors.update(g)
hexes=[v for v in colors.values()]
assert all(len(v)==7 and v==v.upper() for v in hexes)
out={"id":"strata_core_v1","version":1,
 "notes":"UI tokens follow Visual Art Bible §04. World/character ramps are production starting points; light comes from the top-left. Every pixel in every generated or hand-refined asset must be one of these hex values (or fully transparent).",
 "transparent":"#00000000",
 "groups":{"ui":list(ui),"world":list(world),"skin":list(skin),"hair":list(hair),"cloth":list(cloth)},
 "ramps":{
  "water":["water_deep","water_mid","water_shallow","water_foam"],
  "grass":["grass_dark","grass_mid","grass_light","grass_hi"],
  "forest":["leaf_dark","leaf_mid","leaf_light"],
  "sand":["sand_dark","sand_mid","sand_light"],
  "soil":["soil_dark","soil_mid","soil_light"],
  "rock":["rock_dark","rock_mid","rock_light","bone"],
  "volcanic":["ash_dark","ash_mid","lava_dark","terracotta","lava_hot"],
  "wood":["wood_dark","wood_mid","wood_light"],
  "thatch":["thatch_dark","thatch_mid","brass"],
  "roof_tile":["roof_dark","terracotta","roof_light"],
  "plaster":["plaster_shadow","aged_paper","parchment"],
  "road":["road_dark","road_mid","road_light"]},
 "colors":colors}
# ---- lighting ramps (time of day): explicit palette members, hue-shifted not just darkened
def rgb(h): return tuple(int(h[i:i+2],16) for i in (1,3,5))
def hexc(c): return "#%02X%02X%02X"%tuple(max(0,min(255,int(round(v)))) for v in c)
def mix(a,b,k): return tuple(a[i]*(1-k)+b[i]*k for i in range(3))
# T9: (channel multiply, tint colour, tint strength). Night used to crush everything into one dark blue (value stdev 34 vs
# noon 50). It now tints more gently and then EXPANDS VALUE: CONTRAST = (pivot luma, gain, floor luma). Contrast is applied to
# luminance only (rgb scaled by L'/L), so hue and chroma ratio survive: no neon blues, but dark darker and light lighter.
GRADE={"dawn":((1.0,0.97,1.0),(240,170,165),0.13),
       "sunset":((1.0,0.90,0.80),(232,128,58),0.20),
       "night":((0.70,0.76,0.95),(46,72,134),0.14)}
CONTRAST={"dawn":(120,1.05,18),"sunset":(118,1.14,24),"night":(110,1.5,12)}
EMIS={"lava_hot","pale_gold","lava_dark"}
lit={}
for st,(m,tint,k) in GRADE.items():
    lit[st]={}
    for n,h in colors.items():
        c=rgb(h)
        if st=="night" and n in EMIS: lit[st][n]=h; continue
        if st=="night" and n=="window_glass": lit[st][n]=colors["pale_gold"]; continue   # lit windows: 2x2 warm clusters
        if st=="night" and n=="window_glass_lo": lit[st][n]=colors["brass"]; continue
        base=tuple(c[i]*m[i] for i in range(3))
        # shadows lean cool, highlights keep warmth: weaker tint on bright colours
        lum=(0.3*c[0]+0.59*c[1]+0.11*c[2])/255
        kk=k*(1.15-0.5*lum) if st!="night" else k*(1.1-0.3*lum)
        col=mix(base,tint,kk)
        piv,gain,floor=CONTRAST[st]
        L=0.299*col[0]+0.587*col[1]+0.114*col[2]
        L2=max(floor,piv+(L-piv)*gain)                    # luminance-only contrast
        f=L2/max(L,1e-6)
        lit[st][n]=hexc(tuple(v*f for v in col))
out["lighting"]=lit
out["default_time_of_day"]="noon"   # T9: viewers must load in Noon (palette_lut_3d row 0)
json.dump(out,open(OUT,"w"),indent=1)
print(len(colors),"colors")
