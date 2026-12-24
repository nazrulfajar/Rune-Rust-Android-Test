//! Permukaan pemutar: bar desktop, mini player, layar penuh, dan panel antrean.
//! Acuan Voidwave-Apple: 2067/2106 desktop (bilah 88 radius 30, panel 352),
//! 2085/2095/2130 mobile, 1233 rail; komponen 1205/1206/1207/1211/1197.

use super::controls::pill;
use super::theme::{self, Theme};
use crate::state::{Route, State};
use rune::{El, LiveRegion, ScrollSpec, Tx, col, el, hex, row, text};
use voidwave_sources::Track;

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
        "Menyiapkan audio\u{2026}".to_owned()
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

/// Baris artis dengan suffix sumber hanya bila detail saat ini adalah artis
/// lagu antrean (bukan "File lokal", URL, atau teks galat pemulihan).
fn detail_line(s: &State) -> String {
    let base = info(s);
    if s.loading.is_some() {
        return base;
    }
    let Some(track) = s.queue.current() else {
        return base;
    };
    if s.detail == track.artist && track.artist != "YouTube Music" {
        format!("{base} \u{b7} YouTube Music")
    } else {
        base
    }
}

/// Judul dan keterangan satu lagu. Gaya mengikuti permukaan tempat ia dipakai.
fn identity(
    s: &State,
    t: &Theme,
    title: rune::TextStyle,
    meta: rune::TextStyle,
    source_suffix: bool,
) -> El {
    col()
        .shrink()
        .gap(2.)
        .child(
            text(s.title.clone())
                .font(title)
                .color(t.ink)
                .live_region(LiveRegion::Polite)
                .truncate(),
        )
        .child(
            text(if source_suffix { detail_line(s) } else { info(s) })
                .font(meta)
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

/// Warna permukaan melayang desain (#28282a/#2a3030) di luar token tema.
fn bar_surface(t: &Theme) -> rune::Color {
    hex("#28282a").unwrap_or(t.control)
}

fn mini_surface(t: &Theme) -> rune::Color {
    hex("#2a3030").unwrap_or(t.bar)
}

/// Wash radial teal halus di zona atas pada lebar <600, mengikuti pola
/// gradien Beranda (screens::explore_section): primary 0,13 ke canvas 0.
fn mobile_wash(surface: El, width: f32, t: &Theme) -> El {
    if width >= 600. {
        return surface;
    }
    let span = width.max(1.);
    surface
        .fill(t.canvas)
        .radial_gradient(
            [0.5, 0.],
            [span * 0.9, span * 0.65],
            [(0., t.primary.alpha(0.13)), (1., t.canvas.alpha(0.))],
        )
}

/// Garis posisi tanpa interaksi; bilah geser hanya ada di layar penuh.
fn progress_track(played: f32, height: f32, track_color: rune::Color, t: &Theme) -> El {
    row()
        .w_full()
        .h(height)
        .radius(height / 2.)
        .fill(track_color)
        .child(
            el().h_full()
                .grow(played)
                .radius(height / 2.)
                .fill(t.primary),
        )
        .child(el().h_full().grow(1. - played))
}

/// Waktu dan posisi 4 unit untuk bilah bawah; teks 13/500 muted.
fn position_line(s: &State, t: &Theme) -> El {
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
        .child(progress_track(played, 4., t.bronze, t).grow(1.))
        .child(
            text(
                total
                    .map(clock)
                    .unwrap_or_else(|| "\u{2013}:\u{2013}\u{2013}".to_owned()),
            )
            .font(theme::caption())
            .color(t.muted),
        )
}

/// Penanda audio kecil: lima ketukan seperti "Status lagu" di desain.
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

fn status(s: &State, t: &Theme) -> El {
    let Some(p) = &s.player else {
        return el().hidden(true);
    };
    let playing = p.is_playing();
    row().items_center().gap(8.).child(meter(playing, t)).child(
        text(if playing { "Diputar" } else { "Dijeda" })
            .font(theme::caption())
            .color(if playing { t.highlight } else { t.ink }),
    )
}

fn cover_wave(seed: &str, size: f32, t: &Theme) -> El {
    let (bars, bar_w, gap) = if size >= 200. {
        (15, 6., 6.)
    } else if size >= 70. {
        (9, 3., 3.)
    } else {
        (5, 3., 2.)
    };
    let mut wave = row().items_center().gap(gap);
    for i in 0..bars {
        let h = if size >= 200. {
            24. + ((i * 7 + seed.len() * 3) % 6) as f32 * 10.
        } else {
            6. + ((i * 7 + seed.len() * 3) % 5) as f32 * 4.
        };
        wave = wave.child(
            el().w(bar_w)
                .h(h.min(size * 0.6))
                .radius(bar_w / 2.)
                .fill(if i == bars / 2 { t.coral } else { t.primary }),
        );
    }
    wave
}

/// Sampul tanpa aset gambar: bidang gelap motif gelombang, seperti pola layar lain.
fn cover(seed: &str, t: &Theme, size: f32) -> El {
    el().size(size, size)
        .radius(if size >= 120. { 16. } else { 8. })
        .fill(t.canvas)
        .border(1., t.edge)
        .center()
        .child(cover_wave(seed, size, t))
}

/// Tombol ikon bulat 48 tanpa latar, seperti set "Tombol ikon" 1205.
fn round_action(key: &'static str, glyph: &'static str, label: &'static str, t: &Theme) -> El {
    el().key(key)
        .size(48., 48.)
        .radius(900.)
        .center()
        .focusable(true)
        .label(label)
        .child(text(glyph).font(theme::track()).color(t.ink))
}

fn prev_button(s: &State, t: &Theme) -> El {
    if s.queue.has_previous() {
        round_action("prev", "\u{2039}", "Lagu sebelumnya", t)
            .on_press(|s: &mut State| s.play_previous())
    } else {
        el().hidden(true)
    }
}

fn next_button(s: &State, t: &Theme) -> El {
    if s.queue.has_next() {
        round_action("next", "\u{203a}", "Lagu berikutnya", t)
            .on_press(|s: &mut State| s.play_next())
    } else {
        el().hidden(true)
    }
}

/// Putar/jeda terisi set 1206: lingkaran primary, glif canvas.
fn play_button(s: &State, t: &Theme, size: f32) -> El {
    let playing = s.player.as_ref().is_some_and(|p| p.is_playing());
    el().key("toggle")
        .size(size, size)
        .radius(900.)
        .center()
        .fill(t.primary)
        .focusable(true)
        .label(if playing { "Jeda" } else { "Putar" })
        .on_press(|s: &mut State| s.toggle_playback())
        .child(
            text(if playing { "II" } else { "\u{25b6}" })
                .font(if size >= 64. {
                    rune::TextStyle::new(size * 0.38, 600.)
                } else {
                    theme::emphasis()
                })
                .color(t.canvas),
        )
}

/// Di mini player, putar/jeda adalah ikon biasa tanpa latar (frame 2085).
fn mini_toggle(s: &State, t: &Theme) -> El {
    let playing = s.player.as_ref().is_some_and(|p| p.is_playing());
    round_action(
        "toggle",
        if playing { "II" } else { "\u{25b6}" },
        if playing { "Jeda" } else { "Putar" },
        t,
    )
    .on_press(|s: &mut State| s.toggle_playback())
}

fn seek_button(label: &'static str, seconds: f32, t: &Theme) -> El {
    el().key(if seconds < 0. { "back10" } else { "forward10" })
        .size(48., 48.)
        .radius(900.)
        .center()
        .focusable(true)
        .label(if seconds < 0. {
            "Mundur 10 detik"
        } else {
            "Maju 10 detik"
        })
        .on_press(move |s: &mut State| s.seek_by(seconds as f64))
        .child(text(label).font(theme::caption()).color(t.ink))
}

#[derive(Clone, Copy, PartialEq)]
enum Controls {
    Full,
    Minimal,
}

fn transport(s: &State, t: &Theme, controls: Controls, play_size: f32, gap: f32) -> El {
    if s.player.is_none() {
        return el().hidden(true);
    }
    let full = controls == Controls::Full;
    row().w_full().items_center().justify_center().child(
        row()
            .gap(gap)
            .items_center()
            .justify_center()
            .child(prev_button(s, t))
            .child(if full {
                seek_button("-10", -10., t)
            } else {
                el().hidden(true)
            })
            .child(play_button(s, t, play_size))
            .child(if full {
                seek_button("+10", 10., t)
            } else {
                el().hidden(true)
            })
            .child(next_button(s, t)),
    )
}

fn needs_recovery(s: &State) -> bool {
    s.player.is_none() && s.loading.is_none() && !s.queue.is_empty()
}

/// "Coba lagi" set 1199: pil control, bukan aksi utama teal.
fn retry_button(t: &Theme) -> El {
    pill("Coba lagi", false, t)
        .key("retry")
        .label("Coba lagi")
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

fn official_button(t: &Theme, compact: bool) -> El {
    pill(
        if compact {
            "YouTube Music"
        } else {
            "Buka di YouTube Music"
        },
        false,
        t,
    )
    .key("official")
    .label("Buka di YouTube Music")
    .on_press(|s: &mut State, tx: &mut Tx| {
        if let Some(track) = s.queue.current()
            && tx.open_url(&track.link()).is_err()
        {
            s.detail = "Tidak bisa membuka tautan.".into();
        }
    })
}

/// Isi panel pemulihan; permukaan (mini/layar) disediakan pemanggil.
fn recovery_panel(s: &State, t: &Theme) -> El {
    let mut actions = row()
        .w_full()
        .gap(8.)
        .items_center()
        .flex_wrap()
        .child(retry_button(t));
    if s.queue.has_next() {
        actions = actions.child(skip_button(t));
    }
    actions = actions.child(official_button(t, false));
    col()
        .w_full()
        .gap(12.)
        .child(identity(s, t, theme::title(), theme::label(), false))
        .child(actions)
}

/// Aksi pemulihan sebaris agar bar desktop tetap ringkas.
fn recovery_inline(s: &State, t: &Theme, compact: bool) -> El {
    let mut actions = row().gap(8.).items_center().child(retry_button(t));
    if s.queue.has_next() {
        actions = actions.child(skip_button(t));
    }
    actions.child(official_button(t, compact))
}

/// Toggle antrean bilah lebar: ghost teks-saja, label selalu "Antrean",
/// glif \u{2261} di depan dan chevron \u{2304} (terbuka) / \u{2303} (tertutup) (1207).
fn queue_toggle_ghost(s: &State, t: &Theme) -> El {
    row()
        .key("queue-toggle")
        .h(48.)
        .px(12.)
        .items_center()
        .gap(8.)
        .focusable(true)
        .label(if s.queue_open {
            "Tutup antrean"
        } else {
            "Buka antrean"
        })
        .on_press(|s: &mut State| s.toggle_queue())
        .child(
            text("\u{2261}")
                .font(theme::track())
                .color(if s.queue_open { t.primary } else { t.ink }),
        )
        .child(text("Antrean").font(theme::emphasis()).color(t.ink))
        .child(
            text(if s.queue_open { "\u{2304}" } else { "\u{2303}" })
                .font(theme::emphasis())
                .color(t.ink),
        )
}

/// Tombol ikon antrean 48 untuk rail dan kepala layar penuh.
fn queue_toggle_round(s: &State, t: &Theme) -> El {
    el().key("queue-toggle")
        .size(48., 48.)
        .radius(900.)
        .center()
        .focusable(true)
        .fill(if s.queue_open { t.primary } else { t.control })
        .label(if s.queue_open {
            "Tutup antrean"
        } else {
            "Buka antrean"
        })
        .on_press(|s: &mut State| s.toggle_queue())
        .child(
            text("\u{2261}")
                .font(theme::track())
                .color(if s.queue_open { t.canvas } else { t.ink }),
        )
}

fn close_button(t: &Theme) -> El {
    el().key("queue-close")
        .size(48., 48.)
        .radius(900.)
        .center()
        .fill(t.control)
        .focusable(true)
        .label("Tutup antrean")
        .on_press(|s: &mut State, tx: &mut Tx| {
            s.close_queue();
            tx.focus("queue-toggle", true);
        })
        .child(text("\u{d7}").font(theme::track()).color(t.ink))
}

fn group_header(label: &'static str, style: rune::TextStyle, t: &Theme) -> El {
    text(label).font(style).color(t.ink).pt(16.).pb(8.)
}

/// Baris lagu: nomor, sampul 48, judul/artis, dan garis bawah sejajar teks.
/// Tinggi mengikuti varian desain (74 panel, 69 lembar ponsel, 64 kartu Berikutnya).
fn song_row(index: usize, track: &Track, height: f32, t: &Theme) -> El {
    col()
        .key(format!("queue-{index}"))
        .w_full()
        .focusable(true)
        .label(format!("{} \u{b7} {}", track.title, track.artist))
        .on_press(move |s: &mut State| s.play(index))
        .child(
            row()
                .w_full()
                .h(height - 1.)
                .items_center()
                .gap(8.)
                .child(
                    el().w(22.).center().child(
                        text(format!("{:02}", index + 1))
                            .font(theme::caption())
                            .color(t.ash),
                    ),
                )
                .child(cover(&track.title, t, 48.))
                .child(
                    col()
                        .grow(1.)
                        .shrink()
                        .min_w(0.)
                        .gap(2.)
                        .child(
                            text(track.title.clone())
                                .font(theme::title17())
                                .color(t.ink)
                                .truncate(),
                        )
                        .child(
                            text(track.artist.clone())
                                .font(theme::soft())
                                .color(t.muted)
                                .truncate(),
                        ),
                ),
        )
        .child(
            row()
                .w_full()
                .child(el().w(86.))
                .child(el().h(1.).grow(1.).fill(t.edge)),
        )
}

/// Baris sebelum/sesudah lagu aktif; lagu aktif sendiri tampil di kepala daftar.
fn queue_rows(s: &State, t: &Theme, row_height: f32, header: rune::TextStyle) -> El {
    let mut rows = col().w_full();
    if s.queue.is_empty() {
        return rows.child(
            text("Antrean kosong.")
                .font(theme::body())
                .color(t.muted)
                .pt(8.),
        );
    }
    let current = s.queue.current_index();
    let (mut seen_before, mut seen_after) = (false, false);
    for (index, track) in s.queue.entries().iter().enumerate() {
        if current == Some(index) {
            continue;
        }
        let before = current.is_some_and(|c| index < c);
        if before && !seen_before {
            rows = rows.child(group_header("Sebelumnya", header, t));
            seen_before = true;
        }
        if !before && current.is_some() && !seen_after {
            rows = rows.child(group_header("Berikutnya", header, t));
            seen_after = true;
        }
        rows = rows.child(song_row(index, track, row_height, t));
    }
    if current.is_some_and(|c| c + 1 >= s.queue.len()) {
        rows = rows.child(
            text("Tidak ada lagu berikutnya.")
                .font(theme::caption())
                .color(t.ash)
                .pt(12.),
        );
    }
    rows
}

fn queue_list(s: &State, t: &Theme, row_height: f32, header: rune::TextStyle) -> El {
    col()
        .key("queue-list")
        .w_full()
        .grow(1.)
        .shrink()
        .min_h(0.)
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .child(queue_rows(s, t, row_height, header))
}

/// Lagu aktif di kepala panel antrean: status, sampul 60, judul/artis.
fn current_block(s: &State, t: &Theme) -> El {
    let Some(index) = s.queue.current_index() else {
        return el().hidden(true);
    };
    let Some(track) = s.queue.current() else {
        return el().hidden(true);
    };
    col().w_full().gap(8.).child(status(s, t)).child(
        row()
            .key(format!("queue-{index}"))
            .w_full()
            .gap(16.)
            .items_center()
            .focusable(true)
            .label(format!("{} \u{b7} {}", track.title, track.artist))
            .on_press(move |s: &mut State| s.play(index))
            .child(cover(&track.title, t, 60.))
            .child(
                col()
                    .grow(1.)
                    .shrink()
                    .min_w(0.)
                    .gap(2.)
                    .child(
                        text(track.title.clone())
                            .font(theme::title())
                            .color(t.ink)
                            .truncate(),
                    )
                    .child(
                        text(track.artist.clone())
                            .font(theme::label())
                            .color(t.muted)
                            .truncate(),
                    ),
            ),
    )
}

/// Panel antrean 352 di kanan layar lebar (frame 2106), hanya dirender Wide.
pub(crate) fn queue_panel(s: &State, t: &Theme) -> El {
    row()
        .w(352.)
        .h_full()
        .min_h(0.)
        .child(el().w(1.).h_full().fill(t.edge))
        .child(
            col()
                .w(351.)
                .h_full()
                .min_h(0.)
                .fill(t.bar)
                .px(24.)
                .pt(20.)
                .gap(16.)
                .child(
                    row()
                        .w_full()
                        .items_center()
                        .gap(8.)
                        .child(
                            text("Antrean")
                                .font(theme::display())
                                .color(t.ink)
                                .grow(1.)
                                .truncate(),
                        )
                        .child(close_button(t)),
                )
                .child(current_block(s, t))
                .child(el().w_full().h(1.).fill(t.edge))
                .child(queue_list(s, t, 74., theme::mood())),
        )
}

/// Bar pemutar bawah 88 radius 30 untuk desktop dan rail (frame 2067/1233).
/// Transport di tengah; panel bawah hanya menampilkan posisi, bukan slider.
pub(crate) fn bar(s: &State, t: &Theme, width: f32) -> El {
    if s.title.is_empty() {
        return el().hidden(true);
    }
    let wide = width >= 960.;
    let title_style = if wide { theme::track() } else { theme::title() };
    let open_player = row()
        .key("player-open")
        .grow(1.)
        .shrink()
        .min_w(0.)
        .items_center()
        .focusable(true)
        .label(format!("Buka pemutar: {}", s.title))
        .on_press(|s: &mut State| {
            s.close_queue();
            s.go(Route::Player);
        })
        .child(identity(s, t, title_style, theme::label(), true));
    let main = if needs_recovery(s) {
        row()
            .w_full()
            .h_full()
            .px(20.)
            .gap(16.)
            .items_center()
            .child(open_player)
            .child(recovery_inline(s, t, !wide))
            .child(if wide {
                queue_toggle_ghost(s, t)
            } else {
                queue_toggle_round(s, t)
            })
    } else {
        let mut line = row()
            .w_full()
            .h_full()
            .px(20.)
            .gap(16.)
            .items_center()
            .child(open_player);
        if s.player.is_some() {
            let full = width >= 720.;
            let center_w = if wide {
                524.
            } else if full {
                286.
            } else {
                240.
            };
            line = line.child(
                col()
                    .w(center_w)
                    .gap(6.)
                    .child(transport(
                        s,
                        t,
                        if full {
                            Controls::Full
                        } else {
                            Controls::Minimal
                        },
                        if full { 64. } else { 48. },
                        if wide { 16. } else { 8. },
                    ))
                    .child(position_line(s, t)),
            );
        }
        line.child(if wide {
            queue_toggle_ghost(s, t)
        } else {
            queue_toggle_round(s, t)
        })
    };
    col().w_full().px(12.).pb(6.).child(
        col()
            .w_full()
            .h(88.)
            .radius(30.)
            .fill(bar_surface(t))
            .child(main),
    )
}

/// Mini player ponsel 64 radius 20 tepat di atas tab (frame 2085, set 1211),
/// atau panel pemulihan saat gagal.
pub(crate) fn mini(s: &State, t: &Theme, width: f32) -> El {
    if s.title.is_empty() {
        return el().hidden(true);
    }
    if needs_recovery(s) {
        return col().w_full().px(16.).pb(10.).child(
            col()
                .w_full()
                .radius(20.)
                .fill(mini_surface(t))
                .padding(16.)
                .gap(8.)
                .child(
                    row()
                        .key("player-open")
                        .h(48.)
                        .items_center()
                        .focusable(true)
                        .label(format!("Buka pemutar: {}", s.title))
                        .on_press(|s: &mut State| {
                            s.close_queue();
                            s.go(Route::Player);
                        })
                        .child(text("Buka pemutar").font(theme::label()).color(t.primary)),
                )
                .child(recovery_panel(s, t)),
        );
    }
    let mut buttons = row().items_center();
    if s.player.is_some() {
        if width >= 360. {
            buttons = buttons.child(prev_button(s, t));
        }
        buttons = buttons.child(mini_toggle(s, t));
        if width >= 360. {
            buttons = buttons.child(next_button(s, t));
        }
    }
    let title_style = if width < 360. {
        theme::label_bold()
    } else {
        theme::title()
    };
    let mut surface = col().w_full().radius(20.).fill(mini_surface(t)).child(
        row()
            .w_full()
            .h(61.)
            .pl(8.)
            .pr(6.)
            .gap(10.)
            .items_center()
            .child(cover(&s.title, t, 48.))
            .child(
                row()
                    .key("player-open")
                    .grow(1.)
                    .shrink()
                    .min_w(0.)
                    .items_center()
                    .gap(8.)
                    .focusable(true)
                    .label(format!("Buka pemutar: {}", s.title))
                    .on_press(|s: &mut State| {
                        s.close_queue();
                        s.go(Route::Player);
                    })
                    .child(
                        identity(s, t, title_style, theme::label(), false)
                            .grow(1.)
                            .shrink()
                            .min_w(0.),
                    ),
            )
            .child(buttons),
    );
    if let Some(p) = &s.player {
        surface = surface.child(row().w_full().h(3.).px(20.).child(progress_track(
            played_fraction(p.time(), p.duration()),
            3.,
            t.bronze,
            t,
        )));
    }
    col().w_full().px(16.).pb(10.).child(surface)
}

fn sheet_handle(t: &Theme, width: f32) -> El {
    if width >= 600. {
        return el().hidden(true);
    }
    row()
        .w_full()
        .justify_center()
        .pb(4.)
        .child(el().w(48.).h(5.).radius(3.).fill(t.ash))
}

fn screen_header(s: &State, t: &Theme, title: &'static str) -> El {
    row()
        .w_full()
        .h(48.)
        .items_center()
        .gap(8.)
        .child(
            el().size(48., 48.)
                .radius(900.)
                .center()
                .fill(t.group)
                .focusable(true)
                .label("Kembali")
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
                .child(text("\u{2304}").font(theme::track()).color(t.ink)),
        )
        .child(
            row()
                .grow(1.)
                .justify_center()
                .child(text(title).font(theme::heading()).color(t.ink)),
        )
        .child(queue_toggle_round(s, t))
}

fn now_title(s: &State, t: &Theme) -> El {
    row()
        .w_full()
        .gap(12.)
        .items_center()
        .child(
            col()
                .grow(1.)
                .shrink()
                .gap(4.)
                .child(
                    text(s.title.clone())
                        .font(theme::display())
                        .color(t.ink)
                        .live_region(LiveRegion::Polite)
                        .max_lines(2),
                )
                .child(
                    text(detail_line(s))
                        .font(theme::body())
                        .color(detail_color(s, t))
                        .live_region(LiveRegion::Polite)
                        .truncate(),
                ),
        )
        .child(status(s, t))
}

/// Bilah geser interaktif satu-satunya: area sentuh 48, nilai 0..1, ketuk/seret/panah.
fn seek_bar(s: &State, t: &Theme) -> El {
    let Some(p) = &s.player else {
        return el().hidden(true);
    };
    let total = p.duration();
    let played = played_fraction(p.time(), total);
    col()
        .w_full()
        .gap(2.)
        .child(
            el().key("seek")
                .w_full()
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
                    el().w_full()
                        .h(4.)
                        .child(el().h_full().w_frac(played).radius(2.).fill(t.primary))
                        .child(
                            el().absolute(0., -5.)
                                .left_frac(played)
                                .size(14., 14.)
                                .radius(900.)
                                .fill(t.primary),
                        )
                        .child(
                            el().absolute(0., 0.)
                                .left_frac(played)
                                .right_frac(0.)
                                .h_full()
                                .radius(2.)
                                .fill(t.bronze),
                        ),
                ),
        )
        .child(
            row()
                .w_full()
                .justify_between()
                .child(text(clock(p.time())).font(theme::caption()).color(t.muted))
                .child(
                    text(
                        total
                            .map(clock)
                            .unwrap_or_else(|| "\u{2013}:\u{2013}\u{2013}".to_owned()),
                    )
                    .font(theme::caption())
                    .color(t.muted),
                ),
        )
}

/// Kartu "Berikutnya" radius 20 di bawah transport layar penuh (frame 2095).
/// Antrean satu lagu menampilkan ringkasan sesi sebagai gantinya (frame 1270).
fn next_up(s: &State, t: &Theme) -> El {
    let Some(current) = s.queue.current_index() else {
        return el().hidden(true);
    };
    if s.queue.len() == 1 {
        return text("Antrean sesi \u{b7} 1 lagu")
            .font(theme::title())
            .color(t.ink);
    }
    let Some(track) = s.queue.entries().get(current + 1) else {
        return el().hidden(true);
    };
    col()
        .w_full()
        .gap(4.)
        .padding(16.)
        .radius(20.)
        .fill(t.group)
        .child(
            row()
                .w_full()
                .items_center()
                .gap(8.)
                .child(text("Berikutnya").font(theme::mood()).color(t.ink).grow(1.))
                .child(
                    text("\u{2303}")
                        .font(theme::track())
                        .color(t.ash),
                ),
        )
        .child(song_row(current + 1, track, 64., t))
}

/// Ukuran putar dan jarak transport layar penuh: 70 di ponsel (frame 2095), 68 desktop (set 1206).
fn play_size(width: f32) -> (f32, f32) {
    if width < 360. {
        (56., 4.)
    } else if width < 600. {
        (70., 16.)
    } else {
        (68., 12.)
    }
}

fn player_page(s: &State, t: &Theme, width: f32) -> El {
    let padding = if width >= 960. { 32. } else { 16. };
    let art = (width - 64.).clamp(180., 348.);
    let (play, gap) = play_size(width);
    let mut inner = col()
        .w_full()
        .max_w(720.)
        .self_center()
        .gap(16.)
        .child(sheet_handle(t, width))
        .child(screen_header(s, t, "Pemutar"))
        .child(
            row()
                .w_full()
                .justify_center()
                .child(cover(&s.title, t, art)),
        )
        .child(now_title(s, t))
        .child(seek_bar(s, t))
        .child(transport(s, t, Controls::Full, play, gap));
    if needs_recovery(s) {
        inner = inner.child(
            col()
                .w_full()
                .radius(16.)
                .fill(t.bar)
                .padding(16.)
                .child(recovery_panel(s, t)),
        );
    } else if !s.queue_open {
        inner = inner.child(next_up(s, t));
    }
    let page = col()
        .w_full()
        .h_full()
        .min_h(0.)
        .padding(padding)
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .child(inner);
    mobile_wash(page, width, t)
}

/// Lembar antrean ponsel (frame 2130): kepala ringkas, lalu lembar daftar 69.
fn queue_screen(s: &State, t: &Theme, width: f32) -> El {
    let padding = if width >= 960. { 32. } else { 16. };
    let (play, gap) = play_size(width);
    let screen = col()
        .w_full()
        .h_full()
        .min_h(0.)
        .padding(padding)
        .gap(16.)
        .child(sheet_handle(t, width))
        .child(screen_header(s, t, "Antrean"))
        .child(
            row()
                .w_full()
                .gap(16.)
                .items_center()
                .child(cover(&s.title, t, 84.))
                .child(
                    col()
                        .grow(1.)
                        .shrink()
                        .gap(4.)
                        .child(
                            text(s.title.clone())
                                .font(theme::track())
                                .color(t.ink)
                                .live_region(LiveRegion::Polite)
                                .truncate(),
                        )
                        .child(
                            text(detail_line(s))
                                .font(theme::body())
                                .color(detail_color(s, t))
                                .live_region(LiveRegion::Polite)
                                .truncate(),
                        ),
                ),
        )
        .child(seek_bar(s, t))
        .child(transport(s, t, Controls::Full, play, gap))
        .child(if needs_recovery(s) {
            col()
                .w_full()
                .radius(16.)
                .fill(t.bar)
                .padding(16.)
                .child(recovery_panel(s, t))
        } else {
            el().hidden(true)
        })
        .child(
            col()
                .w_full()
                .grow(1.)
                .shrink()
                .min_h(0.)
                .radius(20.)
                .fill(t.bar)
                .padding(20.)
                .child(queue_list(s, t, 69., theme::track())),
        );
    mobile_wash(screen, width, t)
}

/// Layar pemutar penuh untuk ponsel dan jendela; antrean Wide menyatu di kanan.
pub(crate) fn screen(s: &State, t: &Theme, width: f32) -> El {
    if s.queue_open && width >= 960. {
        return row()
            .w_full()
            .h_full()
            .min_h(0.)
            .child(player_page(s, t, width).grow(1.).min_w(0.))
            .child(queue_panel(s, t));
    }
    if s.queue_open {
        return queue_screen(s, t, width);
    }
    player_page(s, t, width)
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
