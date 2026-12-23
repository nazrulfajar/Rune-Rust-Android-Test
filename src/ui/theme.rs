//! Token visual dari design.md. Tanpa state atau perilaku.

use rune::{Color, TextStyle, hex};

/// Breakpoint shell menurut design.md: tab bawah, rail, sidebar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Layout {
    Mobile,
    Medium,
    Wide,
}

impl Layout {
    pub(crate) fn for_width(width: f32) -> Self {
        if width < 600. {
            Self::Mobile
        } else if width < 960. {
            Self::Medium
        } else {
            Self::Wide
        }
    }

    pub(crate) fn is_mobile(self) -> bool {
        self == Self::Mobile
    }
}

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
        }
    }
}

pub(crate) fn display() -> TextStyle {
    TextStyle::new(24., 600.)
}

pub(crate) fn track() -> TextStyle {
    TextStyle::new(20., 600.)
}

pub(crate) fn body() -> TextStyle {
    TextStyle::new(16., 400.)
}

pub(crate) fn emphasis() -> TextStyle {
    TextStyle::new(16., 500.)
}

pub(crate) fn label() -> TextStyle {
    TextStyle::new(14., 500.)
}

pub(crate) fn caption() -> TextStyle {
    TextStyle::new(13., 500.)
}

pub(crate) fn section() -> TextStyle {
    TextStyle::new(12., 500.)
}
