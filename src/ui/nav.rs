//! Shell navigasi responsif: top bar, sidebar, rail, dan tab bawah.
//! Acuan: frame Voidwave-Apple 2067, 2106, 1233, 2085, 1250, dan 1260.

use super::controls::{icon_button, marker, nav_item, rail_item, search_bar, tab_item, wave};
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

pub(crate) fn topbar(s: &State, t: &Theme, layout: Layout, width: f32) -> El {
    if layout.is_mobile() {
        // Ponsel: judul di kiri, tombol bulat Cari di kanan (frame 2085);
        // inset 320 lebih sempit (frame 1260), tanpa back di Cari mobile.
        let px = if width < 400. { 16. } else { 20. };
        let mut bar = row().w_full().h(64.).px(px).gap(8.).items_center();
        if s.route != Route::Search && !s.back_stack.is_empty() {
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
        .child(row().w(search_w).shrink().child(search_bar(s, t, 96.)));
    bar
}

/// Motif spektrum merek: enam batang 3,5 unit, seperti komponen "Merek".
fn mark(t: &Theme) -> El {
    let mut bars = row().gap(2.).items_center();
    for h in [10., 21., 33., 18., 27., 12.] {
        bars = bars.child(el().w(3.5).h(h).radius(2.).fill(t.primary));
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
            el().w(2.5)
                .h(if playing { h } else { 4. })
                .radius(1.)
                .fill(if playing { t.primary } else { t.ash }),
        );
    }
    bars
}

fn song_status(s: &State, t: &Theme) -> Option<El> {
    if let Some(p) = &s.player {
        if p.is_playing() {
            Some(
                row()
                    .items_center()
                    .gap(8.)
                    .child(meter(true, t))
                    .child(text("Diputar").font(theme::label()).color(t.highlight)),
            )
        } else {
            // Dijeda: dua batang vertikal 4 × 14 krem, bukan meter gepeng.
            let pause = row()
                .gap(4.)
                .child(el().size(4., 14.).radius(1.).fill(t.ink))
                .child(el().size(4., 14.).radius(1.).fill(t.ink));
            Some(
                row()
                    .items_center()
                    .gap(8.)
                    .child(pause)
                    .child(text("Dijeda").font(theme::label()).color(t.ink)),
            )
        }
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

/// Lagu aktif di sidebar: status dan sampul 192, ditambatkan ke bawah
/// oleh spacer di `sidebar`; tanpa judul/artis di bawah sampul.
fn active_song(s: &State, t: &Theme) -> El {
    let title = match s.queue.current() {
        Some(track) => track.title.clone(),
        None => s.title.clone(),
    };
    let mut block = col().w_full().gap(8.).pl(14.).pt(16.);
    if let Some(status) = song_status(s, t) {
        block = block.child(status);
    }
    block.child(
        el().size(192., 192.)
            .radius(16.)
            .fill(t.group)
            .border(1., t.edge)
            .center()
            .child(wave(&title, false, t)),
    )
}

/// Baris "Antrean" sidebar (komponen 1195): membuka atau menutup panel antrean.
/// Slot awal sama dengan `nav_item` (3 + 13 + 24 + 13) agar label di x 53;
/// ikon selalu berwarna utama.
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
        .gap(13.)
        .items_center()
        .radius(12.)
        .focusable(true)
        .label(format!("Antrean, {count} lagu"))
        .fill(if s.queue_open { t.nav_active } else { t.bar })
        .on_press(|s: &mut State| s.toggle_queue())
        .child(marker(false, t))
        .child(
            el().w(24.)
                .center()
                .child(text("≡").font(theme::track()).color(t.primary)),
        )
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
        .w(247.)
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
                .font(theme::label_bold())
                .color(t.ash)
                .pt(20.)
                .pl(15.),
        )
        .child(queue_row(s, t))
        .child(spacer());
    if !s.title.is_empty() || s.queue.current().is_some() {
        body = body.child(active_song(s, t));
    }
    row()
        .key("sidebar")
        .h_full()
        .child(body)
        .child(el().w(1.).h_full().fill(t.edge))
}

pub(crate) fn rail(s: &State, t: &Theme) -> El {
    row()
        .key("rail")
        .h_full()
        .child(
            col()
                .w(71.)
                .h_full()
                .fill(t.bar)
                .py(16.)
                .items_center()
                .gap(3.)
                .child(mark(t))
                .child(el().h(32.))
                .child(rail_item(Route::Home, "Beranda", s.route == Route::Home, t).key("nav-home"))
                .child(
                    rail_item(Route::Search, "Cari", s.route == Route::Search, t).key("nav-search"),
                )
                .child(
                    rail_item(Route::Library, "Pustaka", s.route == Route::Library, t)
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
                        .on_press(|s: &mut State| s.toggle_queue())
                        .child(text("≡").font(theme::track()).color(if s.queue_open {
                            t.highlight
                        } else {
                            t.ink
                        })),
                )
                .child(spacer()),
        )
        .child(el().w(1.).h_full().fill(t.edge))
}

pub(crate) fn tabbar(s: &State, t: &Theme, width: f32) -> El {
    // Bilah tab melayang 66 unit berisi tiga tujuan 56 unit (frame 2085);
    // inset 320 lebih sempit (frame 1260), wadah `tab_bar` radius 33.
    let px = if width < 400. { 12. } else { 16. };
    col().key("tabbar").w_full().px(px).pb(8.).child(
        row()
            .w_full()
            .h(66.)
            .px(5.)
            .py(5.)
            .items_center()
            .radius(33.)
            .fill(t.tab_bar)
            .role("tablist")
            .child(tab_item(Route::Home, "Beranda", s.route == Route::Home, t).key("nav-home"))
            .child(tab_item(Route::Search, "Cari", s.route == Route::Search, t).key("nav-search"))
            .child(
                tab_item(Route::Library, "Pustaka", s.route == Route::Library, t)
                    .key("nav-library"),
            ),
    )
}
