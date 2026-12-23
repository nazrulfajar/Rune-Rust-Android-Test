//! Isi layar di dalam shell. Hanya membaca State dan mengirim perintah.

use super::controls::{pill, search_bar, wave};
use super::layout::Layout;
use super::theme::{self, Theme};
use crate::state::{State, pick};
use rune::{El, LiveRegion, ScrollSpec, col, el, row, text};
use voidwave_sources::Track;

fn padding(layout: Layout) -> f32 {
    match layout {
        Layout::Mobile => 16.,
        Layout::Medium => 24.,
        Layout::Wide => 32.,
    }
}

fn page(layout: Layout) -> El {
    col()
        .w_full()
        .grow(1.)
        .shrink()
        .min_h(0.)
        .padding(padding(layout))
        .gap(16.)
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
}

fn frame(layout: Layout) -> El {
    col()
        .w_full()
        .grow(1.)
        .shrink()
        .min_h(0.)
        .padding(padding(layout))
        .gap(8.)
}

pub(crate) fn home(_: &State, t: &Theme, layout: Layout, width: f32) -> El {
    let heading = if layout == Layout::Wide {
        theme::hero()
    } else {
        theme::display()
    };
    page(layout)
        .child(text("Jelajahi YouTube Music").font(heading).color(t.ink))
        .child(
            text("Pilih suasana untuk mulai mencari.")
                .font(theme::body())
                .color(t.muted),
        )
        .child(mood_grid(width, layout, t))
}

fn mood_grid(width: f32, layout: Layout, t: &Theme) -> El {
    const MOODS: [(&str, &str); 4] = [
        ("Senja akustik", "akustik indonesia"),
        ("Fokus", "lofi instrumental"),
        ("Jazz malam", "jazz piano"),
        ("Indie lokal", "indie indonesia"),
    ];
    let per_row = mood_columns(width - padding(layout) * 2.);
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

/// Kartu suasana per baris dari lebar konten yang tersedia.
/// Panduan hanya mengizinkan 1, 2 (2 × 2) atau 4 kolom.
fn mood_columns(available: f32) -> usize {
    const MIN_CARD: f32 = 240.;
    let fit = ((available.max(0.) + 8.) / (MIN_CARD + 8.)).floor() as usize;
    match fit {
        0 | 1 => 1,
        2 | 3 => 2,
        _ => 4,
    }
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
        .on_press(move |s: &mut State| s.start_mood(query))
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
    let mut outer = frame(layout);
    if layout.is_mobile() {
        outer = outer.child(search_bar(s, t));
    }
    let mut list = col()
        .w_full()
        .grow(1.)
        .shrink()
        .min_h(0.)
        .gap(8.)
        .scroll(ScrollSpec {
            stick_bottom: false,
        });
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
                .color(t.ink)
                .live_region(LiveRegion::Polite)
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
        list = list.child(
            col()
                .w_full()
                .child(result_row(index, track, status, t))
                .child(el().h(1.).w_full().fill(t.edge)),
        );
    }
    outer.child(list)
}

fn result_row(index: usize, track: &Track, status: &'static str, t: &Theme) -> El {
    row()
        .key(format!("track-{index}"))
        .w_full()
        .h(64.)
        .gap(12.)
        .items_center()
        .focusable(true)
        .label(format!("{} · {}", track.title, track.artist))
        .on_press(move |s: &mut State| s.select_result(index))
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

#[cfg(test)]
mod tests {
    use super::mood_columns;

    #[test]
    fn mood_columns_follow_available_width() {
        assert_eq!(mood_columns(328.), 1);
        assert_eq!(mood_columns(534.), 2);
        assert_eq!(mood_columns(647.), 2);
        assert_eq!(mood_columns(875.), 2);
        assert_eq!(mood_columns(1180.), 4);
    }
}

pub(crate) fn library(s: &State, t: &Theme, layout: Layout) -> El {
    let mut list = page(layout)
        .child(text("File lokal").font(theme::display()).color(t.ink))
        .child(
            col()
                .w_full()
                .gap(8.)
                .padding(16.)
                .radius(12.)
                .border(1., t.edge)
                .child(
                    text("Putar MP3, M4A, atau WAV dari perangkat.")
                        .font(theme::body())
                        .color(t.muted),
                )
                .child(pill("Buka file", true, t).key("file").on_press(pick)),
        )
        .child(
            row()
                .w_full()
                .items_center()
                .gap(8.)
                .child(
                    text(format!("Sesi ini · {} lagu", s.queue.len()))
                        .font(theme::emphasis())
                        .color(t.ink)
                        .grow(1.),
                )
                .child(pill("Buka antrean", false, t).key("open-queue").on_press(
                    move |s: &mut State| {
                        s.queue_open = true;
                        if layout.is_mobile() {
                            s.go(crate::state::Route::Player);
                        }
                    },
                )),
        );
    if let Some(track) = s.queue.current() {
        list = list.child(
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
