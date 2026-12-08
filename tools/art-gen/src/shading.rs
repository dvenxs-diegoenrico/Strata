//! Material -> darker partner colour for selective outlines (port of `shading.py`).

use crate::canvas::{name, Name};

pub fn dark_partner(n: &str) -> Name {
    let explicit = match n {
        "wood_light" => "wood_dark",
        "wood_mid" => "wood_dark",
        "wood_dark" => "ink",
        "thatch_mid" => "thatch_dark",
        "brass" => "thatch_dark",
        "thatch_dark" => "wood_dark",
        "pale_gold" => "brass",
        "rock_light" => "rock_dark",
        "rock_mid" => "rock_dark",
        "rock_dark" => "ink",
        "bone" => "dust",
        "dust" => "rock_mid",
        "ash_mid" => "ash_dark",
        "ash_dark" => "ink",
        "soft_black" => "ink",
        "warm_charcoal" => "ink",
        "parchment" => "plaster_shadow",
        "aged_paper" => "plaster_shadow",
        "plaster_shadow" => "dust",
        "terracotta" => "roof_dark",
        "roof_light" => "roof_dark",
        "roof_dark" => "ink",
        "leaf_light" => "leaf_dark",
        "leaf_mid" => "leaf_dark",
        "leaf_dark" => "ink",
        "grass_hi" => "grass_dark",
        "grass_light" => "grass_dark",
        "grass_mid" => "grass_dark",
        "grass_dark" => "ink",
        "hair_black" => "ink",
        "hair_brown" => "hair_black",
        "hair_auburn" => "hair_brown",
        "hair_blond" => "thatch_mid",
        "hair_gray" => "rock_light",
        "hair_white" => "dust",
        "lava_hot" => "terracotta",
        "terracotta_" => "roof_dark",
        "lava_dark" => "ink",
        "water_foam" => "water_shallow",
        "water_shallow" => "water_mid",
        "water_mid" => "water_deep",
        "water_deep" => "ink",
        "soil_light" => "soil_mid",
        "soil_mid" => "soil_dark",
        "soil_dark" => "ink",
        "sand_light" => "sand_mid",
        "sand_mid" => "sand_dark",
        "sand_dark" => "soil_mid",
        "road_light" => "road_mid",
        "road_mid" => "road_dark",
        "road_dark" => "ink",
        "berry" => "ink",
        _ => "",
    };
    if !explicit.is_empty() {
        return explicit;
    }
    if n.starts_with("skin_") {
        let k = n.split('_').nth(1).unwrap_or("");
        return if n.ends_with("_shade") {
            "ink"
        } else {
            name(&format!("skin_{k}_shade"))
        };
    }
    if n.starts_with("cloth_") {
        let hue = n.split('_').nth(1).unwrap_or("");
        return if n.ends_with("_dark") {
            "ink"
        } else {
            name(&format!("cloth_{hue}_dark"))
        };
    }
    "ink"
}
