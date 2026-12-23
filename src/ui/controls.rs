//! Kontrol bersama yang dipakai shell dan layar.

use super::theme::{self, Theme};
use crate::state::{Route, State};
use rune::tok::type_;
use rune::{Current, El, col, el, row, text, text_input};
use voidwave_sources::Track;

/// Tombol pil. Teal hanya untuk satu aksi utama per kelompok.
pub(crate) fn pill(label: &'static str, primary: bool, t: &Theme) -> El {
    let (fg, bg) = if primary {
        (t.canvas, t.primary)
    } else {
        (t.ink, t.canvas)
    };
    let button = el()
        .h(48.)
        .px(16.)
        .radius(900.)
        .center()
        .focusable(true)
        .label(label)
        .fill(bg)
        .child(text(label).font(theme::emphasis()).color(fg));
    if primary {
        button.border(2., t.ink.alpha(0.25))
    } else {
        button.border(1., t.edge)
    }
}

/// Bidang kueri dan tombol Cari. Satu instance per pohon UI.
pub(crate) fn search_bar(s: &State, t: &Theme) -> El {
    row()
        .w_full()
        .gap(8.)
        .items_center()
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
                .fill(t.canvas)
                .border(1., t.edge)
                .on_edit(|s: &mut State| &mut s.query)
                .on_submit(|s: &mut State, _| {
                    s.go(Route::Search);
                    s.search();
                }),
        )
        .child(
            pill("Cari", true, t)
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

pub(crate) fn nav_item(route: Route, label: &'static str, active: bool, t: &Theme) -> El {
    let item = row()
        .w_full()
        .h(48.)
        .px(12.)
        .gap(10.)
        .items_center()
        .radius(8.)
        .focusable(true)
        .label(label)
        .role("link")
        .fill(if active { t.edge } else { t.canvas })
        .on_press(move |s: &mut State| s.go(route))
        .child(
            el().w(3.)
                .h(18.)
                .radius(2.)
                .fill(if active { t.primary } else { t.canvas }),
        )
        .child(
            text(label)
                .font(if active {
                    theme::emphasis()
                } else {
                    theme::body()
                })
                .color(if active { t.ink } else { t.muted }),
        );
    if active {
        item.current(Current::Page)
    } else {
        item
    }
}

pub(crate) fn rail_item(
    route: Route,
    label: &'static str,
    badge: &'static str,
    active: bool,
    t: &Theme,
) -> El {
    let item = col()
        .w_full()
        .items_center()
        .gap(4.)
        .focusable(true)
        .label(label)
        .role("link")
        .help(label)
        .on_press(move |s: &mut State| s.go(route))
        .child(
            el().size(48., 48.)
                .radius(12.)
                .center()
                .fill(if active { t.primary } else { t.canvas })
                .border(1., if active { t.primary } else { t.edge })
                .child(text(badge).font(theme::emphasis()).color(if active {
                    t.canvas
                } else {
                    t.ink
                })),
        )
        .child(
            text(label)
                .font(if active {
                    theme::emphasis()
                } else {
                    theme::section()
                })
                .color(if active { t.ink } else { t.ash }),
        );
    if active {
        item.current(Current::Page)
    } else {
        item
    }
}

pub(crate) fn tab_item(route: Route, label: &'static str, active: bool, t: &Theme) -> El {
    let item = col()
        .grow(1.)
        .h_full()
        .center()
        .gap(6.)
        .focusable(true)
        .label(label)
        .role("tab")
        .on_press(move |s: &mut State| s.go(route))
        .child(
            el().w(24.)
                .h(3.)
                .radius(2.)
                .fill(if active { t.primary } else { t.canvas }),
        )
        .child(
            text(label)
                .font(if active {
                    theme::emphasis()
                } else {
                    theme::caption()
                })
                .color(if active { t.ink } else { t.muted }),
        );
    if active {
        item.current(Current::Page)
    } else {
        item
    }
}

/// Satu baris antrean; seluruh baris memilih lagu itu.
pub(crate) fn queue_row(index: usize, track: &Track, active: bool, t: &Theme) -> El {
    let item = row()
        .key(format!("queue-{index}"))
        .w_full()
        .h(56.)
        .px(8.)
        .gap(12.)
        .items_center()
        .radius(8.)
        .focusable(true)
        .label(format!("{} · {}", track.title, track.artist))
        .on_press(move |s: &mut State| s.play(index))
        .fill(if active { t.edge } else { t.canvas })
        .child(
            text(format!("{:02}", index + 1))
                .font(theme::caption())
                .color(if active { t.primary } else { t.ash }),
        )
        .child(
            col()
                .grow(1.)
                .shrink()
                .gap(2.)
                .child(
                    text(track.title.clone())
                        .truncate()
                        .font(theme::emphasis())
                        .color(if active { t.primary } else { t.ink }),
                )
                .child(
                    text(track.artist.clone())
                        .truncate()
                        .font(theme::label())
                        .color(t.muted),
                ),
        )
        .child(
            text(if active { "Aktif" } else { "" })
                .font(theme::caption())
                .color(t.primary),
        );
    if active {
        item.current(Current::Page)
    } else {
        item
    }
}

pub(crate) fn section_header(label: &'static str, t: &Theme) -> El {
    text(label)
        .font(theme::section())
        .color(t.ash)
        .pt(16.)
        .pl(12.)
}
