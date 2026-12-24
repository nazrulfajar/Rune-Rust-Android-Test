//! Breakpoint shell Rune. Acuan desain: docs/design/Voidwave-Apple.figcraft. Tanpa tampilan atau state.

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

    /// Lebar shell navigasi yang mengapit konten.
    pub(crate) fn nav_width(self) -> f32 {
        match self {
            Self::Mobile => 0.,
            Self::Medium => 73.,
            Self::Wide => 249.,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn breakpoints_match_the_guide() {
        assert_eq!(Layout::for_width(320.), Layout::Mobile);
        assert_eq!(Layout::for_width(599.), Layout::Mobile);
        assert_eq!(Layout::for_width(600.), Layout::Medium);
        assert_eq!(Layout::for_width(959.), Layout::Medium);
        assert_eq!(Layout::for_width(960.), Layout::Wide);
        assert_eq!(Layout::for_width(1200.), Layout::Wide);
    }
}
