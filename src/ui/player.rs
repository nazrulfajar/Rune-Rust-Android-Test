//! Permukaan pemutar: panel bawah dan kontrol transport.

use super::controls::pill;
use super::theme::{self, Theme};
use crate::state::State;
use rune::{El, Tx, col, el, row, text};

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

fn header(s: &State, t: &Theme) -> El {
    col()
        .w_full()
        .gap(2.)
        .child(
            text(s.title.clone())
                .font(theme::track())
                .color(t.ink)
                .truncate()
                .w_full(),
        )
        .child(text(info(s)).font(theme::label()).color(t.muted).w_full())
}

fn recovery(s: &State, t: &Theme) -> El {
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

fn progress(s: &State, t: &Theme) -> El {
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
                .h(4.)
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

pub(crate) fn deck(s: &State, t: &Theme) -> El {
    if s.title.is_empty() {
        return el().hidden(true);
    }
    let mut panel = col()
        .w_full()
        .border(1., t.edge)
        .radius(12.)
        .padding(16.)
        .gap(8.)
        .child(header(s, t));
    if s.player.is_none() && s.loading.is_none() && !s.queue.is_empty() {
        panel = panel.child(recovery(s, t));
    }
    if s.player.is_some() {
        panel = panel.child(progress(s, t)).child(transport(s, t));
    }
    panel
}
