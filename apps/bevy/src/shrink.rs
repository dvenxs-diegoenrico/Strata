//! The box filter that makes the HD textures small. `build.rs` runs it on `assets/hd/textures`, so
//! the game carries the small textures only; `hd2d` includes it again to test them.

/// Shrinks a square RGBA8 image by a whole factor, averaging each block of texels.
pub fn shrink(rgba: &[u8], size: u32, target: u32) -> Vec<u8> {
    let factor = (size / target.max(1)).max(1);
    let out = (size / factor) as usize;
    let mut data = Vec::with_capacity(out * out * 4);
    for y in 0..out {
        for x in 0..out {
            let mut sum = [0u32; 4];
            for dy in 0..factor as usize {
                for dx in 0..factor as usize {
                    let at =
                        ((y * factor as usize + dy) * size as usize + x * factor as usize + dx) * 4;
                    for (channel, total) in sum.iter_mut().enumerate() {
                        *total += u32::from(rgba[at + channel]);
                    }
                }
            }
            let n = factor * factor;
            data.extend(sum.iter().map(|total| ((total + n / 2) / n) as u8));
        }
    }
    data
}
