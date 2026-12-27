//! Small native diagnostic overlay, drawn independently of the game palette.
use super::Resolution;
use crate::world::Node;

const GOLD: u32 = 0xffd480;
const INK: u32 = 0xfffcf0;

fn glyph(c: char) -> [u8; 7] {
    match c {
        '.' => [0, 0, 0, 0, 0, 6, 6],
        '_' => [0, 0, 0, 0, 0, 0, 31],
        '/' => [1, 1, 2, 4, 8, 16, 16],
        'Z' => [31, 1, 2, 4, 8, 16, 31],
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
        'A' => [14, 17, 17, 31, 17, 17, 17],
        'B' => [30, 17, 17, 30, 17, 17, 30],
        'D' => [30, 17, 17, 17, 17, 17, 30],
        'E' => [31, 16, 16, 30, 16, 16, 31],
        'G' => [14, 17, 16, 23, 17, 17, 14],
        'H' => [17, 17, 17, 31, 17, 17, 17],
        'J' => [7, 2, 2, 2, 2, 18, 12],
        'L' => [16, 16, 16, 16, 16, 16, 31],
        'M' => [17, 27, 21, 21, 17, 17, 17],
        'N' => [17, 25, 25, 21, 19, 19, 17],
        'O' => [14, 17, 17, 17, 17, 17, 14],
        'Q' => [14, 17, 17, 17, 21, 18, 13],
        'R' => [30, 17, 17, 30, 20, 18, 17],
        'U' => [17, 17, 17, 17, 17, 17, 14],
        'V' => [17, 17, 17, 17, 17, 10, 4],
        'W' => [17, 17, 17, 21, 21, 21, 10],
        _ => [0; 7],
    }
}

pub(super) fn draw(
    dst: &mut [u32],
    size: Resolution,
    node: Node,
    tick: u64,
    fps: u32,
    coverage: bool,
) {
    let (width, height) = size.size();
    let line = format!(
        "FPS {fps:>3}  TICK {tick:>5}  X {:>3}  Y {:>3}",
        node.x, node.y
    );
    let end = (36 + 12 * line.len()).min(width - 14);
    let top = if coverage { 52 } else { 14 };
    for y in top..top + 34 {
        for x in 14..end {
            let px = &mut dst[y * width + x];
            *px = if x < 17 {
                GOLD
            } else {
                0x10191d + ((*px & 0xf8f8f8) >> 3)
            };
        }
    }
    for (i, c) in line.chars().take((width - 50) / 12).enumerate() {
        let color = if c.is_ascii_digit() { INK } else { GOLD };
        for (row, bits) in glyph(c).into_iter().enumerate() {
            for bit in 0..5 {
                if bits & (16 >> bit) == 0 {
                    continue;
                }
                let pos = (top + 10 + row * 2) * width + 27 + i * 12 + bit * 2;
                dst[pos..pos + 2].fill(color);
                dst[pos + width..pos + width + 2].fill(color);
            }
        }
    }
    // A hollow four-arm reticle marks the sample point for X and Y.
    let center = height / 2 * width + width / 2;
    for offset in 4..=9 {
        for at in [
            center + offset,
            center - offset,
            center + offset * width,
            center - offset * width,
        ] {
            dst[at + width + 1] = 0x112023;
            dst[at] = INK;
        }
    }
}

pub(super) fn status(dst: &mut [u32], size: Resolution, line: &str) {
    if line.is_empty() {
        return;
    }
    let (width, height) = size.size();
    let top = height - 52;
    let end = (36 + line.len() * 12).min(width - 14);
    for row in top..top + 36 {
        for x in 14..end {
            let i = row * width + x;
            dst[i] = if x < 17 {
                GOLD
            } else {
                0x10191d + ((dst[i] & 0xf8f8f8) >> 3)
            };
        }
    }
    for (i, c) in line.chars().take((width - 50) / 12).enumerate() {
        let color = if c.is_ascii_digit() || i >= 44 {
            GOLD
        } else {
            INK
        };
        for (row, bits) in glyph(c).into_iter().enumerate() {
            for bit in 0..5 {
                if bits & (16 >> bit) != 0 {
                    let p = (top + 11 + row * 2) * width + 27 + i * 12 + bit * 2;
                    dst[p..p + 2].fill(color);
                    dst[p + width..p + width + 2].fill(color);
                }
            }
        }
    }
}

pub(super) fn coverage(dst: &mut [u32], size: Resolution, summary: &str, detail: &str) {
    let (w, h) = size.size();
    if w < 480 || h < 60 {
        return;
    }
    let width = 440;
    let x = (w - width) / 2;
    for y in 14..45 {
        dst[y * w + x..y * w + x + width].fill(0xff171627);
    }
    for (row, line) in [summary, detail].iter().enumerate() {
        let mut ink = if row == 0 { 0xffffe8be } else { 0xffb8d7dc };
        let mut col = 0;
        for word in line.split(' ') {
            ink = match word {
                "ART" => 0xffbde78e,
                "GOLD" => 0xffff5add,
                "TEMP" => 0xffffa244,
                "MISSING" => 0xffff6565,
                _ => ink,
            };
            for c in word.chars() {
                if col >= 70 {
                    break;
                }
                for (j, bits) in glyph(c.to_ascii_uppercase()).into_iter().enumerate() {
                    for k in 0..5 {
                        if bits & (16 >> k) != 0 {
                            dst[(20 + row * 12 + j) * w + x + 10 + col * 6 + k] = ink;
                        }
                    }
                }
                col += 1;
            }
            col += 1;
        }
    }
}

#[test]
fn fps_preserves_coverage_readout() {
    let size = Resolution::VGA;
    let (w, h) = size.size();
    let mut dst = vec![0; w * h];
    coverage(&mut dst, size, "ALL", "TERRAIN");
    let header = dst[..45 * w].to_vec();
    draw(&mut dst, size, Node { x: 1, y: 1 }, 42, 60, true);
    assert!(dst[..45 * w] == header);
    assert!(dst[45 * w..90 * w].contains(&GOLD));
}
