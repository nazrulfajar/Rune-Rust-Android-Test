//! Komposisi tampilan Rune: shell responsif, layar, dan permukaan pemutar.
//! Tanpa logika pemutaran.

mod controls;
mod layout;
mod nav;
mod player;
mod screens;
mod theme;

use self::layout::Layout;
use self::theme::Theme;
use crate::state::{Route, State};
use rune::{Cx, El, col, row};

pub(crate) fn view(s: &State, cx: &mut Cx<State>) -> El {
    let theme = Theme::dark();
    let [top, right, bottom, left] = cx.safe_area();
    let width = cx.window_width() - left - right;
    let layout = Layout::for_width(width);
    let content_width = width
        - layout.nav_width()
        - if s.queue_open && !layout.is_mobile() {
            352.
        } else {
            0.
        };
    let body = if s.route == Route::Player {
        col()
            .w_full()
            .grow(1.)
            .min_h(0.)
            .child(player::screen(s, &theme, width))
    } else {
        let content = match s.route {
            Route::Home => screens::home(s, &theme, layout, content_width),
            Route::Search => screens::search(s, &theme, layout),
            Route::Library => screens::library(s, &theme, layout),
            // Rute pemutar selalu dirender penuh di atas, arm ini hanya untuk kelengkapan.
            Route::Player => screens::home(s, &theme, layout, content_width),
        };
        let main = col()
            .grow(1.)
            .shrink()
            .min_h(0.)
            .child(nav::topbar(s, &theme, layout, width))
            .child(content);
        match layout {
            Layout::Mobile => col()
                .w_full()
                .grow(1.)
                .min_h(0.)
                .child(main)
                .child(player::mini(s, &theme, width))
                .child(nav::tabbar(s, &theme, width)),
            Layout::Medium => {
                let mut stage = row()
                    .w_full()
                    .grow(1.)
                    .min_h(0.)
                    .child(nav::rail(s, &theme))
                    .child(main);
                if s.queue_open {
                    stage = stage.child(player::queue_panel(s, &theme));
                }
                col()
                    .w_full()
                    .grow(1.)
                    .min_h(0.)
                    .child(stage)
                    .child(player::bar(s, &theme, width))
            }
            Layout::Wide => {
                let mut stage = row()
                    .w_full()
                    .grow(1.)
                    .min_h(0.)
                    .child(nav::sidebar(s, &theme))
                    .child(main);
                if s.queue_open {
                    stage = stage.child(player::queue_panel(s, &theme));
                }
                col()
                    .w_full()
                    .grow(1.)
                    .min_h(0.)
                    .child(stage)
                    .child(player::bar(s, &theme, width))
            }
        }
    };
    col()
        .w_full()
        .h_full()
        .fill(theme.canvas)
        .pt(top)
        .pb(bottom.max(cx.keyboard_inset()))
        .pl(left)
        .pr(right)
        .on_back_gesture(
            |s: &mut State, event: rune::BackGestureEvent, _: &mut rune::Tx| {
                if event != rune::BackGestureEvent::Committed {
                    return false;
                }
                if s.queue_open {
                    s.close_queue();
                    true
                } else if s.route != Route::Home || !s.back_stack.is_empty() {
                    s.back();
                    true
                } else {
                    false
                }
            },
        )
        .child(body)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rune::TextEdit;
    use voidwave_sources::Track;

    fn app(size: (f32, f32), state: State) -> rune::Runtime<State> {
        rune::Runtime::new(state, view, size, rune::Env::new(true, 2.))
    }

    fn click(rt: &mut rune::Runtime<State>, key: &str) {
        let (x, y) = rt.find(key).unwrap_or_else(|| panic!("missing {key}"));
        rt.pointer_down(x, y);
        rt.pointer_up(x, y);
        rt.frame(0.02);
    }

    fn with_title() -> State {
        State {
            title: "A".into(),
            ..State::default()
        }
    }

    fn with_track() -> State {
        let mut state = State {
            title: "A".into(),
            ..State::default()
        };
        state
            .queue
            .set_tracks(vec![Track::new("A", "B", "abc-123_AAA")]);
        state
    }

    #[test]
    fn mobile_tabs_switch_routes() {
        let mut rt = app((360., 740.), State::default());
        rt.frame(0.);
        assert!(rt.find("tabbar").is_some());
        click(&mut rt, "nav-search");
        assert_eq!(rt.state.route, Route::Search);
        click(&mut rt, "nav-library");
        assert_eq!(rt.state.route, Route::Library);
        click(&mut rt, "nav-home");
        assert_eq!(rt.state.route, Route::Home);
    }

    #[test]
    fn rail_switches_routes_on_tablet_width() {
        let mut rt = app((768., 800.), State::default());
        rt.frame(0.);
        assert!(rt.find("rail").is_some());
        click(&mut rt, "nav-library");
        assert_eq!(rt.state.route, Route::Library);
    }

    #[test]
    fn sidebar_switches_routes_on_wide_windows() {
        let mut rt = app((1200., 800.), State::default());
        rt.frame(0.);
        assert!(rt.find("sidebar").is_some());
        click(&mut rt, "nav-search");
        assert_eq!(rt.state.route, Route::Search);
    }

    #[test]
    fn shell_variant_follows_width() {
        for (width, key) in [
            (320., "tabbar"),
            (460., "tabbar"),
            (768., "rail"),
            (1200., "sidebar"),
        ] {
            let mut rt = app((width, 800.), State::default());
            rt.frame(0.);
            assert!(rt.find(key).is_some(), "width {width} missing {key}");
        }
    }

    #[test]
    fn back_returns_to_the_previous_route() {
        // Cari mobile tidak punya back (frame 1260, nav::topbar); back
        // top bar diuji dari Cari desktop, kontraknya sama: kembali ke
        // rute sebelumnya.
        let mut rt = app((1200., 800.), State::default());
        rt.frame(0.);
        click(&mut rt, "nav-search");
        click(&mut rt, "top-back");
        assert_eq!(rt.state.route, Route::Home);
    }

    #[test]
    fn search_validation_survives_navigation() {
        let mut rt = app((360., 740.), State::default());
        rt.frame(0.);
        click(&mut rt, "nav-search");
        click(&mut rt, "search");
        assert!(rt.state.message.contains("160"));
    }

    #[test]
    fn search_from_the_search_tab_fills_results() {
        let state = State {
            route: Route::Search,
            results: vec![Track::new("A", "B", "abc-123_AAA")],
            ..State::default()
        };
        let mut rt = app((360., 740.), state);
        rt.frame(0.);
        assert!(rt.find("track-0").is_some());
    }

    #[test]
    fn query_survives_tab_changes() {
        let state = State {
            query: TextEdit::new("senja"),
            ..State::default()
        };
        let mut rt = app((360., 740.), state);
        rt.frame(0.);
        click(&mut rt, "nav-search");
        click(&mut rt, "nav-home");
        assert_eq!(rt.state.query.text, "senja");
    }

    #[test]
    fn library_offers_only_available_actions() {
        let mut rt = app((360., 740.), State::default());
        rt.frame(0.);
        click(&mut rt, "nav-library");
        assert_eq!(rt.state.route, Route::Library);
        assert!(rt.find("file").is_some());
    }

    #[test]
    fn queue_survives_tab_changes() {
        let mut rt = app((360., 740.), with_track());
        rt.frame(0.);
        click(&mut rt, "nav-search");
        click(&mut rt, "nav-home");
        assert!(!rt.state.queue.is_empty());
        assert_eq!(rt.state.queue.current_index(), Some(0));
    }

    #[test]
    fn queue_panel_toggles_on_wide_windows() {
        let mut rt = app((1200., 800.), with_title());
        rt.frame(0.);
        click(&mut rt, "queue-toggle");
        assert!(rt.state.queue_open);
        assert!(rt.find("queue-close").is_some());
        click(&mut rt, "queue-close");
        assert!(!rt.state.queue_open);
        assert!(rt.find("queue-close").is_none());
    }

    #[test]
    fn player_screen_opens_from_the_mini_player() {
        let mut rt = app((360., 740.), with_title());
        rt.frame(0.);
        click(&mut rt, "player-open");
        assert_eq!(rt.state.route, Route::Player);
        click(&mut rt, "queue-toggle");
        assert!(rt.state.queue_open);
        click(&mut rt, "player-back");
        assert_eq!(rt.state.route, Route::Home);
        assert!(!rt.state.queue_open);
    }

    #[test]
    fn queue_panel_toggles_on_tablet_width() {
        let mut rt = app((768., 800.), with_title());
        rt.frame(0.);
        click(&mut rt, "rail-queue");
        assert!(rt.state.queue_open);
        assert!(rt.find("queue-close").is_some());
    }

    #[test]
    fn system_back_closes_the_tablet_queue_first() {
        let mut rt = app((768., 800.), with_title());
        rt.frame(0.);
        click(&mut rt, "rail-queue");
        assert!(rt.state.queue_open);
        rt.back_gesture(rune::BackGestureEvent::Committed);
        rt.frame(0.02);
        assert!(!rt.state.queue_open);
        assert_eq!(rt.state.route, Route::Home);
    }

    #[test]
    fn system_back_follows_the_route_history() {
        let mut rt = app((360., 740.), State::default());
        rt.frame(0.);
        click(&mut rt, "nav-search");
        rt.back_gesture(rune::BackGestureEvent::Committed);
        rt.frame(0.02);
        assert_eq!(rt.state.route, Route::Home);
    }

    #[test]
    fn system_back_closes_the_queue_first() {
        let mut rt = app((360., 740.), with_title());
        rt.frame(0.);
        click(&mut rt, "player-open");
        click(&mut rt, "queue-toggle");
        assert!(rt.state.queue_open);
        rt.back_gesture(rune::BackGestureEvent::Committed);
        rt.frame(0.02);
        assert!(!rt.state.queue_open);
        assert_eq!(rt.state.route, Route::Player);
    }

    #[test]
    fn library_opens_the_queue_on_mobile() {
        let mut rt = app((360., 740.), with_track());
        rt.frame(0.);
        click(&mut rt, "nav-library");
        click(&mut rt, "open-queue");
        assert_eq!(rt.state.route, Route::Player);
        assert!(rt.state.queue_open);
    }

    #[test]
    fn long_titles_do_not_break_the_player() {
        let state = State {
            route: Route::Player,
            title: "Judul lagu yang sangat panjang ".repeat(8),
            ..State::default()
        };
        let mut rt = app((320., 640.), state);
        rt.frame(0.);
        assert!(rt.find("player-back").is_some());
    }

    #[cfg(windows)]
    #[test]
    fn mini_controls_at_320_toggle_only() {
        let mut wav = Vec::new();
        wav.extend_from_slice(b"RIFF");
        wav.extend_from_slice(&36u32.to_le_bytes());
        wav.extend_from_slice(b"WAVEfmt ");
        wav.extend_from_slice(&16u32.to_le_bytes());
        wav.extend_from_slice(&1u16.to_le_bytes());
        wav.extend_from_slice(&1u16.to_le_bytes());
        wav.extend_from_slice(&8000u32.to_le_bytes());
        wav.extend_from_slice(&16000u32.to_le_bytes());
        wav.extend_from_slice(&2u16.to_le_bytes());
        wav.extend_from_slice(&16u16.to_le_bytes());
        wav.extend_from_slice(b"data");
        wav.extend_from_slice(&16u32.to_le_bytes());
        wav.extend_from_slice(&[0u8; 16]);
        let mut state = with_title();
        state.queue.set_tracks(vec![
            Track::new("A", "B", "abc-123_AAA"),
            Track::new("C", "D", "def-456_BBB"),
            Track::new("E", "F", "ghi-789_CCC"),
        ]);
        state.queue.select(1);
        state.player = Some(crate::windows::Player::audio(
            rune::MediaStream::from_bytes(wav.into(), "audio/wav", "wav").into(),
        ));
        let mut rt = app((320., 740.), state);
        rt.frame(0.);
        // Di bawah 360 mini hanya menampilkan toggle (player::mini).
        assert!(rt.find("toggle").is_some(), "missing toggle at 320");
        assert!(rt.find("prev").is_none(), "prev should be absent at 320");
        assert!(rt.find("next").is_none(), "next should be absent at 320");
    }

    #[test]
    fn player_route_covers_the_shell() {
        let state = State {
            route: Route::Player,
            ..State::default()
        };
        let mut rt = app((1200., 800.), state);
        rt.frame(0.);
        assert!(rt.find("player-back").is_some());
        assert!(rt.find("sidebar").is_none());
    }

    #[cfg(windows)]
    #[test]
    fn transport_renders_with_a_player() {
        let mut wav = Vec::new();
        wav.extend_from_slice(b"RIFF");
        wav.extend_from_slice(&36u32.to_le_bytes());
        wav.extend_from_slice(b"WAVEfmt ");
        wav.extend_from_slice(&16u32.to_le_bytes());
        wav.extend_from_slice(&1u16.to_le_bytes());
        wav.extend_from_slice(&1u16.to_le_bytes());
        wav.extend_from_slice(&8000u32.to_le_bytes());
        wav.extend_from_slice(&16000u32.to_le_bytes());
        wav.extend_from_slice(&2u16.to_le_bytes());
        wav.extend_from_slice(&16u16.to_le_bytes());
        wav.extend_from_slice(b"data");
        wav.extend_from_slice(&16u32.to_le_bytes());
        wav.extend_from_slice(&[0u8; 16]);
        let mut state = with_track();
        state.player = Some(crate::windows::Player::audio(
            rune::MediaStream::from_bytes(wav.into(), "audio/wav", "wav").into(),
        ));
        let mut rt = app((360., 740.), state);
        rt.frame(0.);
        click(&mut rt, "player-open");
        for key in ["toggle", "back10", "forward10", "seek"] {
            assert!(rt.find(key).is_some(), "missing {key}");
        }
        assert!(rt.find("prev").is_none());
        assert!(rt.find("next").is_none());
    }

    #[cfg(windows)]
    #[test]
    fn mini_single_track_at_460_toggle_only() {
        let mut wav = Vec::new();
        wav.extend_from_slice(b"RIFF");
        wav.extend_from_slice(&36u32.to_le_bytes());
        wav.extend_from_slice(b"WAVEfmt ");
        wav.extend_from_slice(&16u32.to_le_bytes());
        wav.extend_from_slice(&1u16.to_le_bytes());
        wav.extend_from_slice(&1u16.to_le_bytes());
        wav.extend_from_slice(&8000u32.to_le_bytes());
        wav.extend_from_slice(&16000u32.to_le_bytes());
        wav.extend_from_slice(&2u16.to_le_bytes());
        wav.extend_from_slice(&16u16.to_le_bytes());
        wav.extend_from_slice(b"data");
        wav.extend_from_slice(&16u32.to_le_bytes());
        wav.extend_from_slice(&[0u8; 16]);
        let mut state = with_track();
        state.player = Some(crate::windows::Player::audio(
            rune::MediaStream::from_bytes(wav.into(), "audio/wav", "wav").into(),
        ));
        let mut rt = app((460., 740.), state);
        rt.frame(0.);
        // Antrean satu lagu: prev/next disembunyikan karena queue tak
        // punya previous/next, walau lebar 460 mengizinkan keduanya.
        assert!(rt.find("toggle").is_some(), "missing toggle at 460");
        assert!(rt.find("prev").is_none(), "prev present for single track");
        assert!(rt.find("next").is_none(), "next present for single track");
    }

    #[test]
    fn failed_search_shows_retry() {
        let state = State {
            route: Route::Search,
            query: TextEdit::new("senja"),
            message: "Pencarian gagal. Periksa koneksi lalu coba lagi.".into(),
            ..State::default()
        };
        let mut rt = app((360., 740.), state);
        rt.frame(0.);
        assert!(rt.find("search-retry").is_some());
    }

    #[test]
    fn empty_search_shows_empty_state_without_retry() {
        let state = State {
            route: Route::Search,
            results: vec![],
            message: "0 lagu dari YouTube Music".into(),
            ..State::default()
        };
        let mut rt = app((360., 740.), state);
        rt.frame(0.);
        assert!(rt.find("search-empty").is_some());
        assert!(rt.find("search-retry").is_none());
    }

    #[test]
    fn recovery_actions_at_320_and_1200() {
        // Susunan seperti denied_song di state.rs: antrean dua lagu,
        // judul terisi, detail galat login, player kosong (recovery).
        for size in [(320., 740.), (1200., 800.)] {
            let mut state = State::default();
            state.title = "A".into();
            state.queue.set_tracks(vec![
                Track::new("A", "B", "abc-123_AAA"),
                Track::new("C", "D", "def-456_BBB"),
            ]);
            state.detail = "YouTube meminta login. Lanjutkan di YouTube Music.".into();
            let mut rt = app(size, state);
            rt.frame(0.);
            for key in ["official", "skip", "retry"] {
                assert!(rt.find(key).is_some(), "missing {key} at {size:?}");
            }
            assert!(rt.state.player.is_none());
            assert_eq!(rt.state.queue.current_index(), Some(0));
        }
    }

    #[test]
    fn long_title_search_row_renders_at_320() {
        let state = State {
            route: Route::Search,
            results: vec![Track::new(
                "Judul lagu yang sangat panjang ".repeat(8),
                "Artis",
                "abc-123_AAA",
            )],
            ..State::default()
        };
        let mut rt = app((320., 740.), state);
        rt.frame(0.);
        assert!(rt.find("track-0").is_some());
    }

    #[test]
    fn long_title_home_queue_renders_at_320() {
        let mut state = State::default();
        state.queue.set_tracks(vec![Track::new(
            "Judul lagu yang sangat panjang ".repeat(8),
            "Artis",
            "abc-123_AAA",
        )]);
        let mut rt = app((320., 740.), state);
        rt.frame(0.);
        // queue_tile tidak punya key; header antrean membuktikan seksi
        // antrean Beranda ter-render. Overflow teks tidak diasertakan.
        assert!(rt.find("home-queue").is_some());
    }

    #[test]
    fn home_explore_content_within_window() {
        let mut rt = app((1100., 760.), State::default());
        rt.frame(0.);
        for key in ["explore", "mood-grid", "mood-0"] {
            panic!("DIAG {key}={:?}", rt.find(key));
            let point = rt.find(key).unwrap_or_else(|| panic!("missing {key}"));
            let (x, y) = point;
            eprintln!("DIAG {key} centre at {point:?}");
            assert!(
                (0. ..1100.).contains(&x) && (0. ..760.).contains(&y),
                "{key} centre at {point:?} outside 1100x760 window"
            );
            if key == "explore" || key == "mood-0" {
                assert!(
                    y > 96. && y < 760.,
                    "{key} centre at {point:?} not below topbar in window"
                );
            }
        }
        let mut wide = app((1200., 800.), State::default());
        wide.frame(0.);
        let point = wide
            .find("mood-3")
            .unwrap_or_else(|| panic!("missing mood-3 at 1200x800"));
        let (x, y) = point;
        eprintln!("DIAG mood-3 centre at {point:?}");
        assert!(
            (0. ..1200.).contains(&x) && (0. ..800.).contains(&y),
            "mood-3 centre at {point:?} outside 1200x800 window"
        );
    }
}
