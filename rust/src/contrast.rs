//! WCAG 2.x contrast helpers for wheel segment labels (port of
//! `src/utils/contrast.js`, issue #28). Colors are `0xRRGGBB` integers.

pub const WCAG_AA_NORMAL: f64 = 4.5;
pub const WCAG_AA_LARGE: f64 = 3.0;

const WHITE: u32 = 0xffffff;
const BLACK: u32 = 0x000000;

/// A segment as audited by [`audit_segment_contrast`].
#[derive(Debug, Clone, PartialEq)]
pub struct Segment {
    pub label: String,
    pub color: u32,
}

/// One contrast failure reported by [`audit_segment_contrast`].
#[derive(Debug, Clone, PartialEq)]
pub struct ContrastWarning {
    pub label: String,
    pub color: String,
    /// Ratio rounded to two decimals, as in the JS version.
    pub ratio: f64,
    pub message: String,
}

fn channel(c8: u32) -> f64 {
    let c = c8 as f64 / 255.0;
    if c <= 0.03928 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// WCAG relative luminance of a `0xRRGGBB` color, in `[0, 1]`.
pub fn relative_luminance(color: u32) -> f64 {
    let r = (color >> 16) & 0xff;
    let g = (color >> 8) & 0xff;
    let b = color & 0xff;
    0.2126 * channel(r) + 0.7152 * channel(g) + 0.0722 * channel(b)
}

/// WCAG contrast ratio between two colors, in `[1, 21]`. Symmetric in its arguments.
pub fn contrast_ratio(a: u32, b: u32) -> f64 {
    let la = relative_luminance(a);
    let lb = relative_luminance(b);
    let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

/// Black or white, whichever reads better on `background`.
pub fn best_text_color(background: u32) -> u32 {
    if contrast_ratio(background, WHITE) >= contrast_ratio(background, BLACK) {
        WHITE
    } else {
        BLACK
    }
}

/// Format as `#rrggbb`, masking to the low 24 bits.
pub fn to_css_hex(color: u32) -> String {
    format!("#{:06x}", color & 0xffffff)
}

/// Audit segments: each label is drawn in [`best_text_color`] of its segment.
/// Returns one warning per segment whose label contrast is below `min_ratio`.
pub fn audit_segment_contrast(segments: &[Segment], min_ratio: f64) -> Vec<ContrastWarning> {
    segments
        .iter()
        .filter_map(|segment| {
            let text = best_text_color(segment.color);
            let ratio = contrast_ratio(segment.color, text);
            if ratio >= min_ratio {
                return None;
            }
            let hex = to_css_hex(segment.color);
            Some(ContrastWarning {
                label: segment.label.clone(),
                color: hex.clone(),
                ratio: (ratio * 100.0).round() / 100.0,
                message: format!(
                    "Segment \"{}\" ({}) label contrast {:.2}:1 is below WCAG AA {}:1",
                    segment.label, hex, ratio, min_ratio
                ),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seg(label: &str, color: u32) -> Segment {
        Segment {
            label: label.to_string(),
            color,
        }
    }

    /// The default palette from `src/config/appConfig.js`.
    fn default_segments() -> Vec<Segment> {
        vec![
            seg("Haunted House", 0x1a0a00),
            seg("Pumpkin Patch", 0xff6600),
            seg("Witch's Brew", 0x4b0082),
            seg("Ghost Town", 0xcccccc),
            seg("Blood Moon", 0x8b0000),
            seg("Candy Corn", 0xffa500),
            seg("Black Cat", 0x0a0a0a),
            seg("Graveyard", 0x2f4f2f),
        ]
    }

    #[test]
    fn luminance_extremes() {
        assert_eq!(relative_luminance(0x000000), 0.0);
        assert!((relative_luminance(0xffffff) - 1.0).abs() < 1e-5);
    }

    #[test]
    fn black_on_white_is_21_and_symmetric() {
        assert!((contrast_ratio(0x000000, 0xffffff) - 21.0).abs() < 1e-5);
        assert!((contrast_ratio(0xffffff, 0x000000) - 21.0).abs() < 1e-5);
    }

    #[test]
    fn picks_dark_text_on_light_and_light_on_dark() {
        assert_eq!(best_text_color(0xcccccc), 0x000000);
        assert_eq!(best_text_color(0x0a0a0a), 0xffffff);
    }

    #[test]
    fn formats_css_hex() {
        assert_eq!(to_css_hex(0xff6600), "#ff6600");
        assert_eq!(to_css_hex(0x0a0a0a), "#0a0a0a");
        assert_eq!(to_css_hex(0x0100_0000 | 0x00ff00), "#00ff00");
    }

    #[test]
    fn flags_mid_grey_that_fails_strict_threshold() {
        let warnings = audit_segment_contrast(&[seg("Mid", 0x777777)], 7.0);
        assert_eq!(warnings.len(), 1);
        assert!(warnings[0].message.contains("Mid"));
        assert_eq!(warnings[0].color, "#777777");
    }

    #[test]
    fn default_palette_passes_wcag_aa() {
        assert!(audit_segment_contrast(&default_segments(), WCAG_AA_NORMAL).is_empty());
    }

    #[test]
    fn audit_message_matches_js_format() {
        let warnings = audit_segment_contrast(&[seg("Mid", 0x777777)], 7.0);
        assert!(warnings[0]
            .message
            .starts_with("Segment \"Mid\" (#777777) label contrast "));
        assert!(warnings[0].message.ends_with(":1 is below WCAG AA 7:1"));
    }
}
