//! Penyusunan tampilan Rune dari State. Tanpa logika pemutaran.

use crate::state::{State, pick};
use rune::tok::type_;
use rune::{Cx, El, ScrollSpec, TextEdit, TextStyle, Tx, col, el, hex, row, text, text_input};

fn clock(t: f64) -> String {
    let seconds = t as u64;
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

fn button(label: &'static str, primary: bool) -> El {
    let (bg, fg) = if primary {
        ("#93E2D3", "#102B32")
    } else {
        ("#2A344C", "#F5F6FF")
    };
    el().h(46.0)
        .px(14.0)
        .radius(16.0)
        .center()
        .fill(hex(bg).unwrap())
        .focusable(true)
        .label(label)
        .child(text(label).font(type_::LABEL).color(hex(fg).unwrap()))
}

pub(crate) fn view(s: &State, cx: &mut Cx<State>) -> El {
    let [top, right, bottom, left] = cx.safe_area();
    let ink = hex("#F5F6FF").unwrap();
    let subtle = hex("#B5BED5").unwrap();
    let accent = hex("#93E2D3").unwrap();
    let panel = hex("#1D263D").unwrap();
    let mut logo = row().gap(3.0).items_center();
    for h in [11., 23., 15., 31., 21., 9.] {
        logo = logo.child(el().size(4., h).radius(2.).fill(accent));
    }
    let heading = row()
        .w_full()
        .items_center()
        .gap(10.)
        .child(logo)
        .child(
            text("Voidwave")
                .font(TextStyle::new(24., 720.))
                .color(ink)
                .grow(1.),
        )
        .child(button("Buka file", false).key("file").on_press(pick));
    let search = row()
        .w_full()
        .gap(8.)
        .child(
            text_input(&s.query, type_::BODY)
                .key("query")
                .label("Cari di YouTube Music")
                .placeholder("Lagu, artis, atau URL HTTPS", subtle)
                .color(ink)
                .grow(1.)
                .shrink()
                .h(46.)
                .padding(13.)
                .radius(16.)
                .fill(panel)
                .on_edit(|s: &mut State| &mut s.query)
                .on_submit(|s: &mut State, _| s.search()),
        )
        .child(button("Cari", true).key("search").on_press(State::search));
    let mut list = col()
        .key("songs")
        .w_full()
        .grow(1.)
        .shrink()
        .gap(6.)
        .scroll(ScrollSpec {
            stick_bottom: false,
        });
    if s.message.is_empty() {
        list = list
            .child(text("Jelajahi YouTube Music").font(type_::TITLE).color(ink))
            .child(
                text("Pilih suasana untuk mulai mencari.")
                    .font(type_::BODY)
                    .color(subtle),
            );
        for (name, query, color) in [
            ("Senja akustik", "akustik indonesia", "#F5B399"),
            ("Fokus", "lofi instrumental", "#BBAAF9"),
            ("Jazz malam", "jazz piano", "#93E2D3"),
            ("Indie lokal", "indie indonesia", "#ABC9FF"),
        ] {
            let mut grooves = row().items_center().gap(3.);
            for i in 0..15 {
                let h = 8. + (i * name.len() % 17) as f32 * 2.;
                grooves = grooves.child(el().size(3., h).radius(2.).fill(hex(color).unwrap()));
            }
            list = list.child(
                row()
                    .w_full()
                    .h(76.)
                    .px(16.)
                    .items_center()
                    .radius(14.)
                    .fill(panel)
                    .focusable(true)
                    .label(name)
                    .on_press(move |s: &mut State| {
                        if s.searching.is_none() {
                            s.query = TextEdit::new(query);
                            s.search();
                        }
                    })
                    .child(
                        text(name)
                            .font(TextStyle::new(18., 630.))
                            .color(ink)
                            .grow(1.),
                    )
                    .child(grooves),
            );
        }
    } else {
        list = list.child(
            text(s.message.clone())
                .w_full()
                .font(type_::BODY)
                .color(subtle),
        );
        for (i, t) in s.results.iter().enumerate() {
            list = list.child(
                row()
                    .key(format!("track-{i}"))
                    .w_full()
                    .items_center()
                    .h(60.)
                    .gap(12.)
                    .focusable(true)
                    .label(t.title.clone())
                    .on_press(move |s: &mut State| {
                        if s.loading.is_none() {
                            s.queue.set_tracks(s.results.clone());
                            s.play(i);
                        }
                    })
                    .child(
                        text(format!("{:02}", i + 1))
                            .font(type_::LABEL)
                            .color(accent),
                    )
                    .child(
                        col()
                            .grow(1.)
                            .shrink()
                            .gap(3.)
                            .child(
                                text(t.title.clone())
                                    .truncate()
                                    .font(TextStyle::new(16., 600.))
                                    .color(ink),
                            )
                            .child(
                                text(t.artist.clone())
                                    .truncate()
                                    .font(type_::BODY)
                                    .color(subtle),
                            ),
                    ),
            );
        }
    }
    let mut root = col()
        .w_full()
        .h_full()
        .fill(hex("#10172A").unwrap())
        .pt(top + 14.)
        .pl(left + 16.)
        .pr(right + 16.)
        .pb(bottom.max(cx.keyboard_inset()) + 12.)
        .gap(16.)
        .child(heading)
        .child(search)
        .child(list);
    if !s.title.is_empty() && cx.keyboard_inset() == 0. {
        let info = if s.loading.is_some() {
            "Menyiapkan audio…"
        } else {
            &s.detail
        };
        let mut deck = col()
            .w_full()
            .radius(18.)
            .padding(14.)
            .gap(6.)
            .fill(panel)
            .child(
                text(s.title.clone())
                    .font(type_::TITLE)
                    .color(ink)
                    .truncate()
                    .w_full(),
            )
            .child(
                text(info.to_owned())
                    .font(type_::BODY)
                    .color(subtle)
                    .w_full(),
            );
        if s.player.is_none() && s.loading.is_none() && !s.queue.is_empty() {
            let mut recovery =
                row()
                    .gap(8.)
                    .w_full()
                    .child(
                        button("Coba lagi", false)
                            .key("retry")
                            .on_press(|s: &mut State| {
                                if let Some(index) = s.queue.current_index() {
                                    s.play(index);
                                }
                            }),
                    );
            if s.queue.has_next() {
                recovery = recovery.child(
                    button("Lewati", false)
                        .key("skip")
                        .on_press(|s: &mut State| s.play_next()),
                );
            }
            deck = deck.child(recovery).child(
                button("Buka di YouTube Music", true)
                    .key("official")
                    .on_press(|s: &mut State, tx: &mut Tx| {
                        if let Some(t) = s.queue.current() {
                            if tx.open_url(&t.link()).is_err() {
                                s.detail = "Tidak bisa membuka tautan.".into();
                            }
                        }
                    }),
            );
        }
        if let Some(p) = &s.player {
            let duration = p.duration().unwrap_or(0.);
            let progress = (p.time() / duration.max(1.)).clamp(0., 1.) as f32;
            deck = deck.child(
                row()
                    .w_full()
                    .gap(8.)
                    .items_center()
                    .child(text(clock(p.time())).font(type_::LABEL).color(subtle))
                    .child(
                        row()
                            .grow(1.)
                            .h(4.)
                            .radius(2.)
                            .fill(subtle.alpha(0.25))
                            .child(el().h_full().grow(progress).radius(2.).fill(accent))
                            .child(el().h_full().grow(1. - progress)),
                    )
                    .child(text(clock(duration)).font(type_::LABEL).color(subtle)),
            );
            let mut controls = row().w_full().center().gap(6.);
            if s.queue.has_previous() {
                controls = controls.child(
                    button("‹", false)
                        .label("Lagu sebelumnya")
                        .on_press(|s: &mut State| s.play_previous()),
                );
            }
            controls =
                controls
                    .child(button("−10", false).label("Mundur 10 detik").on_press(
                        |s: &mut State| {
                            if let Some(p) = &s.player {
                                p.seek((p.time() - 10.).max(0.));
                            }
                        },
                    ))
                    .child(
                        button(if p.is_playing() { "Jeda" } else { "Putar" }, true).on_press(
                            |s: &mut State| {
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
                            },
                        ),
                    )
                    .child(button("+10", false).label("Maju 10 detik").on_press(
                        |s: &mut State| {
                            if let Some(p) = &s.player {
                                p.seek(p.time() + 10.);
                            }
                        },
                    ));
            if s.queue.has_next() {
                controls = controls.child(
                    button("›", false)
                        .label("Lagu berikutnya")
                        .on_press(|s: &mut State| s.play_next()),
                );
            }
            deck = deck.child(controls);
        }
        root = root.child(deck);
    }
    root
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mobile_search_validation() {
        let mut rt = rune::Runtime::new(
            State::default(),
            view,
            (360., 740.),
            rune::Env::new(true, 2.),
        );
        rt.frame(0.);
        let (x, y) = rt.find("search").unwrap();
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.02);
        assert!(rt.state.message.contains("160"));
    }
}
