//! WCAG 2.x contrast helpers (port of `src/utils/contrast.js`).
//! Colors are `0xRRGGBB` numbers; bit ops follow JS `ToInt32` semantics.

use serde::Serialize;

pub const WCAG_AA_NORMAL: f64 = 4.5;
pub const WCAG_AA_LARGE: f64 = 3.0;

const WHITE: f64 = 16_777_215.0;
const BLACK: f64 = 0.0;

/// JS `ToInt32`.
fn to_i32(x: f64) -> i32 {
    if !x.is_finite() {
        return 0;
    }
    (x.trunc().rem_euclid(4_294_967_296.0) as u32) as i32
}

fn channel(c8: i32) -> f64 {
    let c = f64::from(c8) / 255.0;
    if c <= 0.03928 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

pub fn relative_luminance(color: f64) -> f64 {
    let c = to_i32(color);
    let (r, g, b) = ((c >> 16) & 0xff, (c >> 8) & 0xff, c & 0xff);
    0.2126 * channel(r) + 0.7152 * channel(g) + 0.0722 * channel(b)
}

pub fn contrast_ratio(a: f64, b: f64) -> f64 {
    let (la, lb) = (relative_luminance(a), relative_luminance(b));
    let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

/// Black or white, whichever reads better on `background`.
pub fn best_text_color(background: f64) -> f64 {
    if contrast_ratio(background, WHITE) >= contrast_ratio(background, BLACK) {
        WHITE
    } else {
        BLACK
    }
}

pub fn to_css_hex(color: f64) -> String {
    format!("#{:06x}", (to_i32(color) & 0xff_ffff) as u32)
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ContrastWarning {
    pub label: String,
    pub color: String,
    pub ratio: f64,
    pub message: String,
}

/// One warning per `(label, color)` whose best-text contrast is below `min_ratio`.
pub fn audit_segment_contrast(segments: &[(String, f64)], min_ratio: f64) -> Vec<ContrastWarning> {
    segments
        .iter()
        .filter_map(|(label, color)| {
            let text = best_text_color(*color);
            let ratio = contrast_ratio(*color, text);
            (ratio < min_ratio).then(|| ContrastWarning {
                label: label.clone(),
                color: to_css_hex(*color),
                ratio: (ratio * 100.0).round() / 100.0,
                message: format!(
                    "Segment \"{label}\" ({}) label contrast {ratio:.2}:1 is below WCAG AA {min_ratio}:1",
                    to_css_hex(*color)
                ),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn black_on_white_is_21() {
        assert!((contrast_ratio(0x00_0000 as f64, WHITE) - 21.0).abs() < 1e-9);
    }

    #[test]
    fn same_color_is_1() {
        assert!((contrast_ratio(255.0, 255.0) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn picks_readable_text() {
        assert_eq!(best_text_color(f64::from(0x0a_0a0a)), WHITE);
        assert_eq!(best_text_color(f64::from(0xcc_cccc)), BLACK);
    }

    #[test]
    fn css_hex_pads() {
        assert_eq!(to_css_hex(255.0), "#0000ff");
        assert_eq!(to_css_hex(f64::from(0xff_6600)), "#ff6600");
    }

    #[test]
    fn audit_flags_mid_tones_only() {
        // Best-of black/white always reaches ~4.58:1, so AA never warns; AAA (7) flags mid-tones.
        let segs = vec![
            ("dark".to_string(), 0.0),
            ("mid".to_string(), f64::from(0x77_7777)),
        ];
        let w = audit_segment_contrast(&segs, 7.0);
        assert_eq!(w.len(), 1);
        assert_eq!(w[0].label, "mid");
        assert!(w[0].message.contains("below WCAG AA 7:1"));
        assert!(audit_segment_contrast(&segs, WCAG_AA_NORMAL).is_empty());
    }
}
