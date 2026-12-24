//! scale — resize a picture smoothly.
//!
//! Slint's software renderer picks the nearest pixel when it scales, which
//! leaves small icons with ragged edges. So every icon is brought to exactly
//! the size it has on screen here, and Slint only copies it.

/// Resize a square picture of premultiplied RGBA pixels from `from` to `to`
/// pixels a side, weighing in every source pixel (bicubic).
pub fn resize(px: &[u8], from: u32, to: u32) -> Vec<u8> {
    if from == to || from == 0 || to == 0 {
        return px.to_vec();
    }
    let (from, to) = (from as usize, to as usize);
    let weights = weights(from, to);
    let source: Vec<f32> = px.iter().map(|&v| v as f32).collect();
    // Columns first, then rows.
    let narrow = pass(&source, from, from, &weights, |line, i| (line * from + i) * 4);
    let done = pass(&narrow, to, from, &weights, |line, i| (i * to + line) * 4);
    // `done` holds one column after the other: turn it back.
    let mut out = vec![0u8; to * to * 4];
    for x in 0..to {
        for y in 0..to {
            let (s, d) = ((x * to + y) * 4, (y * to + x) * 4);
            let alpha = done[s + 3].round().clamp(0.0, 255.0);
            for c in 0..3 {
                // The filter overshoots at hard edges, and a premultiplied
                // colour can't be brighter than its alpha.
                out[d + c] = done[s + c].round().clamp(0.0, alpha) as u8;
            }
            out[d + 3] = alpha as u8;
        }
    }
    out
}

/// Resize every one of `lines` lines of `length` pixels; `at` gives the index
/// of a pixel. The result has one line after the other.
fn pass(
    px: &[f32],
    lines: usize,
    length: usize,
    weights: &[(usize, Vec<f32>)],
    at: impl Fn(usize, usize) -> usize,
) -> Vec<f32> {
    debug_assert!(weights.iter().all(|(first, w)| first + w.len() <= length));
    let mut out = Vec::with_capacity(lines * weights.len() * 4);
    for line in 0..lines {
        for (first, w) in weights {
            for c in 0..4 {
                out.push(w.iter().enumerate().map(|(i, w)| px[at(line, first + i) + c] * w).sum());
            }
        }
    }
    out
}

/// For each target pixel: the first source pixel that counts and the share of
/// it and those after it.
fn weights(from: usize, to: usize) -> Vec<(usize, Vec<f32>)> {
    let ratio = from as f32 / to as f32;
    let spread = ratio.max(1.0); // when shrinking, look at all pixels covered
    (0..to)
        .map(|i| {
            let centre = (i as f32 + 0.5) * ratio;
            let first = (centre - 2.0 * spread).floor().max(0.0) as usize;
            let last = ((centre + 2.0 * spread).ceil() as usize).min(from);
            let w: Vec<f32> = (first..last).map(|s| cubic((s as f32 + 0.5 - centre) / spread)).collect();
            let sum: f32 = w.iter().sum();
            (first, w.into_iter().map(|v| v / sum).collect())
        })
        .collect()
}

fn cubic(x: f32) -> f32 {
    let x = x.abs();
    match x {
        _ if x < 1.0 => 1.5 * x * x * x - 2.5 * x * x + 1.0,
        _ if x < 2.0 => -0.5 * x * x * x + 2.5 * x * x - 4.0 * x + 2.0,
        _ => 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plain_colour_stays_plain() {
        let px = [40u8, 80, 120, 200].repeat(128 * 128);
        for to in [16, 25, 28, 45, 200] {
            assert_eq!(resize(&px, 128, to), [40u8, 80, 120, 200].repeat((to * to) as usize), "{to}");
        }
    }

    #[test]
    fn edges_are_smooth_and_stay_in_place() {
        // The left half opaque white, the right half empty.
        let row: Vec<u8> = (0..32).flat_map(|x| [if x < 16 { 255u8 } else { 0 }; 4]).collect();
        let out = resize(&row.repeat(32), 32, 25);
        let alpha: Vec<u8> = (0..25).map(|x| out[(12 * 25 + x) * 4 + 3]).collect();
        assert!(alpha[..11].iter().all(|&a| a > 240) && alpha[14..].iter().all(|&a| a < 15), "{alpha:?}");
        assert!((100..156).contains(&alpha[12]), "the edge falls in the middle of pixel 12: {alpha:?}");
        // Rows and columns aren't mixed up.
        assert!(out[3] > 240 && out[24 * 4 + 3] < 15 && out[24 * 25 * 4 + 3] > 240);
        // Never brighter than the alpha.
        assert!(out.chunks(4).all(|p| p[0] <= p[3]));
    }
}
