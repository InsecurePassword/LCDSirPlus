//! Compact deterministic 3x5 bitmap font, ported glyph-for-glyph from the
//! Original Go implementation renderer (`internal/render/font.go`). Unsupported runes render
//! as '?'.

type Glyph = [u8; 5];

fn font(r: char) -> Option<Glyph> {
    Some(match r {
        ' ' => [0, 0, 0, 0, 0],
        '0' => [7, 5, 5, 5, 7],
        '1' => [2, 6, 2, 2, 7],
        '2' => [7, 1, 7, 4, 7],
        '3' => [7, 1, 7, 1, 7],
        '4' => [5, 5, 7, 1, 1],
        '5' => [7, 4, 7, 1, 7],
        '6' => [7, 4, 7, 5, 7],
        '7' => [7, 1, 1, 1, 1],
        '8' => [7, 5, 7, 5, 7],
        '9' => [7, 5, 7, 1, 7],
        'A' => [2, 5, 7, 5, 5],
        'B' => [6, 5, 6, 5, 6],
        'C' => [3, 4, 4, 4, 3],
        'D' => [6, 5, 5, 5, 6],
        'E' => [7, 4, 6, 4, 7],
        'F' => [7, 4, 6, 4, 4],
        'G' => [3, 4, 5, 5, 3],
        'H' => [5, 5, 7, 5, 5],
        'I' => [7, 2, 2, 2, 7],
        'J' => [1, 1, 1, 5, 2],
        'K' => [5, 5, 6, 5, 5],
        'L' => [4, 4, 4, 4, 7],
        'M' => [5, 7, 7, 5, 5],
        'N' => [5, 7, 7, 7, 5],
        'O' => [2, 5, 5, 5, 2],
        'P' => [6, 5, 6, 4, 4],
        'Q' => [2, 5, 5, 3, 1],
        'R' => [6, 5, 6, 5, 5],
        'S' => [3, 4, 2, 1, 6],
        'T' => [7, 2, 2, 2, 2],
        'U' => [5, 5, 5, 5, 7],
        'V' => [5, 5, 5, 5, 2],
        'W' => [5, 5, 7, 7, 5],
        'X' => [5, 5, 2, 5, 5],
        'Y' => [5, 5, 2, 2, 2],
        'Z' => [7, 1, 2, 4, 7],
        // Russian Cyrillic in the same 3x5 cells as the original LCD font.
        'А' => [2, 5, 7, 5, 5],
        'Б' => [7, 4, 6, 5, 6],
        'В' => [6, 5, 6, 5, 6],
        'Г' => [7, 4, 4, 4, 4],
        'Д' => [2, 5, 5, 7, 5],
        'Е' => [7, 4, 6, 4, 7],
        'Ё' => [5, 0, 7, 6, 7],
        'Ж' => [5, 7, 2, 7, 5],
        'З' => [6, 1, 2, 1, 6],
        'И' => [5, 5, 7, 7, 5],
        'Й' => [2, 0, 5, 7, 5],
        'К' => [5, 5, 6, 5, 5],
        'Л' => [3, 3, 5, 5, 5],
        'М' => [5, 7, 7, 5, 5],
        'Н' => [5, 5, 7, 5, 5],
        'О' => [2, 5, 5, 5, 2],
        'П' => [7, 5, 5, 5, 5],
        'Р' => [6, 5, 6, 4, 4],
        'С' => [3, 4, 4, 4, 3],
        'Т' => [7, 2, 2, 2, 2],
        'У' => [5, 5, 3, 1, 6],
        'Ф' => [2, 7, 7, 7, 2],
        'Х' => [5, 5, 2, 5, 5],
        'Ц' => [5, 5, 5, 7, 1],
        'Ч' => [5, 5, 7, 1, 1],
        'Ш' => [5, 7, 7, 7, 7],
        'Щ' => [5, 7, 7, 7, 1],
        'Ъ' => [6, 2, 3, 3, 3],
        'Ы' => [5, 5, 7, 7, 5],
        'Ь' => [4, 4, 6, 5, 6],
        'Э' => [6, 1, 3, 1, 6],
        'Ю' => [5, 7, 7, 7, 5],
        'Я' => [3, 5, 3, 5, 5],
        '-' => [0, 0, 7, 0, 0],
        '_' => [0, 0, 0, 0, 7],
        '.' => [0, 0, 0, 0, 2],
        ',' => [0, 0, 0, 2, 4],
        ':' => [0, 2, 0, 2, 0],
        ';' => [0, 2, 0, 2, 4],
        '/' => [1, 1, 2, 4, 4],
        '\\' => [4, 4, 2, 1, 1],
        '%' => [5, 1, 2, 4, 5],
        '+' => [0, 2, 7, 2, 0],
        '=' => [0, 7, 0, 7, 0],
        '[' => [6, 4, 4, 4, 6],
        ']' => [3, 1, 1, 1, 3],
        '(' => [2, 4, 4, 4, 2],
        ')' => [2, 1, 1, 1, 2],
        '<' => [1, 2, 4, 2, 1],
        '>' => [4, 2, 1, 2, 4],
        '!' => [2, 2, 2, 0, 2],
        '?' => [6, 1, 2, 0, 2],
        '#' => [5, 7, 5, 7, 5],
        '*' => [0, 5, 2, 5, 0],
        '|' => [2, 2, 2, 2, 2],
        '\u{00B0}' => [2, 5, 2, 0, 0], // °
        '@' => [2, 5, 7, 4, 3],
        '&' => [2, 5, 2, 5, 3],
        '"' => [5, 5, 0, 0, 0],
        '\'' => [2, 2, 0, 0, 0],
        _ => return None,
    })
}

fn normalize_rune(r: char) -> char {
    if r.is_ascii_lowercase() {
        return r.to_ascii_uppercase();
    }
    if matches!(r, 'а'..='я' | 'ё') {
        return r.to_uppercase().next().unwrap_or(r);
    }
    match r {
        '\u{2013}' | '\u{2014}' => '-', // en dash, em dash
        '\u{2026}' => '.',              // horizontal ellipsis
        '\u{2103}' => 'C',              // ℃
        '\u{2109}' => 'F',              // ℉
        other => {
            if font(other).is_some() {
                other
            } else {
                '?'
            }
        }
    }
}

pub fn text_width(text: &str, scale: i32) -> i32 {
    let scale = scale.max(1);
    let n = text.chars().count() as i32;
    if n == 0 {
        return 0;
    }
    n * (3 * scale + scale) - scale
}

impl super::Frame {
    pub fn text(&mut self, x: i32, y: i32, text: &str, on: bool) {
        self.text_scaled(x, y, text, 1, on);
    }

    pub fn text_scaled(&mut self, x: i32, y: i32, text: &str, scale: i32, on: bool) {
        let scale = scale.max(1);
        let mut cx = x;
        for r in text.chars() {
            if let Some(g) = font(normalize_rune(r)) {
                for (row, &bits) in g.iter().enumerate() {
                    for col in 0..3 {
                        if bits & (1 << (2 - col)) != 0 {
                            self.fill_rect(
                                cx + col * scale,
                                y + row as i32 * scale,
                                scale,
                                scale,
                                on,
                            );
                        }
                    }
                }
            }
            cx += 4 * scale;
        }
    }

    pub fn text_right(&mut self, right: i32, y: i32, text: &str, on: bool) {
        self.text(right - text_width(text, 1) + 1, y, text, on);
    }

    pub fn text_centered(
        &mut self,
        left: i32,
        width: i32,
        y: i32,
        text: &str,
        scale: i32,
        on: bool,
    ) {
        let w = text_width(text, scale);
        self.text_scaled(left + (width - w) / 2, y, text, scale, on);
    }
}

/// Truncate with an ellipsis until the text fits `max_width` at `scale`.
pub fn fit_text(text: &str, max_width: i32, scale: i32) -> String {
    if text_width(text, scale) <= max_width {
        return text.to_string();
    }
    const ELLIPSIS: &str = "...";
    if text_width(ELLIPSIS, scale) > max_width {
        return String::new();
    }
    let cells = (i64::from(max_width) / i64::from(scale.max(1)) + 1) / 4;
    let prefix_count = cells as usize - ELLIPSIS.len();
    let prefix_len = text
        .char_indices()
        .nth(prefix_count)
        .map_or(text.len(), |(offset, _)| offset);
    let mut result = String::with_capacity(prefix_len + ELLIPSIS.len());
    result.push_str(&text[..prefix_len]);
    result.push_str(ELLIPSIS);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clipped_text_keeps_legacy_scalars_with_one_output_allocation() {
        fn old_fit(text: &str, width: i32, scale: i32) -> String {
            if text_width(text, scale) <= width {
                return text.to_string();
            }
            let mut chars: Vec<char> = text.chars().collect();
            while !chars.is_empty() {
                chars.pop();
                let candidate = chars.iter().collect::<String>() + "...";
                if text_width(&candidate, scale) <= width {
                    return candidate;
                }
            }
            String::new()
        }

        for text in ["", "A", "AB", "long label", "é👋a\u{301}…℃", "a👋👋\u{301}"] {
            for scale in [-1, 0, 1, 2, 8] {
                for width in -2..=130 {
                    assert_eq!(
                        fit_text(text, width, scale),
                        old_fit(text, width, scale),
                        "{text:?}, width {width}, scale {scale}"
                    );
                }
            }
        }

        let long = "é👋a\u{301}…℃".repeat(64);
        let expected = old_fit(&long, 35, 1);
        let (actual, allocations) = {
            let _watch = crate::backends::alloc_count::window();
            let actual = fit_text(std::hint::black_box(&long), 35, 1);
            (actual, crate::backends::alloc_count::snapshot().4)
        };
        assert_eq!(actual, expected);
        assert_eq!(
            allocations, 1,
            "a clipped text result needs one output allocation"
        );
    }

    #[test]
    fn width_matches_go_formula() {
        assert_eq!(text_width("", 1), 0);
        assert_eq!(text_width("MEM", 1), 11);
        assert_eq!(text_width("VMEM", 1), 15);
        // n*(3*scale+scale) - scale = 2*8 - 2 = 14.
        assert_eq!(text_width("AB", 2), 14);
    }

    #[test]
    fn lowercase_normalizes_to_uppercase() {
        let mut f = super::super::Frame::new();
        f.text(0, 0, "a", true);
        let mut g = super::super::Frame::new();
        g.text(0, 0, "A", true);
        assert!(f.equal(&g));
    }

    #[test]
    fn russian_cyrillic_glyphs_and_weekdays_render() {
        for (lower, upper) in "абвгдеёжзийклмнопрстуфхцчшщъыьэюя"
            .chars()
            .zip("АБВГДЕЁЖЗИЙКЛМНОПРСТУФХЦЧШЩЪЫЬЭЮЯ".chars())
        {
            assert_eq!(normalize_rune(lower), upper);
            assert_eq!(normalize_rune(upper), upper);
            let glyph = font(upper).expect("Russian glyph");
            assert_ne!(glyph, font('?').unwrap());
            assert!(glyph.iter().all(|row| *row <= 7));
        }
        for day in ["понедельник", "вторник", "среда", "четверг", "пятница", "суббота", "воскресенье"] {
            let mut lower = super::super::Frame::new();
            let mut upper = super::super::Frame::new();
            lower.text(0, 0, day, true);
            upper.text(0, 0, &day.to_uppercase(), true);
            assert!(lower.equal(&upper));
            assert!(day.chars().all(|c| font(normalize_rune(c)).is_some()));
        }
        assert_eq!(normalize_rune('☃'), '?');
    }

    #[test]
    fn fit_text_appends_ellipsis() {
        assert_eq!(fit_text("HELLO", 100, 1), "HELLO");
        let fitted = fit_text("HELLO WORLD", 20, 1);
        assert!(fitted.ends_with("..."));
        assert!(text_width(&fitted, 1) <= 20);
        assert_eq!(fit_text("HELLO", 1, 1), "");
    }
}
