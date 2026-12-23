//! State aplikasi dan transisi perintah, terpisah dari tampilan Rune.

#[cfg(windows)]
use crate::windows::Player;
#[cfg(not(windows))]
use rune::{FileDialogOptions, Player};
use rune::{FileHandle, MediaSource, MediaStream, PlayerState, TextEdit, Tx};
use std::{io::Read, time::Duration};
use voidwave_core::job::{Answer, Pending, take, worker};
use voidwave_core::queue::Queue;
use voidwave_sources::{Track, resolve, search};

pub(crate) fn local(file: FileHandle) -> Answer<MediaSource> {
    if let Some(path) = file.path() {
        return Ok(path.to_owned().into());
    }
    let ext = file.extension().unwrap_or_default().to_ascii_lowercase();
    let mime = match ext.as_str() {
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "m4a" => "audio/mp4",
        _ => return Err("Pilih MP3, M4A, atau WAV."),
    };
    const LIMIT: u64 = 64 * 1024 * 1024;
    let mut data = Vec::new();
    file.reader()
        .and_then(|r| r.take(LIMIT + 1).read_to_end(&mut data))
        .map_err(|_| "Berkas tidak terbaca.")?;
    if data.len() as u64 > LIMIT {
        return Err("Batas berkas impor 64 MB.");
    }
    Ok(MediaStream::from_bytes(data.into(), mime, ext).into())
}

#[cfg(not(windows))]
pub(crate) fn pick(s: &mut State, tx: &mut Tx) {
    if s.loading.is_some() {
        return;
    }
    let options = FileDialogOptions::new().filter("Audio", &["mp3", "m4a", "wav"]);
    tx.pick_file(options, |s: &mut State, result, _| {
        picked(s, result.map_err(|_| "Gagal membuka pemilih berkas."))
    });
}

#[cfg(windows)]
pub(crate) fn pick(s: &mut State, _: &mut Tx) {
    if s.loading.is_none() && s.picking.is_none() {
        s.picking = Some(worker(|| {
            Ok(rfd::FileDialog::new()
                .add_filter("Audio", &["mp3", "m4a", "wav"])
                .pick_file()
                .map(FileHandle::from_path))
        }));
    }
}

fn picked(s: &mut State, result: Answer<Option<FileHandle>>) {
    match result {
        Ok(Some(file)) => {
            s.queue.clear();
            s.detail = "File lokal".into();
            s.title = file.name().to_owned();
            s.player = None;
            s.loading = Some(worker(move || local(file)));
        }
        Ok(None) => {}
        Err(e) => s.message = e.into(),
    }
}

/// Tujuan navigasi utama. Riwayat kembali disimpan terpisah.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Route {
    #[default]
    Home,
    Search,
    Library,
    Player,
}

#[derive(Default)]
pub(crate) struct State {
    #[cfg(windows)]
    pub(crate) picking: Option<Pending<Option<FileHandle>>>,
    pub(crate) query: TextEdit,
    pub(crate) searching: Option<Pending<Vec<Track>>>,
    pub(crate) results: Vec<Track>,
    pub(crate) message: String,
    pub(crate) loading: Option<Pending<MediaSource>>,
    pub(crate) player: Option<Player>,
    pub(crate) title: String,
    pub(crate) detail: String,
    pub(crate) queue: Queue<Track>,
    pub(crate) ended: bool,
    pub(crate) route: Route,
    pub(crate) back_stack: Vec<Route>,
    pub(crate) queue_open: bool,
}

impl State {
    /// Berpindah tujuan dan mencatat rute sebelumnya untuk tombol kembali.
    pub(crate) fn go(&mut self, route: Route) {
        if self.route != route {
            self.back_stack.push(self.route);
            if self.back_stack.len() > 32 {
                self.back_stack.remove(0);
            }
            self.route = route;
        }
    }

    /// Kembali ke rute sebelumnya bila ada.
    pub(crate) fn back(&mut self) {
        if self.route == Route::Player {
            self.queue_open = false;
        }
        if let Some(route) = self.back_stack.pop() {
            self.route = route;
        }
    }

    /// Membuka atau menutup panel/lembar antrean.
    pub(crate) fn toggle_queue(&mut self) {
        self.queue_open = !self.queue_open;
    }

    /// Membuka antrean.
    pub(crate) fn open_queue(&mut self) {
        self.queue_open = true;
    }

    /// Menutup antrean.
    pub(crate) fn close_queue(&mut self) {
        self.queue_open = false;
    }

    /// Mengisi kueri dari kartu suasana lalu mencari.
    pub(crate) fn start_mood(&mut self, query: &str) {
        if self.searching.is_none() {
            self.query = TextEdit::new(query);
            self.go(Route::Search);
            self.search();
        }
    }

    /// Menyalin hasil ke antrean sesi dan memutar pilihan.
    pub(crate) fn select_result(&mut self, index: usize) {
        if self.loading.is_none() {
            self.queue.set_tracks(self.results.clone());
            self.play(index);
        }
    }

    /// Memindahkan posisi putar ke fraksi 0..1 dari durasi yang diketahui.
    pub(crate) fn seek_to_fraction(&mut self, fraction: f32) {
        if let Some(p) = &self.player
            && let Some(duration) = p.duration()
        {
            p.seek(seek_target(fraction, duration));
        }
    }

    /// Menggeser posisi audio tanpa melewati awal.
    pub(crate) fn seek_by(&mut self, seconds: f64) {
        if let Some(p) = &self.player {
            p.seek((p.time() + seconds).max(0.));
        }
    }

    /// Memutar atau menjeda; lagu yang selesai dimulai dari awal.
    pub(crate) fn toggle_playback(&mut self) {
        if let Some(p) = &self.player {
            if p.is_playing() {
                p.pause()
            } else {
                if self.ended {
                    p.seek(0.);
                    self.ended = false;
                }
                p.play()
            }
        }
    }

    pub(crate) fn search(&mut self) {
        let q = self.query.text.trim().to_owned();
        if self.searching.is_some() {
            return;
        }
        if q.contains("://") {
            if !q.to_ascii_lowercase().starts_with("https://") {
                self.message = "Gunakan URL audio HTTPS.".into();
                self.results.clear();
                return;
            }
            if self.loading.is_some() {
                return;
            }
            let Ok(url) = url::Url::parse(&q) else {
                self.message = "URL tidak valid.".into();
                self.results.clear();
                return;
            };
            if !url.username().is_empty() || url.password().is_some() {
                self.message = "Gunakan URL tanpa kredensial.".into();
                self.results.clear();
                return;
            }
            self.message.clear();
            self.results.clear();
            self.queue.clear();
            self.player = None;
            self.title = url.host_str().unwrap_or("Streaming").to_string();
            self.detail = "Audio HTTPS".into();
            self.loading = Some(worker(move || Ok(MediaSource::Url(url.into()))));
            return;
        }
        if q.is_empty() || q.chars().count() > 160 {
            self.message = "Masukkan 1–160 karakter.".into();
            self.results.clear();
            return;
        }
        self.results.clear();
        self.message = format!("Mencari “{q}”…");
        self.searching = Some(worker(move || search(&q)));
    }

    pub(crate) fn play_next(&mut self) {
        if self.loading.is_some() {
            return;
        }
        if let Some(index) = self.queue.advance() {
            self.play(index);
        }
    }

    pub(crate) fn play_previous(&mut self) {
        if self.loading.is_some() {
            return;
        }
        if let Some(index) = self.queue.previous() {
            self.play(index);
        }
    }

    pub(crate) fn play(&mut self, index: usize) {
        if self.loading.is_some() {
            return;
        }
        if self.queue.select(index).is_none() {
            return;
        }
        let Some(t) = self.queue.current().cloned() else {
            return;
        };
        self.title = t.title.clone();
        self.detail = t.artist.clone();
        self.player = None;
        self.loading = Some(worker(move || resolve(t)));
    }
}

pub(crate) fn poll(s: &mut State, _: f64, tx: &mut Tx) -> bool {
    let mut changed = false;
    #[cfg(windows)]
    if let Some(result) = take(&mut s.picking) {
        picked(s, result);
        changed = true;
    } else if s.picking.is_some() {
        tx.wake_after(Duration::from_millis(100));
    }
    if let Some(result) = take(&mut s.searching) {
        match result {
            Ok(tracks) => {
                s.message = format!("{} lagu dari YouTube Music", tracks.len());
                s.results = tracks;
            }
            Err(e) => s.message = e.into(),
        }
        changed = true;
    }
    if let Some(result) = take(&mut s.loading) {
        match result {
            Ok(source) => {
                let p = Player::audio(source);
                p.play();
                s.player = Some(p);
                s.ended = false;
            }
            Err(e) => s.detail = e.into(),
        }
        changed = true;
    }
    if let Some(p) = &s.player {
        #[cfg(voidwave_emulator)]
        crate::emulator::observe(p);
        match p.state() {
            PlayerState::Ended if !s.ended => {
                s.ended = true;
                s.play_next();
                changed = true;
            }
            PlayerState::Loading | PlayerState::Playing => {
                tx.wake_after(Duration::from_millis(250));
                changed = true;
            }
            PlayerState::Failed(_) => {
                s.detail = "Gagal memutar audio. Coba lagu lain.".into();
                s.player = None;
                changed = true;
            }
            _ => {}
        }
    }
    if s.searching.is_some() || s.loading.is_some() {
        tx.wake_after(Duration::from_millis(100));
    }
    changed
}

/// Posisi tujuan seek dari fraksi bilah dan durasi yang diketahui.
fn seek_target(fraction: f32, duration: f64) -> f64 {
    (fraction.clamp(0., 1.) as f64 * duration).clamp(0., duration)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn route_history_returns_to_the_previous_screen() {
        let mut s = State::default();
        s.go(Route::Search);
        s.go(Route::Library);
        s.back();
        assert_eq!(s.route, Route::Search);
        s.back();
        assert_eq!(s.route, Route::Home);
        s.back();
        assert_eq!(s.route, Route::Home);
        s.go(Route::Home);
        assert!(s.back_stack.is_empty());
    }

    #[test]
    fn invalid_query_clears_stale_results() {
        let mut s = State {
            results: vec![Track::new("A", "B", "abc-123_AAA")],
            queue: {
                let mut q = voidwave_core::queue::Queue::default();
                q.set_tracks(vec![Track::new("A", "B", "abc-123_AAA")]);
                q
            },
            ..State::default()
        };
        s.search();
        assert!(s.results.is_empty());
        assert!(s.message.contains("160"));
        assert!(!s.queue.is_empty());
    }

    #[test]
    fn seek_target_stays_inside_the_track() {
        assert_eq!(seek_target(0.5, 200.), 100.);
        assert_eq!(seek_target(-1., 200.), 0.);
        assert_eq!(seek_target(2., 200.), 200.);
    }

    #[test]
    fn back_from_the_player_closes_the_queue() {
        let mut s = State::default();
        s.go(Route::Player);
        s.queue_open = true;
        s.back();
        assert_eq!(s.route, Route::Home);
        assert!(!s.queue_open);
    }

    #[test]
    fn transport_commands_are_safe_without_a_player() {
        let mut s = State::default();
        s.seek_by(-10.);
        s.toggle_playback();
        assert!(s.player.is_none());
    }

    #[test]
    fn reject_unknown_import() {
        assert!(local(FileHandle::from_bytes("bad.txt", vec![0])).is_err());
    }

    #[test]
    fn reject_non_https_and_embedded_login_before_search() {
        for input in [
            "http://example.com/test.mp3",
            "https://user:pass@example.com/test.mp3",
        ] {
            let mut s = State {
                query: TextEdit::new(input),
                ..State::default()
            };
            s.search();
            assert!(s.loading.is_none() && s.searching.is_none());
            assert!(!s.message.is_empty());
        }
    }

    #[test]
    fn denied_song_keeps_queue_and_recovery_actions() {
        let t = Track::new("A", "B", "abc-123_AAA");
        let mut state = State::default();
        state.title = t.title.clone();
        state.queue.set_tracks(vec![t.clone(), t]);
        state.detail = "YouTube meminta login. Lanjutkan di YouTube Music.".into();
        let mut rt = rune::Runtime::new(
            state,
            crate::ui::view,
            (360., 740.),
            rune::Env::new(true, 2.),
        );
        rt.frame(0.);
        for key in ["official", "skip", "retry"] {
            assert!(rt.find(key).is_some(), "missing {key}");
        }
        assert!(rt.state.player.is_none());
        assert_eq!(rt.state.queue.current_index(), Some(0));
    }
}
