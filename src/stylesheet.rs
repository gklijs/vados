//! The stylesheet `generate` publishes unless `includeDefaultCss` is false:
//! the Bulma modules vados's templates use, so pages load no stylesheet from
//! another site.
//!
//! `assets/bulma/bulma.min.css` is those modules compiled by Dart Sass with
//! Bulma's own colours (`npm run bulma` in `tests/browser` writes it). Of all
//! it holds, only the CSS variables Bulma derives from its named colours
//! depend on them, so a site's `colors` are put in by working those out the
//! way Bulma's Sass does (`utilities/css-variables.scss`), and replacing
//! their values in the theme rules. The browser tests check that the result
//! is byte for byte what Dart Sass makes with those colours.

use std::borrow::Cow;
use std::collections::HashMap;

/// Where the stylesheet is published, from the site root.
pub(crate) const STYLESHEET_PATH: &str = "/css/bulma.min.css";

/// The stylesheet with Bulma's own colours.
const STYLESHEET: &str = include_str!("../assets/bulma/bulma.min.css");

/// Whether `value` is a colour `colors` accepts: `#` and three or six hex
/// digits.
pub fn is_hex_color(value: &str) -> bool {
    value
        .strip_prefix('#')
        .is_some_and(|hex| matches!(hex.len(), 3 | 6) && hex.chars().all(|c| c.is_ascii_hexdigit()))
}

/// The stylesheet with these colours, given as `(name, value)` pairs of
/// Bulma's named colours already accepted by `is_hex_color`.
pub(crate) fn stylesheet(colors: &[(&str, &str)]) -> Cow<'static, str> {
    if colors.is_empty() {
        return Cow::Borrowed(STYLESHEET);
    }
    let mut light = HashMap::new();
    let mut dark = HashMap::new();
    for (name, value) in colors {
        let Some(rgb) = parse_hex(value) else {
            continue;
        };
        let palette = Palette::new(name, rgb);
        light.extend(palette.light);
        dark.extend(palette.dark);
    }
    Cow::Owned(recolour(STYLESHEET, &light, &dark))
}

/// Bulma's own named colours, as hue, saturation and lightness: what the
/// embedded stylesheet was compiled with.
pub(crate) const BULMA_COLORS: [(&str, [f64; 3]); 6] = [
    ("primary", [171.0, 100.0, 41.0]),
    ("link", [233.0, 100.0, 63.0]),
    ("info", [198.0, 100.0, 70.0]),
    ("success", [153.0, 53.0, 53.0]),
    ("warning", [42.0, 100.0, 53.0]),
    ("danger", [348.0, 100.0, 70.0]),
];

/// Red, green and blue, from 0 to 255 as Sass keeps them.
pub(crate) type Rgb = [f64; 3];

pub(crate) fn parse_hex(value: &str) -> Option<Rgb> {
    let hex = value.strip_prefix('#')?;
    let digits: Vec<u32> = hex.chars().map(|c| c.to_digit(16)).collect::<Option<_>>()?;
    let channels: Vec<u32> = match digits.len() {
        3 => digits.iter().map(|d| d * 17).collect(),
        6 => digits
            .chunks(2)
            .map(|pair| pair[0] * 16 + pair[1])
            .collect(),
        _ => return None,
    };
    Some([0, 1, 2].map(|i| f64::from(channels[i])))
}

/// The CSS variables Bulma derives from one named colour, by property, with
/// their values in the light theme (and the default, `:root`) and in the
/// dark theme. Only those whose value depends on the colour are here; the
/// rest only refer to these.
struct Palette {
    light: Vec<(String, String)>,
    dark: Vec<(String, String)>,
}

/// The digits naming Bulma's shades, lightest last.
const SHADES: [&str; 21] = [
    "00", "05", "10", "15", "20", "25", "30", "35", "40", "45", "50", "55", "60", "65", "70", "75",
    "80", "85", "90", "95", "100",
];

impl Palette {
    /// Bulma's `generate-color-palette` and `generate-on-scheme-colors` for
    /// a colour given without an invert, light or dark of its own.
    fn new(name: &str, rgb: Rgb) -> Palette {
        let property = |suffix: &str| format!("--bulma-{name}{suffix}");
        let var = |digits: &str| format!("var(--bulma-{name}-{digits}-l)");
        let (hue, saturation, lightness) = rgb_to_hsl(rgb);
        let h = hue.round();
        let s = saturation.round();
        let l = lightness.round();

        let mut light = vec![
            (property("-rgb"), rgb.map(number).join(", ")),
            (property("-h"), format!("{}deg", number(h))),
            (property("-s"), format!("{}%", number(s))),
            (property("-l"), format!("{}%", number(l))),
        ];

        // The shades: the colour's lightness, and every 5% from it.
        let l_base = (l % 10.0).round();
        let (l_0, l_5) = if less(l_base, 3.0) {
            (l_base, l_base + 5.0)
        } else if less(l_base, 8.0) {
            (l_base - 5.0, l_base)
        } else {
            (l_base - 10.0, l_base - 5.0)
        };
        let mut shades: Vec<f64> = Vec::new();
        for i in 0..10 {
            shades.push((l_0 + f64::from(i) * 10.0).max(0.0));
            shades.push(l_5 + f64::from(i) * 10.0);
        }
        shades.push((l_0 + 100.0).min(100.0));
        for (digits, shade) in SHADES.iter().zip(&shades) {
            light.push((
                property(&format!("-{digits}-l")),
                format!("{}%", number(*shade)),
            ));
        }

        // For each shade as a background, the shade text on it uses: the
        // first lighter one, or else the last darker one, with a contrast
        // above 7; or else the darkest or lightest.
        let luminance_of = |shade: f64| luminance(hsl_to_rgb(h, s, shade));
        let mut base_digits = "00";
        let mut inverts: Vec<(&str, &str)> = Vec::new();
        let set = |inverts: &mut Vec<(&'static str, &'static str)>, bg, fg| match inverts
            .iter_mut()
            .find(|(digits, _)| *digits == bg)
        {
            Some(entry) => entry.1 = fg,
            None => inverts.push((bg, fg)),
        };
        for (bg_digits, bg) in SHADES.iter().zip(&shades) {
            let bg_luminance = luminance_of(*bg);
            let bg_is_light = greater(bg_luminance, 0.55);
            if equal(*bg, l) {
                base_digits = bg_digits;
                set(
                    &mut inverts,
                    bg_digits,
                    if bg_is_light { "10" } else { "100" },
                );
            }
            let mut found = false;
            for (fg_digits, fg) in SHADES.iter().zip(&shades) {
                let fg_luminance = luminance_of(*fg);
                let lighter = greater(*fg, *bg);
                let ratio = if lighter {
                    (fg_luminance + 0.05) / (bg_luminance + 0.05)
                } else {
                    (bg_luminance + 0.05) / (fg_luminance + 0.05)
                };
                if greater(ratio, 7.0) && (!lighter || !found) {
                    set(&mut inverts, bg_digits, fg_digits);
                    found |= lighter;
                }
            }
            if !inverts.iter().any(|(digits, _)| digits == bg_digits) {
                set(
                    &mut inverts,
                    bg_digits,
                    if bg_is_light { "00" } else { "100" },
                );
            }
        }
        let invert_of = |bg: &str| {
            inverts
                .iter()
                .find(|(digits, _)| *digits == bg)
                .map_or("00", |(_, fg)| *fg)
        };
        for (bg, fg) in &inverts {
            light.push((property(&format!("-{bg}-invert-l")), var(fg)));
        }
        light.push((property("-invert-l"), var(invert_of(base_digits))));
        light.push((property("-light-invert-l"), var(invert_of("90"))));
        light.push((property("-dark-invert-l"), var(invert_of("10"))));

        let on_scheme = |scheme_main_l: f64| {
            let lightness = on_scheme_lightness(rgb, hsl_to_rgb(221.0, 14.0, scheme_main_l));
            (property("-on-scheme-l"), format!("{}%", number(lightness)))
        };
        light.push(on_scheme(100.0));
        Palette {
            light,
            dark: vec![on_scheme(9.0)],
        }
    }
}

/// The lightness of the colour Bulma uses for `color` as text on the
/// scheme's main colour: `color` made 5% lighter (on a darker main colour)
/// or darker, up to 21 times, until the contrast passes 5.
fn on_scheme_lightness(mut color: Rgb, scheme_main: Rgb) -> f64 {
    let bg = luminance(scheme_main);
    let mut fg = luminance(color);
    let lighter = greater(fg, bg);
    for _ in 0..=20 {
        let ratio = if lighter {
            (fg + 0.05) / (bg + 0.05)
        } else {
            (bg + 0.05) / (fg + 0.05)
        };
        if !greater(ratio, 5.0) {
            // As `color.adjust($lightness: ..., $space: hsl)` does it: to HSL
            // and back, unclamped, so past white or black the colour leaves
            // the sRGB gamut.
            let (hue, saturation, lightness) = rgb_to_hsl(color);
            let step = if lighter { 5.0 } else { -5.0 };
            color = hsl_to_rgb(hue, saturation, lightness + step);
            fg = luminance(color);
        }
    }
    rgb_to_hsl(color).2
}

/// Bulma's `bulmaColorLuminance`, which squares where WCAG raises to 2.4.
fn luminance(rgb: Rgb) -> f64 {
    let [r, g, b] = rgb.map(|channel| {
        let value = channel / 255.0;
        if less(value, 0.03928) {
            value / 12.92
        } else {
            let value = (value + 0.055) / 1.055;
            value * value
        }
    });
    r * 0.2126 + g * 0.7152 + b * 0.0722
}

// The colour conversions follow Dart Sass's own arithmetic step by step, so
// that values on a rounding edge come out the same.

/// Hue in degrees, saturation and lightness in percent, as Dart Sass converts
/// sRGB to HSL. A grey's hue is 0.
fn rgb_to_hsl(rgb: Rgb) -> (f64, f64, f64) {
    let [red, green, blue] = rgb.map(|channel| channel / 255.0);
    let max = red.max(green).max(blue);
    let min = red.min(green).min(blue);
    let delta = max - min;
    let mut hue = if max == min {
        0.0
    } else if max == red {
        60.0 * (green - blue) / delta + 360.0
    } else if max == green {
        60.0 * (blue - red) / delta + 120.0
    } else {
        60.0 * (red - green) / delta + 240.0
    };
    let lightness = (min + max) / 2.0;
    let mut saturation = if lightness == 0.0 || lightness == 1.0 {
        0.0
    } else {
        100.0 * (max - lightness) / lightness.min(1.0 - lightness)
    };
    if saturation < 0.0 {
        hue += 180.0;
        saturation = saturation.abs();
    }
    let hue = if equal(saturation, 0.0) {
        0.0
    } else {
        hue.rem_euclid(360.0)
    };
    (hue, saturation, lightness * 100.0)
}

/// sRGB from a hue in degrees and a saturation and lightness in percent, as
/// Dart Sass converts it, unclamped.
pub(crate) fn hsl_to_rgb(hue: f64, saturation: f64, lightness: f64) -> Rgb {
    let hue = (hue / 360.0).rem_euclid(1.0);
    let saturation = saturation / 100.0;
    let lightness = lightness / 100.0;
    let m2 = if lightness <= 0.5 {
        lightness * (saturation + 1.0)
    } else {
        lightness + saturation - lightness * saturation
    };
    let m1 = lightness * 2.0 - m2;
    let channel = |mut hue: f64| {
        if hue < 0.0 {
            hue += 1.0;
        }
        if hue > 1.0 {
            hue -= 1.0;
        }
        if hue < 0.16666666666666666 {
            m1 + (m2 - m1) * hue * 6.0
        } else if hue < 0.5 {
            m2
        } else if hue < 0.6666666666666666 {
            m1 + (m2 - m1) * (0.6666666666666666 - hue) * 6.0
        } else {
            m1
        }
    };
    [
        channel(hue + 0.3333333333333333) * 255.0,
        channel(hue) * 255.0,
        channel(hue - 0.3333333333333333) * 255.0,
    ]
}

/// Sass's `==` on numbers: equal within its precision of ten decimals.
fn equal(a: f64, b: f64) -> bool {
    a == b || ((a - b).abs() <= 1e-11 && (a * 1e11).round() == (b * 1e11).round())
}

/// Sass's `>` on numbers.
fn greater(a: f64, b: f64) -> bool {
    a > b && !equal(a, b)
}

/// Sass's `<` on numbers.
fn less(a: f64, b: f64) -> bool {
    a < b && !equal(a, b)
}

/// A number as Sass writes it: at most ten decimals, without trailing zeros.
fn number(value: f64) -> String {
    let text = format!("{value:.10}");
    let text = text.trim_end_matches('0').trim_end_matches('.');
    match text {
        "-0" => String::from("0"),
        text => text.to_string(),
    }
}

/// `css` with the values of the properties in `light` and `dark` replaced in
/// the rules that set Bulma's theme variables: `:root`, and the rules for a
/// theme (`[data-theme=dark]`, `.theme-light`), at the top level or in a
/// colour-scheme media query. `dark` applies in the dark ones.
fn recolour(css: &str, light: &HashMap<String, String>, dark: &HashMap<String, String>) -> String {
    let mut out = String::with_capacity(css.len());
    // The preludes of the open blocks, outermost first.
    let mut open: Vec<&str> = Vec::new();
    let mut start = 0;
    let mut quote: Option<char> = None;
    for (i, c) in css.char_indices() {
        if let Some(q) = quote {
            if c == q {
                quote = None;
            }
            continue;
        }
        match c {
            '"' | '\'' => quote = Some(c),
            '{' => {
                out.push_str(&css[start..=i]);
                open.push(css[start..i].trim());
                start = i + 1;
            }
            '}' => {
                let body = &css[start..i];
                let selector = open.pop().unwrap_or_default();
                if selector.contains(":root") || selector.contains("theme") {
                    let is_dark =
                        selector.contains("dark") || open.iter().any(|p| p.contains("dark"));
                    out.push_str(&replace_values(body, if is_dark { dark } else { light }));
                } else {
                    out.push_str(body);
                }
                out.push('}');
                start = i + 1;
            }
            _ => {}
        }
    }
    out.push_str(&css[start..]);
    out
}

/// A block of declarations with the values of those in `values` replaced.
fn replace_values(body: &str, values: &HashMap<String, String>) -> String {
    body.split(';')
        .map(|declaration| {
            match declaration
                .split_once(':')
                .and_then(|(property, _)| Some((property, values.get(property)?)))
            {
                Some((property, value)) => Cow::Owned(format!("{property}:{value}")),
                None => Cow::Borrowed(declaration),
            }
        })
        .collect::<Vec<_>>()
        .join(";")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours_are_hex_with_three_or_six_digits() {
        for valid in ["#00796b", "#FFF", "#abc123"] {
            assert!(is_hex_color(valid), "{valid}");
        }
        for invalid in [
            "00796b",
            "#00796",
            "#00796b80",
            "red",
            "#ggg",
            "#fff; }",
            "",
        ] {
            assert!(!is_hex_color(invalid), "{invalid}");
        }
        assert_eq!(parse_hex("#fff"), parse_hex("#ffffff"));
    }

    fn values(css: &str, property: &str) -> Vec<String> {
        css.split(&format!("{property}:"))
            .skip(1)
            .map(|rest| rest.split([';', '}']).next().unwrap().to_string())
            .collect()
    }

    #[test]
    fn bulmas_own_colours_give_the_compiled_stylesheet_back() {
        // Bulma's defaults are what the stylesheet was compiled with, so
        // putting them in again must change nothing at all.
        let mut light = HashMap::new();
        let mut dark = HashMap::new();
        for (name, [h, s, l]) in BULMA_COLORS {
            let palette = Palette::new(name, hsl_to_rgb(h, s, l));
            light.extend(palette.light);
            dark.extend(palette.dark);
        }
        assert!(recolour(STYLESHEET, &light, &dark) == STYLESHEET);
    }

    #[test]
    fn a_site_colour_is_worked_out_as_dart_sass_does() {
        // What Dart Sass 1.109 compiles Bulma 1.0.4 to with these colours.
        let css = stylesheet(&[
            ("primary", "#00796b"),
            ("link", "#0a0a0a"),
            ("info", "#808080"),
        ]);
        assert_eq!(values(&css, "--bulma-primary-rgb")[0], "0, 121, 107");
        assert_eq!(values(&css, "--bulma-primary-h")[0], "173deg");
        assert_eq!(values(&css, "--bulma-primary-l")[0], "24%");
        assert_eq!(
            values(&css, "--bulma-link-invert-l")[0],
            "var(--bulma-link-60-l)"
        );
        assert_eq!(values(&css, "--bulma-link-on-scheme-l")[0], "3.9215686275%");
        assert_eq!(values(&css, "--bulma-info-h")[0], "0deg");
        assert_eq!(
            values(&css, "--bulma-info-invert-l")[0],
            "var(--bulma-info-100-l)"
        );
        assert_eq!(
            values(&css, "--bulma-info-on-scheme-l")[0],
            "35.1960784314%"
        );
        // The light value in `:root` and the light theme, the dark one in
        // the dark theme.
        let on_scheme = values(&css, "--bulma-primary-on-scheme-l");
        assert_eq!(on_scheme.len(), 5);
        assert_eq!(on_scheme.iter().filter(|v| **v == on_scheme[0]).count(), 3);
        // A colour left out keeps Bulma's.
        assert_eq!(
            values(&css, "--bulma-success-h"),
            values(STYLESHEET, "--bulma-success-h")
        );
    }

    #[test]
    fn without_colours_the_stylesheet_is_as_compiled() {
        assert!(matches!(stylesheet(&[]), Cow::Borrowed(_)));
    }

    #[test]
    fn the_stylesheet_has_every_class_vados_uses() {
        for class in crate::bulma_modules::module_classes() {
            let class = class.replace('#', "2");
            assert!(STYLESHEET.contains(&format!(".{class}")), "no .{class}");
        }
    }

    #[test]
    fn numbers_are_written_as_sass_writes_them() {
        assert_eq!(number(41.0), "41");
        assert_eq!(number(177.735), "177.735");
        assert_eq!(number(1.0 / 3.0), "0.3333333333");
        assert_eq!(number(-0.0), "0");
        assert!(equal(22.5, 22.499999999999993));
        assert!(!greater(5.000000000001, 5.0));
        assert!(greater(5.0001, 5.0));
    }
}
