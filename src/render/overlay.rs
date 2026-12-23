//! Small native diagnostic overlay, drawn independently of the game palette.
use super::{HEIGHT, WIDTH};
use crate::world::Node;

const GOLD: u32 = 0xffd480;
const INK: u32 = 0xfffcf0;

fn glyph(c: char) -> [u8; 7] {
    match c {
        '0' => [14, 17, 19, 21, 25, 17, 14],
        '1' => [4, 12, 4, 4, 4, 4, 14],
        '2' => [14, 17, 1, 2, 4, 8, 31],
        '3' => [30, 1, 1, 14, 1, 1, 30],
        '4' => [2, 6, 10, 18, 31, 2, 2],
        '5' => [31, 16, 16, 30, 1, 1, 30],
        '6' => [14, 16, 16, 30, 17, 17, 14],
        '7' => [31, 1, 2, 4, 8, 8, 8],
        '8' => [14, 17, 17, 14, 17, 17, 14],
        '9' => [14, 17, 17, 15, 1, 1, 14],
        'F' => [31, 16, 16, 30, 16, 16, 16],
        'P' => [30, 17, 17, 30, 16, 16, 16],
        'S' => [15, 16, 16, 14, 1, 1, 30],
        'T' => [31, 4, 4, 4, 4, 4, 4],
        'I' => [14, 4, 4, 4, 4, 4, 14],
        'C' => [14, 17, 16, 16, 16, 17, 14],
        'K' => [17, 18, 20, 24, 20, 18, 17],
        'X' => [17, 17, 10, 4, 10, 17, 17],
        'Y' => [17, 17, 10, 4, 4, 4, 4],
        _ => [0; 7],
    }
}

pub(super) fn draw(dst: &mut [u32], node: Node, tick: u64, fps: u32) {
    let line = format!(
        "FPS {fps:>3}  TICK {tick:>5}  X {:>3}  Y {:>3}",
        node.x, node.y
    );
    let end = 36 + 12 * line.len();
    for y in 14..48 {
        for x in 14..end {
            let px = &mut dst[y * WIDTH + x];
            *px = if x < 17 {
                GOLD
            } else {
                0x10191d + ((*px & 0xf8f8f8) >> 3)
            };
        }
    }
    for (i, c) in line.chars().enumerate() {
        let color = if c.is_ascii_digit() { INK } else { GOLD };
        for (row, bits) in glyph(c).into_iter().enumerate() {
            for bit in 0..5 {
                if bits & (16 >> bit) == 0 {
                    continue;
                }
                let pos = (24 + row * 2) * WIDTH + 27 + i * 12 + bit * 2;
                dst[pos..pos + 2].fill(color);
                dst[pos + WIDTH..pos + WIDTH + 2].fill(color);
            }
        }
    }
    // A hollow four-arm reticle marks the sample point for X and Y.
    let center = HEIGHT / 2 * WIDTH + WIDTH / 2;
    for offset in 4..=9 {
        for at in [
            center + offset,
            center - offset,
            center + offset * WIDTH,
            center - offset * WIDTH,
        ] {
            dst[at + WIDTH + 1] = 0x112023;
            dst[at] = INK;
        }
    }
}
