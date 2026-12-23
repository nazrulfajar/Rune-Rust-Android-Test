//! Isi layar di dalam shell. Hanya membaca State dan mengirim perintah.

use super::controls::{pill, search_bar, wave};
use super::layout::Layout;
use super::theme::{self, Theme};
use crate::state::{Route, State, pick};
use rune::{El, ScrollSpec, TextEdit, col, el, row, text};
use voidwave_sources::Track;

fn page(layout: Layout) -> El {
    let padding = match layout {
        Layout::Mobile => 16.,
        Layout::Medium => 24.,
        Layout::Wide => 32.,
    };
    let page = col()
        .w_full()
        .grow(1.)
        .shrink()
        .min_h(0.)
        .padding(padding)
        .gap(16.)
        .scroll(ScrollSpec {
            stick_bottom: false,
        });
    if layout == Layout::Wide {
        page.max_w(1200.).self_center()
    } else {
        page
    }
}

pub(crate) fn home(_: &State, t: &Theme, layout: Layout) -> El {
    page(layout)
        .child(
            text("Jelajahi YouTube Music")
                .font(theme::display())
                .color(t.ink),
        )
        .child(
            text("Pilih suasana untuk mulai mencari.")
                .font(theme::body())
                .color(t.muted),
        )
        .child(mood_grid(layout, t))
}

fn mood_grid(layout: Layout, t: &Theme) -> El {
    const MOODS: [(&str, &str); 4] = [
        ("Senja akustik", "akustik indonesia"),
        ("Fokus", "lofi instrumental"),
        ("Jazz malam", "jazz piano"),
        ("Indie lokal", "indie indonesia"),
    ];
    let per_row = match layout {
        Layout::Wide => 4,
        Layout::Medium => 2,
        Layout::Mobile => 1,
    };
    let mut grid = col().w_full().gap(8.);
    for chunk in MOODS.chunks(per_row) {
        let mut line = row().w_full().gap(8.);
        for (name, query) in chunk {
            line = line.child(mood_card(name, query, t));
        }
        for _ in chunk.len()..per_row {
            line = line.child(el().grow(1.));
        }
        grid = grid.child(line);
    }
    grid
}

fn mood_card(name: &'static str, query: &'static str, t: &Theme) -> El {
    row()
        .grow(1.)
        .h(72.)
        .px(16.)
        .items_center()
        .gap(8.)
        .radius(12.)
        .fill(t.canvas)
        .border(1., t.edge)
        .focusable(true)
        .label(name)
        .on_press(move |s: &mut State| {
            if s.searching.is_none() {
                s.query = TextEdit::new(query);
                s.go(Route::Search);
                s.search();
            }
        })
        .child(
            text(name)
                .font(theme::mood())
                .color(t.ink)
                .grow(1.)
                .truncate(),
        )
        .child(wave(name, name == "Senja akustik", t))
}

pub(crate) fn search(s: &State, t: &Theme, layout: Layout) -> El {
    let mut list = page(layout).gap(8.);
    if layout.is_mobile() {
        list = list.child(search_bar(s, t));
    }
    if s.message.is_empty() {
        list = list.child(
            text("Cari lagu, artis, atau masukkan URL audio HTTPS.")
                .font(theme::body())
                .color(t.muted),
        );
    } else {
        list = list.child(
            text(s.message.clone())
                .font(theme::body())
                .color(t.muted)
                .w_full(),
        );
    }
    for (index, track) in s.results.iter().enumerate() {
        let active = s
            .queue
            .current()
            .is_some_and(|current| current.link() == track.link());
        let status = if active {
            match &s.player {
                Some(p) if p.is_playing() => "Diputar",
                Some(_) => "Dijeda",
                None => "Aktif",
            }
        } else {
            ""
        };
        list = list.child(result_row(index, track, status, t));
    }
    list
}

fn result_row(index: usize, track: &Track, status: &'static str, t: &Theme) -> El {
    row()
        .key(format!("track-{index}"))
        .w_full()
        .h(64.)
        .gap(12.)
        .items_center()
        .focusable(true)
        .label(track.title.clone())
        .on_press(move |s: &mut State| {
            if s.loading.is_none() {
                s.queue.set_tracks(s.results.clone());
                s.play(index);
            }
        })
        .child(
            text(format!("{:02}", index + 1))
                .font(theme::caption())
                .color(if status.is_empty() { t.ash } else { t.primary }),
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
                        .color(if status.is_empty() { t.ink } else { t.primary }),
                )
                .child(
                    text(track.artist.clone())
                        .truncate()
                        .font(theme::label())
                        .color(t.muted),
                ),
        )
        .child(text(status).font(theme::caption()).color(t.primary))
}

pub(crate) fn library(s: &State, t: &Theme, layout: Layout) -> El {
    let mut list = page(layout)
        .child(text("Pustaka").font(theme::display()).color(t.ink))
        .child(
            col()
                .w_full()
                .gap(8.)
                .padding(16.)
                .radius(12.)
                .border(1., t.edge)
                .child(text("File lokal").font(theme::emphasis()).color(t.ink))
                .child(
                    text("Putar MP3, M4A, atau WAV dari perangkat.")
                        .font(theme::body())
                        .color(t.muted),
                )
                .child(pill("Buka file", true, t).key("file").on_press(pick)),
        );
    if let Some(track) = s.queue.current() {
        list = list
            .child(text("Sesi ini").font(theme::emphasis()).color(t.ink))
            .child(
                row()
                    .w_full()
                    .h(64.)
                    .gap(12.)
                    .items_center()
                    .child(wave(&track.title, false, t))
                    .child(
                        col()
                            .grow(1.)
                            .shrink()
                            .gap(2.)
                            .child(
                                text(track.title.clone())
                                    .truncate()
                                    .font(theme::emphasis())
                                    .color(t.ink),
                            )
                            .child(
                                text(track.artist.clone())
                                    .truncate()
                                    .font(theme::label())
                                    .color(t.muted),
                            ),
                    )
                    .child(
                        text(if s.queue.has_next() {
                            "Berikutnya tersedia"
                        } else {
                            "Lagu terakhir"
                        })
                        .font(theme::caption())
                        .color(t.ash),
                    ),
            );
    } else {
        list = list.child(
            text("Belum ada lagu di antrean sesi ini.")
                .font(theme::body())
                .color(t.muted),
        );
    }
    list
}
