//! Permukaan pemutar: bar desktop, mini player, layar penuh, dan antrean.

use super::controls::{pill, queue_row};
use super::theme::{self, Theme};
use crate::state::{Route, State};
use rune::{El, LiveRegion, ScrollSpec, Tx, col, el, row, text};

fn clock(t: f64) -> String {
    let seconds = t.max(0.) as u64;
    let (hours, minutes, secs) = (seconds / 3600, seconds % 3600 / 60, seconds % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{secs:02}")
    } else {
        format!("{minutes}:{secs:02}")
    }
}

fn info(s: &State) -> String {
    if s.loading.is_some() {
        "Menyiapkan audio…".to_owned()
    } else {
        s.detail.clone()
    }
}

/// Kegagalan memakai warna krem; petunjuk dan waktu tetap muted.
fn detail_color(s: &State, t: &Theme) -> rune::Color {
    if s.player.is_none() && s.loading.is_none() {
        t.ink
    } else {
        t.muted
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
                .live_region(LiveRegion::Polite)
                .truncate(),
        )
        .child(
            text(info(s))
                .font(theme::label())
                .color(detail_color(s, t))
                .live_region(LiveRegion::Polite)
                .truncate(),
        )
}

fn played_fraction(time: f64, duration: Option<f64>) -> f32 {
    duration
        .map(|d| (time / d.max(1.)).clamp(0., 1.) as f32)
        .unwrap_or(0.)
}

fn progress(s: &State, t: &Theme) -> El {
    let Some(p) = &s.player else {
        return el().hidden(true);
    };
    let total = p.duration();
    let played = played_fraction(p.time(), total);
    row()
        .w_full()
        .gap(8.)
        .items_center()
        .child(text(clock(p.time())).font(theme::caption()).color(t.muted))
        .child(
            row()
                .grow(1.)
                .h(4.)
                .radius(2.)
                .fill(t.bronze)
                .child(el().h_full().grow(played).radius(2.).fill(t.primary))
                .child(el().h_full().grow(1. - played)),
        )
        .child(
            text(total.map(clock).unwrap_or_else(|| "–:––".to_owned()))
                .font(theme::caption())
                .color(t.muted),
        )
}

/// Bilah geser dengan area sentuh 48 unit; ketuk, seret, atau panah untuk seek.
fn seek_bar(s: &State, t: &Theme) -> El {
    let Some(p) = &s.player else {
        return el().hidden(true);
    };
    let total = p.duration();
    let played = played_fraction(p.time(), total);
    row()
        .w_full()
        .gap(8.)
        .items_center()
        .child(text(clock(p.time())).font(theme::caption()).color(t.muted))
        .child(
            el().key("seek")
                .grow(1.)
                .h(48.)
                .items_center()
                .focusable(true)
                .label("Posisi putar")
                .role("slider")
                .range_value(played as f64, 0., 1.)
                .on_set_value(|s: &mut State, value: f64, _: &mut Tx| {
                    s.seek_to_fraction(value as f32)
                })
                .on_step(|s: &mut State, delta: i32, _: &mut Tx| s.seek_by(delta as f64 * 5.))
                .on_any_press(
                    |s: &mut State, _: rune::PointerButton, p: rune::PointerEvent, _: &mut Tx| {
                        if p.w > 0. {
                            s.seek_to_fraction(p.x / p.w);
                        }
                    },
                )
                .on_pointer_move_local(|s: &mut State, p: rune::PointerEvent, _: &mut Tx| {
                    if p.pressing && p.w > 0. {
                        s.seek_to_fraction(p.x / p.w);
                    }
                })
                .child(
                    row()
                        .w_full()
                        .h(4.)
                        .radius(2.)
                        .fill(t.bronze)
                        .child(el().h_full().grow(played).radius(2.).fill(t.primary))
                        .child(el().h_full().grow(1. - played)),
                ),
        )
        .child(
            text(total.map(clock).unwrap_or_else(|| "–:––".to_owned()))
                .font(theme::caption())
                .color(t.muted),
        )
}

fn seek_button(label: &'static str, seconds: f32, t: &Theme) -> El {
    pill(label, false, t)
        .label(if seconds < 0. {
            "Mundur 10 detik"
        } else {
            "Maju 10 detik"
        })
        .key(if seconds < 0. { "back10" } else { "forward10" })
        .on_press(move |s: &mut State| s.seek_by(seconds as f64))
}

#[derive(Clone, Copy, PartialEq)]
enum Controls {
    Full,
    Compact,
    Minimal,
}

fn transport(s: &State, t: &Theme, controls: Controls) -> El {
    let Some(p) = &s.player else {
        return el().hidden(true);
    };
    let play = pill(if p.is_playing() { "Jeda" } else { "Putar" }, true, t)
        .key("toggle")
        .on_press(|s: &mut State| s.toggle_playback());
    let back = seek_button("−10", -10., t);
    let forward = seek_button("+10", 10., t);
    let previous = if s.queue.has_previous() {
        pill("‹", false, t)
            .key("prev")
            .label("Lagu sebelumnya")
            .on_press(|s: &mut State| s.play_previous())
    } else {
        el().hidden(true)
    };
    let next = if s.queue.has_next() {
        pill("›", false, t)
            .key("next")
            .label("Lagu berikutnya")
            .on_press(|s: &mut State| s.play_next())
    } else {
        el().hidden(true)
    };
    match controls {
        Controls::Full => {
            let center = row()
                .gap(8.)
                .items_center()
                .child(back)
                .child(play)
                .child(forward);
            row()
                .w_full()
                .items_center()
                .child(row().grow(1.).justify_end().child(previous))
                .child(center)
                .child(row().grow(1.).justify_start().child(next))
        }
        Controls::Compact => {
            let center = row()
                .gap(8.)
                .items_center()
                .justify_center()
                .child(back)
                .child(play)
                .child(forward);
            col().w_full().gap(8.).child(center).child(
                row()
                    .w_full()
                    .items_center()
                    .child(row().grow(1.).justify_end().child(previous))
                    .child(row().grow(1.).justify_start().child(next)),
            )
        }
        Controls::Minimal => row()
            .w_full()
            .items_center()
            .child(row().grow(1.).justify_end().child(previous))
            .child(play)
            .child(row().grow(1.).justify_start().child(next)),
    }
}

fn needs_recovery(s: &State) -> bool {
    s.player.is_none() && s.loading.is_none() && !s.queue.is_empty()
}

fn retry_button(t: &Theme) -> El {
    pill("Coba lagi", false, t)
        .key("retry")
        .on_press(|s: &mut State| {
            if let Some(index) = s.queue.current_index() {
                s.play(index);
            }
        })
}

fn skip_button(t: &Theme) -> El {
    pill("Lewati", false, t)
        .key("skip")
        .on_press(|s: &mut State| s.play_next())
}

fn official_button(t: &Theme) -> El {
    pill("Buka di YouTube Music", true, t)
        .key("official")
        .on_press(|s: &mut State, tx: &mut Tx| {
            if let Some(track) = s.queue.current()
                && tx.open_url(&track.link()).is_err()
            {
                s.detail = "Tidak bisa membuka tautan.".into();
            }
        })
}

/// Panel pemulihan bertumpuk untuk ponsel.
fn recovery(s: &State, t: &Theme) -> El {
    if !needs_recovery(s) {
        return el().hidden(true);
    }
    let mut actions = row().gap(8.).w_full().child(retry_button(t));
    if s.queue.has_next() {
        actions = actions.child(skip_button(t));
    }
    col()
        .w_full()
        .gap(8.)
        .child(actions)
        .child(official_button(t))
}

/// Aksi pemulihan sebaris agar bar desktop tetap 72–88 unit.
fn recovery_inline(s: &State, t: &Theme) -> El {
    let mut actions = row().gap(8.).items_center().child(retry_button(t));
    if s.queue.has_next() {
        actions = actions.child(skip_button(t));
    }
    actions.child(official_button(t))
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

fn queue_rows(s: &State, t: &Theme) -> El {
    let mut rows = col().w_full().gap(2.);
    if s.queue.is_empty() {
        return rows.child(text("Antrean kosong.").font(theme::body()).color(t.muted));
    }
    for (index, track) in s.queue.entries().iter().enumerate() {
        rows = rows.child(queue_row(
            index,
            track,
            s.queue.current_index() == Some(index),
            t,
        ));
    }
    rows
}

fn queue_list(s: &State, t: &Theme) -> El {
    col()
        .key("queue-list")
        .w_full()
        .grow(1.)
        .shrink()
        .min_h(0.)
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .child(queue_rows(s, t))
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
                .min_h(0.)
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
                        .child(pill("Tutup", false, t).key("queue-close").on_press(
                            |s: &mut State, tx: &mut Tx| {
                                s.queue_open = false;
                                tx.focus("queue-toggle", true);
                            },
                        )),
                )
                .child(el().h(1.).w_full().fill(t.edge))
                .child(
                    col()
                        .w_full()
                        .grow(1.)
                        .shrink()
                        .min_h(0.)
                        .padding(8.)
                        .child(queue_list(s, t)),
                ),
        )
}

/// Bar pemutar bawah untuk desktop dan tablet.
pub(crate) fn bar(s: &State, t: &Theme, width: f32) -> El {
    if s.title.is_empty() {
        return el().hidden(true);
    }
    let main = if needs_recovery(s) {
        row()
            .w_full()
            .py(12.)
            .px(16.)
            .gap(16.)
            .items_center()
            .child(title_block(s, t).grow(1.))
            .child(recovery_inline(s, t))
    } else {
        let controls = if width < 720. {
            Controls::Minimal
        } else {
            Controls::Full
        };
        row()
            .w_full()
            .py(10.)
            .px(16.)
            .gap(16.)
            .items_center()
            .child(title_block(s, t).grow(1.))
            .child(
                col()
                    .w(if width < 720. { 200. } else { 320. })
                    .gap(4.)
                    .child(progress(s, t))
                    .child(transport(s, t, controls)),
            )
            .child(queue_button(s, t))
    };
    col()
        .w_full()
        .child(el().h(1.).w_full().fill(t.edge))
        .child(main)
}

/// Mini player ponsel di atas tab bawah, atau panel pemulihan saat gagal.
pub(crate) fn mini(s: &State, t: &Theme) -> El {
    if s.title.is_empty() {
        return el().hidden(true);
    }
    if needs_recovery(s) {
        return col()
            .w_full()
            .child(el().h(1.).w_full().fill(t.edge))
            .child(row().w_full().px(12.).py(8.).gap(8.).child(recovery(s, t)));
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
                        .label(format!("Buka pemutar: {}", s.title))
                        .key("player-open")
                        .on_press(|s: &mut State| s.go(Route::Player))
                        .child(title_block(s, t).grow(1.))
                        .child(text("›").font(theme::track()).color(t.muted)),
                )
                .child(
                    pill(if playing { "Jeda" } else { "Putar" }, true, t)
                        .key("toggle")
                        .on_press(|s: &mut State| s.toggle_playback()),
                ),
        )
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

fn screen_header(s: &State, t: &Theme) -> El {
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
                .on_press(|s: &mut State, tx: &mut Tx| {
                    let opener = if s.back_stack.last() == Some(&Route::Library) {
                        "open-queue"
                    } else {
                        "player-open"
                    };
                    s.back();
                    tx.focus(opener, true);
                })
                .child(text("‹").font(theme::track()).color(t.ink)),
        )
        .child(
            text("Pemutar")
                .font(theme::emphasis())
                .color(t.ink)
                .grow(1.),
        )
        .child(queue_button(s, t))
}

fn artwork(s: &State, t: &Theme) -> El {
    col()
        .w_full()
        .h(260.)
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
                .live_region(LiveRegion::Polite)
                .max_lines(2)
                .w_full(),
        )
        .child(
            text(info(s))
                .font(theme::label())
                .color(detail_color(s, t))
                .live_region(LiveRegion::Polite)
                .truncate()
                .w_full(),
        )
}

/// Layar pemutar penuh untuk ponsel.
pub(crate) fn screen(s: &State, t: &Theme, width: f32) -> El {
    let mut page = col()
        .w_full()
        .h_full()
        .padding(16.)
        .gap(16.)
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .child(screen_header(s, t))
        .child(artwork(s, t))
        .child(seek_bar(s, t))
        .child(transport(
            s,
            t,
            if width < 480. {
                Controls::Compact
            } else {
                Controls::Full
            },
        ))
        .child(recovery(s, t));
    if s.queue_open {
        page = page.child(
            col()
                .w_full()
                .gap(8.)
                .child(
                    text(format!("Antrean · {}", s.queue.len()))
                        .font(theme::emphasis())
                        .color(t.ink),
                )
                .child(queue_rows(s, t)),
        );
    }
    page
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_handles_unknown_duration() {
        assert_eq!(played_fraction(30., Some(60.)), 0.5);
        assert_eq!(played_fraction(30., None), 0.);
        assert_eq!(played_fraction(90., Some(60.)), 1.);
        assert_eq!(played_fraction(-1., Some(60.)), 0.);
    }

    #[test]
    fn clock_includes_hours() {
        assert_eq!(clock(65.), "1:05");
        assert_eq!(clock(3661.), "1:01:01");
        assert_eq!(clock(-5.), "0:00");
    }
}
