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
        }
    }
}

pub(crate) fn hero() -> TextStyle {
    TextStyle::new(34., 600.)
}

pub(crate) fn display() -> TextStyle {
    TextStyle::new(24., 600.)
}

pub(crate) fn track() -> TextStyle {
    TextStyle::new(20., 600.)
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

pub(crate) fn caption() -> TextStyle {
    TextStyle::new(13., 500.)
}

pub(crate) fn small() -> TextStyle {
    TextStyle::new(12., 500.)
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
