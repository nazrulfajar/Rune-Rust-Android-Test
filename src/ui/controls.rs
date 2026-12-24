//! Kontrol bersama yang dipakai shell dan layar. Acuan: Voidwave-Apple.figcraft.

use super::theme::{self, Theme};
use crate::state::{Route, State};
use rune::tok::type_;
use rune::{Current, El, TextEdit, col, el, row, text, text_input};

/// Tombol pil 48 unit. Teal hanya untuk satu aksi utama per kelompok.
pub(crate) fn pill(label: &'static str, primary: bool, t: &Theme) -> El {
    pill_sized(label, primary, t, None)
}

/// Tombol pil dengan lebar tetap.
pub(crate) fn pill_fixed(label: &'static str, primary: bool, t: &Theme, width: f32) -> El {
    pill_sized(label, primary, t, Some(width))
}

fn pill_sized(label: &'static str, primary: bool, t: &Theme, width: Option<f32>) -> El {
    let (fg, bg) = if primary {
        (t.canvas, t.primary)
    } else {
        (t.ink, t.control)
    };
    let mut button = el()
        .h(48.)
        .px(16.)
        .radius(900.)
        .center()
        .focusable(true)
        .label(label)
        .fill(bg);
    if let Some(width) = width {
        button = button.w(width);
    }
    button.child(text(label).font(theme::emphasis()).color(fg))
}

/// Tombol ikon bulat 48 × 48 dengan nama aksesibel.
pub(crate) fn icon_button(glyph: &'static str, label: &'static str, t: &Theme) -> El {
    el().size(48., 48.)
        .radius(900.)
        .center()
        .focusable(true)
        .label(label)
        .fill(t.control)
        .child(text(glyph).font(theme::track()).color(t.ink))
}

/// Bidang kueri dan tombol Cari. Satu instance per pohon UI.
/// `pill_width` adalah lebar tetap tombol Cari (96 di top bar, 72 di mobile).
pub(crate) fn search_bar(s: &State, t: &Theme, pill_width: f32) -> El {
    let mut field = row()
        .grow(1.)
        .shrink()
        .h(48.)
        .radius(900.)
        .fill(t.control)
        .items_center()
        .child(
            el().w(40.)
                .center()
                .child(text("⌕").font(theme::track()).color(t.ash)),
        )
        .child(
            text_input(&s.query, type_::BODY)
                .key("query")
                .label("Cari lagu, artis, atau masukkan URL audio HTTPS")
                .placeholder("Lagu, artis, atau URL HTTPS", t.ash)
                .color(t.ink)
                .grow(1.)
                .shrink()
                .h(48.)
                .padding(14.)
                .radius(900.)
                .fill(t.control)
                .on_edit(|s: &mut State| &mut s.query)
                .on_submit(|s: &mut State, _| {
                    s.go(Route::Search);
                    s.search();
                }),
        );
    if !s.query.text.is_empty() {
        field = field.child(
            el().key("search-clear")
                .size(40., 48.)
                .center()
                .focusable(true)
                .label("Bersihkan pencarian")
                .child(text("✕").font(theme::emphasis()).color(t.ash))
                .on_press(|s: &mut State| s.query = TextEdit::new("")),
        );
    }
    row()
        .w_full()
        .gap(8.)
        .items_center()
        .child(field)
        .child(
            pill_fixed("Cari", true, t, pill_width)
                .key("search")
                .on_press(|s: &mut State| {
                    s.go(Route::Search);
                    s.search();
                }),
        )
}

/// Motif gelombang Voidwave: 15 batang 3 unit dengan sela 3 unit.
pub(crate) fn wave(seed: &str, coral: bool, t: &Theme) -> El {
    let mut bars = row().items_center().gap(3.);
    for i in 0..15 {
        let h = 6. + ((i * 7 + seed.len() * 3) % 5) as f32 * 4.;
        let color = if coral && i == 9 { t.coral } else { t.primary };
        bars = bars.child(el().size(3., h).radius(2.).fill(color));
    }
    bars
}

/// Glyph interim per tujuan navigasi; ikon vektor sejati belum tersedia.
fn nav_glyph(route: Route) -> &'static str {
    match route {
        Route::Home => "⌂",
        Route::Search => "⌕",
        Route::Library => "▤",
        Route::Player => "⌂",
    }
}

/// Penanda tepi kiri 3 × 20: terisi primary saat aktif, slot kosong saat tidak
/// agar label selalu sejajar. Urutan slot: 3 + 13 + 24 + 13, label di x 53.
pub(crate) fn marker(active: bool, t: &Theme) -> El {
    let bar = el().size(3., 20.).radius(2.);
    if active { bar.fill(t.primary) } else { bar }
}

/// Tujuan sidebar sesuai set "Tujuan Sidebar": slot ikon 24 berwarna utama,
/// label krem selalu (aktif title, biasa emphasis), isi aktif `nav_active`.
pub(crate) fn nav_item(route: Route, label: &'static str, active: bool, t: &Theme) -> El {
    let item = row()
        .w_full()
        .h(48.)
        .gap(13.)
        .items_center()
        .radius(13.)
        .focusable(true)
        .label(label)
        .role("link")
        .fill(if active { t.nav_active } else { t.bar })
        .on_press(move |s: &mut State| s.go(route))
        .child(marker(active, t))
        .child(
            el().w(24.)
                .center()
                .child(
                    text(nav_glyph(route))
                        .font(theme::track())
                        .color(t.primary),
                ),
        )
        .child(
            text(label)
                .font(if active {
                    theme::title()
                } else {
                    theme::emphasis()
                })
                .color(t.ink),
        );
    if active {
        item.current(Current::Page)
    } else {
        item
    }
}

/// Tujuan rail 48 × 48 untuk 600–959: glyph utama, isi `nav_active` dan
/// penanda tepi kiri hanya saat aktif.
pub(crate) fn rail_item(route: Route, label: &'static str, active: bool, t: &Theme) -> El {
    let mut icon = el()
        .size(48., 48.)
        .radius(13.)
        .center()
        .child(
            text(nav_glyph(route))
                .font(theme::track())
                .color(t.primary),
        );
    if active {
        icon = icon.fill(t.nav_active);
    }
    let item = col()
        .w_full()
        .items_center()
        .focusable(true)
        .label(label)
        .role("link")
        .help(label)
        .on_press(move |s: &mut State| s.go(route))
        .child(row().items_center().child(marker(active, t)).child(icon));
    if active {
        item.current(Current::Page)
    } else {
        item
    }
}

/// Tujuan tab bawah untuk < 600: ikon di atas label, pil `tab_active` radius
/// 28 saat aktif di dalam wadah `tab_bar` radius 33 (lihat `tabbar`).
pub(crate) fn tab_item(route: Route, label: &'static str, active: bool, t: &Theme) -> El {
    let color = if active { t.highlight } else { t.ink };
    let mut item = col()
        .grow(1.)
        .h_full()
        .center()
        .gap(6.)
        .radius(28.)
        .focusable(true)
        .label(label)
        .role("tab")
        .on_press(move |s: &mut State| s.go(route))
        .child(text(nav_glyph(route)).font(theme::track()).color(color))
        .child(
            text(label)
                .font(if active {
                    theme::small_bold()
                } else {
                    theme::small()
                })
                .color(color),
        );
    if active {
        item = item.fill(t.tab_active);
    }
    if active {
        item.current(Current::Page)
    } else {
        item
    }
}

pub(crate) fn section_header(label: &'static str, t: &Theme) -> El {
    text(label)
        .font(theme::small())
        .color(t.ash)
        .pt(16.)
        .pl(12.)
}
