//! Permukaan pemutar: bar desktop, mini player, layar penuh, dan antrean.

use super::controls::{pill, queue_row};
use super::theme::{self, Theme};
use crate::state::{Route, State};
use rune::{El, ScrollSpec, Tx, col, el, row, text};

fn clock(t: f64) -> String {
    let seconds = t as u64;
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

fn info(s: &State) -> String {
    if s.loading.is_some() {
        "Menyiapkan audio…".to_owned()
    } else {
        s.detail.clone()
    }
}

fn title_block(s: &State, t: &Theme) -> El {
    col()
        .shrink()
        .gap(2.)
        .child(
            text(s.title.clone())
                .font(theme::emphasis())
                .color(t.ink)
                .truncate(),
        )
        .child(text(info(s)).font(theme::label()).color(t.muted).truncate())
}

fn progress(s: &State, t: &Theme, height: f32) -> El {
    let Some(p) = &s.player else {
        return el().hidden(true);
    };
    let duration = p.duration().unwrap_or(0.);
    let played = (p.time() / duration.max(1.)).clamp(0., 1.) as f32;
    row()
        .w_full()
        .gap(8.)
        .items_center()
        .child(text(clock(p.time())).font(theme::caption()).color(t.muted))
        .child(
            row()
                .grow(1.)
                .h(height)
                .radius(2.)
                .fill(t.bronze)
                .child(el().h_full().grow(played).radius(2.).fill(t.primary))
                .child(el().h_full().grow(1. - played)),
        )
        .child(text(clock(duration)).font(theme::caption()).color(t.muted))
}

fn seek_button(label: &'static str, seconds: f32, t: &Theme) -> El {
    pill(label, false, t)
        .label(if seconds < 0. {
            "Mundur 10 detik"
        } else {
            "Maju 10 detik"
        })
        .key(if seconds < 0. { "back10" } else { "forward10" })
        .on_press(move |s: &mut State| {
            if let Some(p) = &s.player {
                p.seek((p.time() + seconds as f64).max(0.));
            }
        })
}

fn transport(s: &State, t: &Theme) -> El {
    let Some(p) = &s.player else {
        return el().hidden(true);
    };
    let mut controls = row().w_full().center().gap(8.);
    if s.queue.has_previous() {
        controls = controls.child(
            pill("‹", false, t)
                .key("prev")
                .label("Lagu sebelumnya")
                .on_press(|s: &mut State| s.play_previous()),
        );
    }
    controls = controls
        .child(seek_button("−10", -10., t))
        .child(
            pill(if p.is_playing() { "Jeda" } else { "Putar" }, true, t)
                .key("toggle")
                .on_press(|s: &mut State| {
                    if let Some(p) = &s.player {
                        if p.is_playing() {
                            p.pause()
                        } else {
                            if s.ended {
                                p.seek(0.);
                                s.ended = false;
                            }
                            p.play()
                        }
                    }
                }),
        )
        .child(seek_button("+10", 10., t));
    if s.queue.has_next() {
        controls = controls.child(
            pill("›", false, t)
                .key("next")
                .label("Lagu berikutnya")
                .on_press(|s: &mut State| s.play_next()),
        );
    }
    controls
}

fn recovery(s: &State, t: &Theme) -> El {
    if s.player.is_some() || s.loading.is_some() || s.queue.is_empty() {
        return el().hidden(true);
    }
    let mut actions =
        row()
            .gap(8.)
            .w_full()
            .child(
                pill("Coba lagi", false, t)
                    .key("retry")
                    .on_press(|s: &mut State| {
                        if let Some(index) = s.queue.current_index() {
                            s.play(index);
                        }
                    }),
            );
    if s.queue.has_next() {
        actions = actions.child(
            pill("Lewati", false, t)
                .key("skip")
                .on_press(|s: &mut State| s.play_next()),
        );
    }
    col().w_full().gap(8.).child(actions).child(
        pill("Buka di YouTube Music", true, t)
            .key("official")
            .on_press(|s: &mut State, tx: &mut Tx| {
                if let Some(track) = s.queue.current()
                    && tx.open_url(&track.link()).is_err()
                {
                    s.detail = "Tidak bisa membuka tautan.".into();
                }
            }),
    )
}

fn queue_button(s: &State, t: &Theme) -> El {
    pill(
        if s.queue_open {
            "Tutup antrean"
        } else {
            "Antrean"
        },
        false,
        t,
    )
    .key("queue-toggle")
    .on_press(|s: &mut State| s.queue_open = !s.queue_open)
}

fn queue_list(s: &State, t: &Theme) -> El {
    let mut list = col()
        .key("queue-list")
        .w_full()
        .grow(1.)
        .shrink()
        .gap(2.)
        .scroll(ScrollSpec {
            stick_bottom: false,
        });
    if s.queue.is_empty() {
        return list.child(text("Antrean kosong.").font(theme::body()).color(t.muted));
    }
    for (index, track) in s.queue.entries().iter().enumerate() {
        list = list.child(queue_row(
            index,
            track,
            s.queue.current_index() == Some(index),
            t,
        ));
    }
    list
}

/// Panel antrean di kanan layar lebar dan tablet.
pub(crate) fn queue_panel(s: &State, t: &Theme) -> El {
    row()
        .h_full()
        .child(el().w(1.).h_full().fill(t.edge))
        .child(
            col()
                .w(340.)
                .h_full()
                .child(
                    row()
                        .w_full()
                        .h(56.)
                        .px(16.)
                        .items_center()
                        .gap(8.)
                        .child(
                            text(format!("Antrean · {}", s.queue.len()))
                                .font(theme::emphasis())
                                .color(t.ink)
                                .grow(1.),
                        )
                        .child(
                            pill("Tutup", false, t)
                                .key("queue-close")
                                .on_press(|s: &mut State| s.queue_open = false),
                        ),
                )
                .child(el().h(1.).w_full().fill(t.edge))
                .child(
                    col()
                        .w_full()
                        .grow(1.)
                        .shrink()
                        .padding(8.)
                        .child(queue_list(s, t)),
                ),
        )
}

fn needs_recovery(s: &State) -> bool {
    s.player.is_none() && s.loading.is_none() && !s.queue.is_empty()
}

/// Bar pemutar bawah untuk desktop dan tablet.
pub(crate) fn bar(s: &State, t: &Theme) -> El {
    if s.title.is_empty() {
        return el().hidden(true);
    }
    let mut bar = col()
        .w_full()
        .child(el().h(1.).w_full().fill(t.edge))
        .child(
            row()
                .w_full()
                .py(10.)
                .px(16.)
                .gap(16.)
                .items_center()
                .child(title_block(s, t).grow(1.))
                .child(
                    col()
                        .w(280.)
                        .gap(4.)
                        .child(progress(s, t, 4.))
                        .child(transport(s, t)),
                )
                .child(queue_button(s, t)),
        );
    if needs_recovery(s) {
        bar = bar.child(row().w_full().px(16.).pb(10.).gap(8.).child(recovery(s, t)));
    }
    bar
}

/// Mini player ponsel di atas tab bawah.
pub(crate) fn mini(s: &State, t: &Theme) -> El {
    if s.title.is_empty() {
        return el().hidden(true);
    }
    let playing = s.player.as_ref().is_some_and(|p| p.is_playing());
    col()
        .w_full()
        .child(el().h(1.).w_full().fill(t.edge))
        .child(
            row()
                .w_full()
                .h(60.)
                .px(12.)
                .gap(8.)
                .items_center()
                .child(
                    row()
                        .grow(1.)
                        .shrink()
                        .items_center()
                        .gap(8.)
                        .focusable(true)
                        .label("Buka pemutar")
                        .key("player-open")
                        .on_press(|s: &mut State| s.go(Route::Player))
                        .child(title_block(s, t).grow(1.))
                        .child(text("›").font(theme::track()).color(t.muted)),
                )
                .child(
                    pill(if playing { "Jeda" } else { "Putar" }, true, t)
                        .key("toggle")
                        .on_press(|s: &mut State| {
                            if let Some(p) = &s.player {
                                if p.is_playing() {
                                    p.pause()
                                } else {
                                    if s.ended {
                                        p.seek(0.);
                                        s.ended = false;
                                    }
                                    p.play()
                                }
                            }
                        }),
                ),
        )
        .child(row().w_full().px(12.).pb(8.).gap(8.).child(recovery(s, t)))
}

fn big_wave(seed: &str, t: &Theme) -> El {
    let mut bars = row().items_center().gap(6.);
    for i in 0..15 {
        let h = 20. + ((i * 7 + seed.len() * 3) % 6) as f32 * 10.;
        bars =
            bars.child(
                el().w(6.)
                    .h(h)
                    .radius(3.)
                    .fill(if i == 9 { t.coral } else { t.primary }),
            );
    }
    bars
}

/// Layar pemutar penuh untuk ponsel.
pub(crate) fn screen(s: &State, t: &Theme) -> El {
    let mut page = col()
        .w_full()
        .h_full()
        .padding(16.)
        .gap(16.)
        .child(
            row()
                .w_full()
                .items_center()
                .gap(8.)
                .child(
                    el().size(48., 48.)
                        .radius(900.)
                        .center()
                        .focusable(true)
                        .label("Kembali")
                        .border(1., t.edge)
                        .key("player-back")
                        .on_press(|s: &mut State| s.back())
                        .child(text("‹").font(theme::track()).color(t.ink)),
                )
                .child(
                    text("Pemutar")
                        .font(theme::emphasis())
                        .color(t.ink)
                        .grow(1.),
                )
                .child(queue_button(s, t)),
        )
        .child(
            col()
                .w_full()
                .grow(1.)
                .shrink()
                .radius(12.)
                .border(1., t.edge)
                .center()
                .gap(16.)
                .padding(16.)
                .child(big_wave(&s.title, t))
                .child(
                    text(s.title.clone())
                        .font(theme::track())
                        .color(t.ink)
                        .truncate()
                        .w_full(),
                )
                .child(
                    text(info(s))
                        .font(theme::label())
                        .color(t.muted)
                        .truncate()
                        .w_full(),
                ),
        )
        .child(progress(s, t, 4.))
        .child(transport(s, t))
        .child(recovery(s, t));
    if s.queue_open {
        page = page.child(
            col()
                .w_full()
                .h(220.)
                .gap(8.)
                .child(
                    text(format!("Antrean · {}", s.queue.len()))
                        .font(theme::emphasis())
                        .color(t.ink),
                )
                .child(queue_list(s, t)),
        );
    }
    page
}
