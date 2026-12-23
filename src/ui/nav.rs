//! Shell navigasi responsif: top bar, sidebar, rail, dan tab bawah.

use super::controls::{nav_item, pill, rail_item, search_bar, section_header, tab_item};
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

pub(crate) fn topbar(s: &State, t: &Theme, layout: Layout) -> El {
    let mut bar = row().w_full().h(56.).px(16.).gap(8.).items_center();
    if !s.back_stack.is_empty() {
        bar = bar.child(
            el().size(48., 48.)
                .radius(900.)
                .center()
                .focusable(true)
                .label("Kembali")
                .border(1., t.edge)
                .on_press(|s: &mut State| s.back())
                .key("top-back")
                .child(text("‹").font(theme::track()).color(t.ink)),
        );
    }
    if layout.is_mobile() {
        bar = bar.child(
            text(route_title(s.route))
                .font(theme::track())
                .color(t.ink)
                .truncate()
                .grow(1.),
        );
        if s.route != Route::Search {
            bar = bar.child(
                pill("Cari", false, t)
                    .key("top-search")
                    .on_press(|s: &mut State| s.go(Route::Search)),
            );
        }
    } else {
        bar = bar.child(
            text(route_title(s.route))
                .font(theme::emphasis())
                .color(t.ink)
                .max_w(160.)
                .truncate(),
        );
        bar = bar.child(row().grow(1.).shrink().child(search_bar(s, t)));
    }
    col()
        .w_full()
        .child(bar)
        .child(el().h(1.).w_full().fill(t.edge))
}

fn brand(t: &Theme) -> El {
    let mut logo = row().gap(3.).items_center();
    for h in [11., 23., 15., 31., 21., 9.] {
        logo = logo.child(el().w(4.).h(h).radius(2.).fill(t.primary));
    }
    row()
        .w_full()
        .items_center()
        .gap(10.)
        .pb(12.)
        .child(logo)
        .child(text("Voidwave").font(theme::display()).color(t.ink))
}

fn session_status(s: &State, t: &Theme) -> El {
    let (title, detail) = match s.queue.current() {
        Some(track) => (track.title.clone(), track.artist.clone()),
        None => (
            "Belum ada lagu".to_owned(),
            "Antrean sesi kosong".to_owned(),
        ),
    };
    col()
        .w_full()
        .gap(2.)
        .px(12.)
        .child(
            text(title)
                .font(theme::caption())
                .color(t.muted)
                .truncate()
                .w_full(),
        )
        .child(
            text(detail)
                .font(theme::caption())
                .color(t.ash)
                .truncate()
                .w_full(),
        )
}

pub(crate) fn sidebar(s: &State, t: &Theme) -> El {
    row()
        .key("sidebar")
        .h_full()
        .child(
            col()
                .w(260.)
                .h_full()
                .padding(16.)
                .gap(4.)
                .child(brand(t))
                .child(nav_item(Route::Home, "Beranda", s.route == Route::Home, t).key("nav-home"))
                .child(
                    nav_item(Route::Search, "Cari", s.route == Route::Search, t).key("nav-search"),
                )
                .child(
                    nav_item(Route::Library, "Pustaka", s.route == Route::Library, t)
                        .key("nav-library"),
                )
                .child(section_header("SESI INI", t))
                .child(session_status(s, t))
                .child(spacer())
                .child(
                    text(format!("Voidwave {}", env!("CARGO_PKG_VERSION")))
                        .font(theme::caption())
                        .color(t.ash),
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
                .py(16.)
                .items_center()
                .gap(8.)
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
                .child(spacer())
                .child(
                    el().size(40., 40.)
                        .radius(12.)
                        .center()
                        .border(1., t.edge)
                        .child(text("V").font(theme::emphasis()).color(t.primary)),
                ),
        )
        .child(el().w(1.).h_full().fill(t.edge))
}

pub(crate) fn tabbar(s: &State, t: &Theme) -> El {
    col()
        .key("tabbar")
        .w_full()
        .child(el().h(1.).w_full().fill(t.edge))
        .child(
            row()
                .w_full()
                .h(56.)
                .items_center()
                .child(tab_item(Route::Home, "Beranda", s.route == Route::Home, t).key("nav-home"))
                .child(
                    tab_item(Route::Search, "Cari", s.route == Route::Search, t).key("nav-search"),
                )
                .child(
                    tab_item(Route::Library, "Pustaka", s.route == Route::Library, t)
                        .key("nav-library"),
                ),
        )
}
