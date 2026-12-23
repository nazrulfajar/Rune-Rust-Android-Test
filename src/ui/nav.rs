//! Shell navigasi responsif: top bar, sidebar, rail, dan tab bawah.
//! Acuan: frame Voidwave-Apple 2067, 2106, 1233, 2085, 1250, dan 1260.

use super::controls::{icon_button, nav_item, rail_item, search_bar, tab_item, wave};
use super::layout::Layout;
use super::theme::{self, Theme};
use crate::state::{Route, State};
use rune::{El, col, el, row, spacer, text};

pub(crate) fn route_title(route: Route) -> &'static str {
    match route {
        Route::Home => "Beranda",
        Route::Search => "Cari",
        Route::Library => "Pustaka",
        Route::Player => "Pemutar",
    }
}

fn back_button(t: &Theme) -> El {
    icon_button("‹", "Kembali", t)
        .key("top-back")
        .on_press(|s: &mut State| s.back())
}

pub(crate) fn topbar(s: &State, t: &Theme, layout: Layout) -> El {
    if layout.is_mobile() {
        // Ponsel: judul 34/600 di kiri, tombol bulat Cari di kanan (frame 2085).
        let mut bar = row().w_full().h(64.).px(20.).gap(8.).items_center();
        if !s.back_stack.is_empty() {
            bar = bar.child(back_button(t));
        }
        bar = bar.child(
            text(route_title(s.route))
                .font(theme::hero())
                .color(t.ink)
                .truncate()
                .grow(1.),
        );
        if s.route != Route::Search {
            bar = bar.child(
                icon_button("⌕", "Cari", t)
                    .key("top-search")
                    .on_press(|s: &mut State| s.go(Route::Search)),
            );
        }
        return bar;
    }
    // Desktop dan tablet: judul halaman, pencarian dan tombol Cari rata kanan (frame 2067, 1233).
    let (px, title_font, search_w) = match layout {
        Layout::Wide => (32., theme::hero(), 575.),
        Layout::Medium => (24., theme::display(), 476.),
        Layout::Mobile => (20., theme::hero(), 0.),
    };
    let mut bar = row().w_full().h(96.).px(px).gap(8.).items_center();
    if !s.back_stack.is_empty() {
        bar = bar.child(back_button(t));
    }
    bar = bar
        .child(
            text(route_title(s.route))
                .font(title_font)
                .color(t.ink)
                .max_w(260.)
                .shrink()
                .truncate(),
        )
        .child(el().grow(1.))
        .child(row().w(search_w).shrink().child(search_bar(s, t)));
    bar
}

/// Motif spektrum merek: enam batang 4 unit, seperti komponen "Merek".
fn mark(t: &Theme) -> El {
    let mut bars = row().gap(2.).items_center();
    for h in [10., 21., 33., 18., 27., 12.] {
        bars = bars.child(el().w(4.).h(h).radius(2.).fill(t.primary));
    }
    bars
}

fn brand(t: &Theme) -> El {
    row()
        .h(36.)
        .pl(14.)
        .items_center()
        .gap(12.)
        .child(mark(t))
        .child(text("Voidwave").font(theme::display()).color(t.ink))
}

/// Lima ketukan status lagu, seperti meter di pemutar.
fn meter(playing: bool, t: &Theme) -> El {
    let mut bars = row().items_end().gap(1.);
    for h in [10., 18., 7., 14., 9.] {
        bars = bars.child(
            el().w(3.)
                .h(if playing { h } else { 4. })
                .radius(1.)
                .fill(if playing { t.primary } else { t.ash }),
        );
    }
    bars
}

fn song_status(s: &State, t: &Theme) -> Option<El> {
    if let Some(p) = &s.player {
        let playing = p.is_playing();
        Some(
            row().items_center().gap(8.).child(meter(playing, t)).child(
                text(if playing { "Diputar" } else { "Dijeda" })
                    .font(theme::label())
                    .color(if playing { t.highlight } else { t.ink }),
            ),
        )
    } else if s.loading.is_some() {
        Some(
            row()
                .items_center()
                .gap(8.)
                .child(meter(false, t))
                .child(text("Memuat").font(theme::label()).color(t.muted)),
        )
    } else {
        None
    }
}

/// Lagu aktif di sidebar: status, sampul 192, serta judul dan artisnya.
fn active_song(s: &State, t: &Theme) -> El {
    let (title, artist) = match s.queue.current() {
        Some(track) => (track.title.clone(), track.artist.clone()),
        None if s.loading.is_some() => (s.title.clone(), "Menyiapkan audio…".to_owned()),
        None => (s.title.clone(), s.detail.clone()),
    };
    let mut block = col().w_full().gap(8.).pl(14.).pt(16.);
    if let Some(status) = song_status(s, t) {
        block = block.child(status);
    }
    block = block
        .child(
            el().size(192., 192.)
                .radius(16.)
                .fill(t.group)
                .border(1., t.edge)
                .center()
                .child(wave(&title, false, t)),
        )
        .child(
            col()
                .w_full()
                .gap(2.)
                .child(
                    text(title)
                        .font(theme::emphasis())
                        .color(t.ink)
                        .truncate()
                        .w_full(),
                )
                .child(
                    text(artist)
                        .font(theme::label())
                        .color(t.muted)
                        .truncate()
                        .w_full(),
                ),
        );
    block
}

/// Baris "Antrean" sidebar (komponen 1195): membuka atau menutup panel antrean.
fn queue_row(s: &State, t: &Theme) -> El {
    let count = s.queue.len();
    let badge = if count > 99 {
        "99+".to_owned()
    } else {
        count.to_string()
    };
    row()
        .key("sidebar-queue")
        .w_full()
        .h(48.)
        .px(16.)
        .gap(14.)
        .items_center()
        .radius(12.)
        .focusable(true)
        .label(format!("Antrean, {count} lagu"))
        .fill(if s.queue_open { t.control } else { t.bar })
        .on_press(|s: &mut State| s.queue_open = !s.queue_open)
        .child(text("≡").font(theme::track()).color(if s.queue_open {
            t.highlight
        } else {
            t.muted
        }))
        .child(
            text("Antrean")
                .font(theme::emphasis())
                .color(t.ink)
                .grow(1.)
                .truncate(),
        )
        .child(
            el().size(24., 24.)
                .radius(900.)
                .fill(t.control)
                .center()
                .child(text(badge).font(theme::label()).color(t.muted)),
        )
}

pub(crate) fn sidebar(s: &State, t: &Theme) -> El {
    let mut body = col()
        .w(248.)
        .h_full()
        .fill(t.bar)
        .px(14.)
        .pt(16.)
        .pb(16.)
        .gap(3.)
        .child(brand(t))
        .child(el().h(32.))
        .child(nav_item(Route::Home, "Beranda", s.route == Route::Home, t).key("nav-home"))
        .child(nav_item(Route::Search, "Cari", s.route == Route::Search, t).key("nav-search"))
        .child(nav_item(Route::Library, "Pustaka", s.route == Route::Library, t).key("nav-library"))
        .child(
            text("Sesi ini")
                .font(theme::label())
                .color(t.ash)
                .pt(20.)
                .pl(15.),
        )
        .child(queue_row(s, t));
    if !s.title.is_empty() || s.queue.current().is_some() {
        body = body.child(active_song(s, t));
    }
    row()
        .key("sidebar")
        .h_full()
        .child(
            body.child(spacer()).child(
                text(format!("Voidwave {}", env!("CARGO_PKG_VERSION")))
                    .font(theme::caption())
                    .color(t.ash)
                    .pl(14.),
            ),
        )
        .child(el().w(1.).h_full().fill(t.edge))
}

pub(crate) fn rail(s: &State, t: &Theme) -> El {
    row()
        .key("rail")
        .h_full()
        .child(
            col()
                .w(72.)
                .h_full()
                .fill(t.bar)
                .py(16.)
                .items_center()
                .gap(3.)
                .child(mark(t))
                .child(el().h(32.))
                .child(
                    rail_item(Route::Home, "Beranda", "B", s.route == Route::Home, t)
                        .key("nav-home"),
                )
                .child(
                    rail_item(Route::Search, "Cari", "C", s.route == Route::Search, t)
                        .key("nav-search"),
                )
                .child(
                    rail_item(Route::Library, "Pustaka", "P", s.route == Route::Library, t)
                        .key("nav-library"),
                )
                .child(el().h(24.))
                .child(
                    el().key("rail-queue")
                        .size(48., 48.)
                        .radius(12.)
                        .center()
                        .focusable(true)
                        .label(if s.queue_open {
                            "Tutup antrean"
                        } else {
                            "Buka antrean"
                        })
                        .fill(if s.queue_open { t.control } else { t.bar })
                        .on_press(|s: &mut State| s.queue_open = !s.queue_open)
                        .child(text("≡").font(theme::track()).color(if s.queue_open {
                            t.highlight
                        } else {
                            t.muted
                        })),
                )
                .child(spacer()),
        )
        .child(el().w(1.).h_full().fill(t.edge))
}

pub(crate) fn tabbar(s: &State, t: &Theme) -> El {
    // Bilah tab melayang 66 unit berisi tiga tujuan 56 unit (frame 2085).
    col().key("tabbar").w_full().px(16.).pb(8.).child(
        row()
            .w_full()
            .h(66.)
            .px(5.)
            .py(5.)
            .items_center()
            .radius(16.)
            .fill(t.group)
            .role("tablist")
            .child(tab_item(Route::Home, "Beranda", s.route == Route::Home, t).key("nav-home"))
            .child(tab_item(Route::Search, "Cari", s.route == Route::Search, t).key("nav-search"))
            .child(
                tab_item(Route::Library, "Pustaka", s.route == Route::Library, t)
                    .key("nav-library"),
            ),
    )
}
