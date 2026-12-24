//! Token visual Rune. Acuan desain: docs/design/Voidwave-Apple.figcraft. Tanpa state atau perilaku.

use rune::{Color, TextStyle, hex};

/// Variabel warna dan peran teks dari dokumen FigCraft Voidwave.
#[derive(Clone, Copy)]
pub(crate) struct Theme {
    pub(crate) canvas: Color,
    pub(crate) ink: Color,
    pub(crate) edge: Color,
    pub(crate) muted: Color,
    pub(crate) ash: Color,
    pub(crate) bronze: Color,
    pub(crate) primary: Color,
    pub(crate) coral: Color,
    pub(crate) group: Color,
    pub(crate) control: Color,
    pub(crate) bar: Color,
    pub(crate) highlight: Color,
    pub(crate) nav_active: Color,
    pub(crate) tab_active: Color,
    pub(crate) tab_bar: Color,
}

impl Theme {
    pub(crate) fn dark() -> Self {
        Self {
            canvas: hex("#151515").unwrap(),
            ink: hex("#fffbeb").unwrap(),
            edge: hex("#383835").unwrap(),
            muted: hex("#b8b8b8").unwrap(),
            ash: hex("#a6a6a6").unwrap(),
            bronze: hex("#504f4a").unwrap(),
            primary: hex("#00b18c").unwrap(),
            coral: hex("#ff4a5f").unwrap(),
            group: hex("#242426").unwrap(),
            control: hex("#323235").unwrap(),
            bar: hex("#1e1e20").unwrap(),
            highlight: hex("#48ddba").unwrap(),
            nav_active: hex("#39393C").unwrap(),
            tab_active: hex("#3C4343").unwrap(),
            tab_bar: hex("#29292B").unwrap(),
        }
    }
}

pub(crate) fn hero() -> TextStyle {
    TextStyle::new(34., 700.)
}

pub(crate) fn display() -> TextStyle {
    TextStyle::new(24., 600.)
}

pub(crate) fn track() -> TextStyle {
    TextStyle::new(20., 600.)
}

pub(crate) fn heading() -> TextStyle {
    TextStyle::new(17., 600.)
}

pub(crate) fn title17() -> TextStyle {
    TextStyle::new(17., 500.)
}

pub(crate) fn title() -> TextStyle {
    TextStyle::new(16., 600.)
}

pub(crate) fn emphasis() -> TextStyle {
    TextStyle::new(16., 500.)
}

pub(crate) fn body() -> TextStyle {
    TextStyle::new(16., 400.)
}

pub(crate) fn label() -> TextStyle {
    TextStyle::new(14., 500.)
}

pub(crate) fn label_bold() -> TextStyle {
    TextStyle::new(14., 600.)
}

pub(crate) fn soft() -> TextStyle {
    TextStyle::new(14., 400.)
}

pub(crate) fn caption() -> TextStyle {
    TextStyle::new(13., 500.)
}

pub(crate) fn small() -> TextStyle {
    TextStyle::new(12., 500.)
}

pub(crate) fn small_bold() -> TextStyle {
    TextStyle::new(12., 600.)
}

pub(crate) fn tiny() -> TextStyle {
    TextStyle::new(10., 600.)
}

// Alias selama migrasi dari panduan lama.
pub(crate) fn mood() -> TextStyle {
    TextStyle::new(18., 500.)
}

pub(crate) fn section() -> TextStyle {
    small()
}

#[cfg(test)]
mod tests {
    // Tripel hex token Theme::dark() di berkas ini, untuk hitung kontras
    // WCAG. Channel rune::Color tidak terekspos di kode repo (hanya
    // .alpha() yang dipakai), jadi konstanta disalin apa adanya.
    // Risiko drift: bila token di Theme::dark() berubah, konstanta ini
    // wajib diperbarui pada perubahan yang sama.
    const CANVAS: (u8, u8, u8) = (0x15, 0x15, 0x15);
    const INK: (u8, u8, u8) = (0xff, 0xfb, 0xeb);
    const MUTED: (u8, u8, u8) = (0xb8, 0xb8, 0xb8);
    const ASH: (u8, u8, u8) = (0xa6, 0xa6, 0xa6);
    const PRIMARY: (u8, u8, u8) = (0x00, 0xb1, 0x8c);
    const GROUP: (u8, u8, u8) = (0x24, 0x24, 0x26);
    const CONTROL: (u8, u8, u8) = (0x32, 0x32, 0x35);
    const BAR: (u8, u8, u8) = (0x1e, 0x1e, 0x20);

    fn luminance((r, g, b): (u8, u8, u8)) -> f64 {
        fn channel(value: u8) -> f64 {
            let value = value as f64 / 255.;
            if value <= 0.04045 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        }
        0.2126 * channel(r) + 0.7152 * channel(g) + 0.0722 * channel(b)
    }

    fn ratio(first: (u8, u8, u8), second: (u8, u8, u8)) -> f64 {
        let (a, b) = (luminance(first), luminance(second));
        let (light, dark) = if a >= b { (a, b) } else { (b, a) };
        (light + 0.05) / (dark + 0.05)
    }

    #[test]
    fn text_token_contrast_meets_wcag_aa() {
        // Pasangan teks minimum 4,5:1 (WORKFLOW Acuan UI).
        for (fg, bg) in [
            (INK, CANVAS),
            (MUTED, CANVAS),
            (ASH, CANVAS),
            (MUTED, CONTROL),
            (MUTED, BAR),
            (INK, GROUP),
            (CANVAS, PRIMARY),
        ] {
            assert!(ratio(fg, bg) >= 4.5, "kontras {fg:?} di atas {bg:?} < 4.5");
        }
        // primary sebagai warna kontrol/grafis penting: minimum 3:1.
        assert!(ratio(PRIMARY, CANVAS) >= 3.0);
        // Token non-teks di bawah 3:1, didokumentasikan bukan diasertakan:
        // edge #383835 terhadap canvas kira-kira 1.55 (garis tepi) dan
        // bronze #504f4a terhadap canvas kira-kira 2.22 (jalur progres).
    }
}
