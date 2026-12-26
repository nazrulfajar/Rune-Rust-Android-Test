//! State aplikasi dan transisi perintah, terpisah dari tampilan Rune.

#[cfg(windows)]
use crate::windows::Player;
#[cfg(not(windows))]
use rune::{FileDialogOptions, Player};
use rune::{FileHandle, MediaSource, MediaStream, PlayerState, TextEdit, Tx};
use std::{
    io::Read,
    path::PathBuf,
    time::{Duration, SystemTime},
};
use voidwave_core::history::{HistoryEntry, HistoryLog};
use voidwave_core::job::{Answer, Pending, take, worker};
use voidwave_core::playback::{EndedAction, Playback, PlaybackError, PlaybackState, Transport};
use voidwave_core::queue::Queue;
use voidwave_sources::{Track, resolve, search};
#[cfg(not(voidwave_emulator))]
use voidwave_storage::StorageError;
use voidwave_storage::{SessionSnapshot, StoredTrack};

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
            s.pending_local = Some(file.name().to_owned());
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
    pub(crate) playback: Playback,
    pub(crate) history: HistoryLog,
    pub(crate) pending_local: Option<String>,
    pub(crate) route: Route,
    pub(crate) back_stack: Vec<Route>,
    pub(crate) queue_open: bool,
    pub(crate) snapshot_dirty: bool,
    pub(crate) saving: Option<Pending<()>>,
    pub(crate) save_blocked: bool,
    pub(crate) pending_restore_position: Option<(usize, Duration)>,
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
        self.pending_restore_position = None;
        self.queue.set_tracks(self.results.clone());
        self.play(index);
    }

    fn sync_playback_progress(
        &mut self,
        generation: u64,
        position: Duration,
        duration: Option<Duration>,
    ) {
        if self.playback.sync_progress(generation, position, duration) {
            self.record_history();
        }
    }

    fn record_history(&mut self) {
        let entry = match self.queue.current() {
            Some(t) => HistoryEntry {
                track_source_id: Some(t.source_id().to_owned()),
                title: t.title.clone(),
                artist: t.artist.clone(),
                played_at: SystemTime::now(),
            },
            None => HistoryEntry {
                track_source_id: None,
                title: self.title.clone(),
                artist: self.detail.clone(),
                played_at: SystemTime::now(),
            },
        };
        self.history.record(entry);
        self.snapshot_dirty = true;
    }

    /// Memindahkan posisi putar ke fraksi 0..1 dari durasi yang diketahui.
    pub(crate) fn seek_to_fraction(&mut self, fraction: f32) {
        let Some(p) = &self.player else {
            return;
        };
        let (time, duration) = (p.time(), p.duration());
        let Some(position) = valid_duration(time) else {
            return;
        };
        let duration = duration.and_then(valid_duration);
        let generation = self.playback.generation();
        self.sync_playback_progress(generation, position, duration);
        if let Some(target) = self.playback.seek_fraction(fraction)
            && let Some(p) = &self.player
        {
            p.seek(target.as_secs_f64());
            self.snapshot_dirty = true;
        }
    }

    /// Menggeser posisi audio tanpa melewati awal.
    pub(crate) fn seek_by(&mut self, seconds: f64) {
        let Some(p) = &self.player else {
            return;
        };
        let (time, duration) = (p.time(), p.duration());
        let Some(position) = valid_duration(time) else {
            return;
        };
        let duration = duration.and_then(valid_duration);
        let generation = self.playback.generation();
        self.sync_playback_progress(generation, position, duration);
        if let Some(target) = self.playback.seek_by((seconds * 1000.0) as i64)
            && let Some(p) = &self.player
        {
            p.seek(target.as_secs_f64());
            self.snapshot_dirty = true;
        }
    }

    /// Memutar atau menjeda; lagu yang selesai dimulai dari awal.
    pub(crate) fn toggle_playback(&mut self) {
        if self.player.is_none() {
            let resume_index = match (self.playback.state(), self.pending_restore_position) {
                (PlaybackState::Paused { .. }, Some((i, _pos)))
                    if self.queue.current_index() == Some(i) =>
                {
                    Some(i)
                }
                _ => None,
            };
            if let Some(i) = resume_index {
                self.play(i);
            }
            return;
        }
        let transport = self.playback.toggle();
        if transport != Transport::None {
            self.snapshot_dirty = true;
        }
        if let Some(p) = &self.player {
            match transport {
                Transport::Play => p.play(),
                Transport::Pause => p.pause(),
                Transport::Restart => {
                    p.seek(0.);
                    p.play();
                }
                Transport::None => {}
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
            self.pending_local = None;
            self.pending_restore_position = None;
            self.snapshot_dirty = true;
            self.playback.begin_load();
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
        if let Some(index) = self.queue.advance() {
            self.play(index);
        }
    }

    pub(crate) fn play_previous(&mut self) {
        if let Some(index) = self.queue.previous() {
            self.play(index);
        }
    }

    /// Mengacak atau mengembalikan urutan antrean menurut flag yang diberikan.
    ///
    /// Seed berasal dari pemanggil: UI masa depan memakai waktu saat
    /// toggle, sedangkan tes memakai seed tetap. Snapshot v1 menangkap
    /// order fisik apa adanya dan flag shuffle tidak terpersist di v1.
    pub(crate) fn set_shuffle(&mut self, enabled: bool, seed: u64) {
        if enabled {
            self.queue.shuffle(seed);
        } else {
            self.queue.unshuffle();
        }
        self.snapshot_dirty = true;
    }

    pub(crate) fn play(&mut self, index: usize) {
        if self.queue.select(index).is_none() {
            return;
        }
        let Some(t) = self.queue.current().cloned() else {
            return;
        };
        self.title = t.title.clone();
        self.detail = t.artist.clone();
        self.snapshot_dirty = true;
        if matches!(self.pending_restore_position, Some((i, _)) if i != index) {
            self.pending_restore_position = None;
        }
        self.player = None;
        self.pending_local = None;
        self.playback.begin_load();
        self.loading = Some(worker(move || resolve(t)));
    }

    /// Menangkap antrean, posisi, mode ulangan, dan riwayat saat ini.
    pub(crate) fn snapshot(&self) -> SessionSnapshot {
        let queue = self
            .queue
            .entries()
            .iter()
            .map(|t| StoredTrack {
                source_id: t.source_id().to_owned(),
                title: t.title.clone(),
                artist: t.artist.clone(),
            })
            .collect();
        let position = match self.pending_restore_position {
            Some((i, pos)) if self.queue.current_index() == Some(i) => pos,
            _ => self.playback.position(),
        };
        SessionSnapshot::new(
            queue,
            self.queue.current_index(),
            position,
            self.playback.repeat_mode(),
            self.history.entries(),
        )
    }

    /// Memulihkan sesi tersimpan sebagai jeda tanpa membuat player.
    ///
    /// Slot loading dijatuhkan agar hasil Ok/Err lama tak pernah terkirim
    /// ke sesi hasil restore; pagar generation di restore_paused/loaded
    /// juga menjaga slot lain di masa depan. current_index di luar rentang
    /// (snapshot konstruksi manual) jatuh ke indeks 0 lewat select yang
    /// no-op (from_json sudah menormalisasi ke None).
    pub(crate) fn restore_snapshot(&mut self, snapshot: &SessionSnapshot) -> bool {
        self.snapshot_dirty = false;
        self.history = snapshot.history_log();
        self.playback.set_repeat_mode(snapshot.repeat_mode);
        let tracks = snapshot.tracks();
        if tracks.is_empty() {
            self.pending_restore_position = None;
            return false;
        }
        self.queue.set_tracks(tracks);
        if let Some(index) = snapshot.current_index {
            self.queue.select(index);
        }
        self.player = None;
        self.loading = None;
        self.pending_local = None;
        self.playback
            .restore_paused(Duration::from_millis(snapshot.position_ms), None);
        self.pending_restore_position = snapshot
            .current_index
            .map(|i| (i, Duration::from_millis(snapshot.position_ms)));
        if let Some(track) = self.queue.current() {
            self.title = track.title.clone();
            self.detail = track.artist.clone();
        }
        true
    }
}

#[cfg(voidwave_emulator)]
fn snapshot_path() -> Option<PathBuf> {
    None
}

#[cfg(not(voidwave_emulator))]
fn snapshot_path() -> Option<PathBuf> {
    voidwave_storage::default_snapshot_path()
}

#[cfg(not(voidwave_emulator))]
pub(crate) fn init() -> State {
    let mut s = State::default();
    if let Some(path) = snapshot_path() {
        match SessionSnapshot::load_from_path(&path) {
            Ok(Some(snap)) => {
                s.restore_snapshot(&snap);
            }
            Err(StorageError::UnsupportedVersion(_)) => {
                s.save_blocked = true;
            }
            _ => {}
        }
    }
    s
}

/// Menerapkan hasil pemuatan latar; impor lokal hanya commit setelah Ok dan
/// tidak menyentuh generation/player lama selama masih menunggu.
fn loading_completed(s: &mut State, result: Answer<MediaSource>) {
    match result {
        Ok(source) => {
            let is_local = s.pending_local.is_some();
            let generation = if is_local {
                s.playback.begin_load()
            } else {
                s.playback.generation()
            };
            if s.playback.loaded(generation, None) {
                let resume_pos = if is_local {
                    None
                } else {
                    match s.pending_restore_position {
                        Some((i, pos)) if s.queue.current_index() == Some(i) => Some(pos),
                        _ => None,
                    }
                };
                if let Some(name) = s.pending_local.take() {
                    s.queue.clear();
                    s.title = name;
                    s.detail = "File lokal".into();
                    s.pending_restore_position = None;
                    s.snapshot_dirty = true;
                    let p = Player::audio(source);
                    p.play();
                    s.player = Some(p);
                    s.playback.note_playing(generation);
                } else if let Some(pos) = resume_pos {
                    s.pending_restore_position = None;
                    let p = Player::audio(source);
                    if let Some(t) = s.playback.seek_to(pos) {
                        p.seek(t.as_secs_f64());
                    }
                    s.player = Some(p);
                    s.playback.note_paused(generation);
                    s.snapshot_dirty = true;
                } else {
                    let p = Player::audio(source);
                    p.play();
                    s.player = Some(p);
                    s.playback.note_playing(generation);
                }
            }
            s.pending_local = None;
        }
        Err(e) => {
            let was_local = s.pending_local.take().is_some();
            let error = PlaybackError::from_message(e);
            if !was_local {
                let generation = s.playback.generation();
                s.playback.failed(generation, error);
            }
            s.detail = error.message().into();
        }
    }
}

/// Menerapkan akhir lagu sesuai mode ulangan; benar bila akhir ditutup.
fn ended_completed(s: &mut State) -> bool {
    if !s.playback.track_ended(s.playback.generation()) {
        return false;
    }
    s.snapshot_dirty = true;
    match s
        .playback
        .ended_action(s.queue.has_next(), !s.queue.is_empty())
    {
        EndedAction::Restart => s.toggle_playback(),
        EndedAction::Advance => s.play_next(),
        EndedAction::Wrap => s.play(0),
        EndedAction::Stay => {}
    }
    true
}

fn dispatch_save_to(s: &mut State, path: Option<PathBuf>) -> bool {
    if !s.snapshot_dirty || s.saving.is_some() || s.save_blocked {
        return false;
    }
    let Some(path) = path else {
        return false;
    };
    let snap = s.snapshot();
    s.snapshot_dirty = false;
    if snap.is_empty() {
        s.saving = Some(worker(move || {
            voidwave_storage::SessionSnapshot::remove_from_path(&path).map_err(|_| "snapshot")
        }));
    } else {
        s.saving = Some(worker(move || {
            snap.save_to_path(&path).map_err(|_| "snapshot")
        }));
    }
    true
}

fn dispatch_save(s: &mut State) -> bool {
    dispatch_save_to(s, snapshot_path())
}

pub(crate) fn poll(s: &mut State, _: f64, tx: &mut Tx) -> bool {
    let mut changed = false;
    let _ = take(&mut s.saving);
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
        loading_completed(s, result);
        changed = true;
    }
    let observed = s.player.as_ref().map(|p| {
        #[cfg(voidwave_emulator)]
        crate::emulator::observe(p);
        (p.state(), p.time(), p.duration())
    });
    if let Some((state, time, duration)) = observed {
        let generation = s.playback.generation();
        match state {
            PlayerState::Playing => {
                s.playback.note_playing(generation);
                if let Some(position) = valid_duration(time) {
                    let duration = duration.and_then(valid_duration);
                    s.sync_playback_progress(generation, position, duration);
                }
                tx.wake_after(Duration::from_millis(250));
                changed = true;
            }
            PlayerState::Loading => {
                tx.wake_after(Duration::from_millis(250));
                changed = true;
            }
            PlayerState::Ready => {
                s.playback.note_paused(generation);
            }
            PlayerState::Ended => {
                if ended_completed(s) {
                    changed = true;
                }
            }
            PlayerState::Failed(_) => {
                s.playback.failed(generation, PlaybackError::PlayerFailed);
                s.detail = "Gagal memutar audio. Coba lagu lain.".into();
                s.player = None;
                changed = true;
            }
            _ => {}
        }
    }
    if s.searching.is_some() || s.loading.is_some() || s.saving.is_some() {
        tx.wake_after(Duration::from_millis(100));
    }
    if dispatch_save(s) {
        tx.wake_after(Duration::from_millis(100));
    }
    changed
}

/// Konversi detik dari backend; hanya nilai hingga dan tak negatif.
fn valid_duration(seconds: f64) -> Option<Duration> {
    if seconds.is_finite() && seconds >= 0. {
        Duration::try_from_secs_f64(seconds).ok()
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};
    use voidwave_core::playback::{PlaybackState, RepeatMode};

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
        s.seek_to_fraction(0.5);
        s.toggle_playback();
        assert!(s.player.is_none());
        assert_eq!(s.playback.state(), PlaybackState::Empty);
    }

    #[test]
    fn play_beyond_cap_is_noop() {
        let mut s = State::default();
        s.queue.set_tracks(
            (0..501)
                .map(|i| Track::new(format!("Lagu {i}"), "Artis", "abc-123_AAA"))
                .collect(),
        );
        s.play(500);
        assert!(s.loading.is_none());
        assert_eq!(s.playback.state(), PlaybackState::Empty);
        assert_eq!(s.queue.current_index(), Some(0));
    }

    #[cfg(windows)]
    #[test]
    fn toggle_playback_with_a_player_pauses_and_resumes() {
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
        let mut s = State::default();
        s.player = Some(Player::audio(
            MediaStream::from_bytes(wav.into(), "audio/wav", "wav").into(),
        ));
        let generation = s.playback.begin_load();
        assert!(s.playback.loaded(generation, None));
        assert!(s.playback.note_playing(generation));
        s.toggle_playback();
        assert_eq!(s.playback.state(), PlaybackState::Paused { generation });
        s.toggle_playback();
        assert_eq!(s.playback.state(), PlaybackState::Playing { generation });
    }

    #[test]
    fn reject_unknown_import() {
        assert!(local(FileHandle::from_bytes("bad.txt", vec![0])).is_err());
    }

    #[test]
    fn picked_keeps_queue_and_title_until_local_result() {
        let mut s = State::default();
        s.queue
            .set_tracks(vec![Track::new("A", "B", "abc-123_AAA")]);
        s.title = "Lama".into();
        picked(
            &mut s,
            Ok(Some(FileHandle::from_bytes("lagu.wav", vec![1, 2, 3]))),
        );
        assert_eq!(s.title, "Lama");
        assert_eq!(s.queue.len(), 1);
        assert_eq!(s.queue.current_index(), Some(0));
        assert_eq!(s.queue.current().map(|t| t.title.as_str()), Some("A"));
        assert_eq!(s.playback.state(), PlaybackState::Empty);
        assert!(s.loading.is_some());
        assert_eq!(s.pending_local.as_deref(), Some("lagu.wav"));
    }

    #[test]
    fn picked_error_keeps_queue() {
        let mut s = State::default();
        s.queue
            .set_tracks(vec![Track::new("A", "B", "abc-123_AAA")]);
        s.title = "Lama".into();
        picked(&mut s, Err("Berkas tidak terbaca."));
        assert_eq!(s.message, "Berkas tidak terbaca.");
        assert_eq!(s.title, "Lama");
        assert_eq!(s.queue.len(), 1);
        assert_eq!(s.queue.current_index(), Some(0));
        assert!(s.queue.current().is_some());
        assert_eq!(s.playback.state(), PlaybackState::Empty);
        assert!(s.loading.is_none());
        assert!(s.pending_local.is_none());
    }

    fn wav_source() -> MediaSource {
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
        MediaStream::from_bytes(wav.into(), "audio/wav", "wav").into()
    }

    fn playing_state() -> State {
        let mut s = State::default();
        s.queue.set_tracks(vec![
            Track::new("A", "B", "abc-123_AAA"),
            Track::new("C", "D", "def-456_BBB"),
        ]);
        s.title = "Lama".into();
        s.detail = "Artis Lama".into();
        s.player = Some(Player::audio(wav_source()));
        let generation = s.playback.begin_load();
        assert!(s.playback.loaded(generation, Some(Duration::from_secs(60))));
        assert!(s.playback.note_playing(generation));
        s
    }

    #[test]
    fn shuffle_keeps_current_occurrence_and_player() {
        let mut s = playing_state();
        s.queue.select(1);
        let occurrence = s.queue.current_occurrence();
        s.set_shuffle(true, 42);
        assert_eq!(s.queue.current_index(), Some(0));
        assert_eq!(s.queue.current_occurrence(), occurrence);
        assert_eq!(s.queue.entries()[0].title, "C");
        assert!(s.player.is_some());
        assert!(s.loading.is_none());
        assert_eq!(s.playback.state(), PlaybackState::Playing { generation: 1 });
        assert!(s.snapshot_dirty);
    }

    #[test]
    fn unshuffle_restores_order_and_current() {
        let mut s = playing_state();
        s.queue.select(1);
        let occurrence = s.queue.current_occurrence();
        s.set_shuffle(true, 42);
        s.set_shuffle(false, 0);
        let titles: Vec<&str> = s.queue.entries().iter().map(|t| t.title.as_str()).collect();
        assert_eq!(titles, ["A", "C"]);
        assert_eq!(s.queue.current_index(), Some(1));
        assert_eq!(s.queue.current_occurrence(), occurrence);
    }

    #[test]
    fn snapshot_captures_shuffled_order() {
        let mut s = playing_state();
        s.queue.select(1);
        s.set_shuffle(true, 42);
        let snap = s.snapshot();
        assert_eq!(snap.queue[0].source_id, "def-456_BBB");
        assert_eq!(snap.current_index, Some(0));
    }

    #[test]
    fn local_ok_replaces_old_player_and_commits() {
        let mut s = playing_state();
        s.pending_local = Some("lagu.wav".into());
        loading_completed(&mut s, Ok(wav_source()));
        assert!(s.queue.is_empty());
        assert_eq!(s.title, "lagu.wav");
        assert_eq!(s.detail, "File lokal");
        assert!(s.player.is_some());
        assert_eq!(s.playback.state(), PlaybackState::Playing { generation: 2 });
        assert!(s.pending_local.is_none());
    }

    #[test]
    fn local_err_keeps_old_player_toggleable() {
        let mut s = playing_state();
        s.pending_local = Some("lagu.wav".into());
        loading_completed(&mut s, Err("Batas berkas impor 64 MB."));
        assert_eq!(s.queue.len(), 2);
        assert_eq!(s.queue.current_index(), Some(0));
        assert_eq!(s.title, "Lama");
        assert_eq!(s.detail, "Batas berkas impor 64 MB.");
        assert!(s.player.is_some());
        assert_eq!(s.playback.state(), PlaybackState::Playing { generation: 1 });
        assert!(s.pending_local.is_none());
        s.toggle_playback();
        assert_eq!(s.playback.state(), PlaybackState::Paused { generation: 1 });
    }

    #[test]
    fn repeat_one_restarts_in_place() {
        let mut s = playing_state();
        s.playback.set_repeat_mode(RepeatMode::One);
        assert!(ended_completed(&mut s));
        assert_eq!(s.playback.state(), PlaybackState::Playing { generation: 1 });
        assert!(s.loading.is_none());
        assert_eq!(s.queue.current_index(), Some(0));
    }

    #[test]
    fn repeat_all_empty_queue_stays_ended() {
        let mut s = playing_state();
        s.playback.set_repeat_mode(RepeatMode::All);
        s.queue.clear();
        assert!(ended_completed(&mut s));
        assert_eq!(s.playback.state(), PlaybackState::Ended { generation: 1 });
        assert!(s.loading.is_none());
    }

    #[test]
    fn repeat_off_at_end_stays_ended() {
        let mut s = playing_state();
        assert_eq!(s.playback.repeat_mode(), RepeatMode::Off);
        s.queue.select(1);
        assert!(ended_completed(&mut s));
        assert_eq!(s.playback.state(), PlaybackState::Ended { generation: 1 });
        assert!(s.loading.is_none());
    }

    #[test]
    fn history_recorded_at_gate() {
        let mut s = playing_state();
        let before = SystemTime::now();
        for step in 1..=30 {
            s.sync_playback_progress(1, Duration::from_secs(step), Some(Duration::from_secs(60)));
        }
        assert_eq!(s.history.len(), 1);
        assert_eq!(
            s.history.entries()[0].track_source_id.as_deref(),
            Some("abc-123_AAA")
        );
        assert_eq!(s.history.entries()[0].title, "A");
        assert_eq!(s.history.entries()[0].artist, "B");
        assert!(s.history.entries()[0].played_at >= before);
        assert!(s.history.entries()[0].played_at <= SystemTime::now());
        for step in 31..=35 {
            s.sync_playback_progress(1, Duration::from_secs(step), Some(Duration::from_secs(60)));
        }
        assert_eq!(s.history.len(), 1);
    }

    #[test]
    fn history_local_fallback() {
        let mut s = playing_state();
        s.queue.clear();
        s.title = "lagu.wav".into();
        s.detail = "File lokal".into();
        for step in 1..=30 {
            s.sync_playback_progress(1, Duration::from_secs(step), None);
        }
        assert_eq!(s.history.len(), 1);
        let entry = &s.history.entries()[0];
        assert_eq!(entry.track_source_id, None);
        assert_eq!(entry.title, "lagu.wav");
        assert_eq!(entry.artist, "File lokal");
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

    #[test]
    fn snapshot_captures_session() {
        let mut s = playing_state();
        s.playback.set_repeat_mode(RepeatMode::One);
        for step in 1..=30 {
            s.sync_playback_progress(1, Duration::from_secs(step), Some(Duration::from_secs(60)));
        }
        let snap = s.snapshot();
        assert_eq!(snap.version, 1);
        assert_eq!(snap.queue.len(), 2);
        assert_eq!(snap.queue[0].source_id, "abc-123_AAA");
        assert_eq!(snap.queue[1].source_id, "def-456_BBB");
        assert_eq!(snap.current_index, Some(0));
        assert_eq!(snap.position_ms, 30_000);
        assert_eq!(snap.repeat_mode, RepeatMode::One);
        assert_eq!(snap.history.len(), 1);
        assert_eq!(
            snap.history[0].track_source_id.as_deref(),
            Some("abc-123_AAA")
        );
    }

    #[test]
    fn restore_round_trip() {
        let mut s1 = playing_state();
        s1.playback.set_repeat_mode(RepeatMode::One);
        for step in 1..=30 {
            s1.sync_playback_progress(1, Duration::from_secs(step), Some(Duration::from_secs(60)));
        }
        let snap = s1.snapshot();
        let original = s1.history.entries()[0].clone();
        let expected_played_at = {
            let millis = original
                .played_at
                .duration_since(SystemTime::UNIX_EPOCH)
                .expect("played_at setelah epoch")
                .as_millis();
            let millis = u64::try_from(millis).expect("played_at muat di milidetik");
            SystemTime::UNIX_EPOCH + Duration::from_millis(millis)
        };
        let mut s2 = State::default();
        assert!(s2.restore_snapshot(&snap));
        assert_eq!(s2.queue.len(), s1.queue.len());
        assert_eq!(
            s2.queue.entries()[0].source_id(),
            s1.queue.entries()[0].source_id()
        );
        assert_eq!(s2.queue.entries()[0].title, s1.queue.entries()[0].title);
        assert_eq!(s2.queue.entries()[0].artist, s1.queue.entries()[0].artist);
        assert_eq!(
            s2.queue.entries()[1].source_id(),
            s1.queue.entries()[1].source_id()
        );
        assert_eq!(s2.queue.entries()[1].title, s1.queue.entries()[1].title);
        assert_eq!(s2.queue.entries()[1].artist, s1.queue.entries()[1].artist);
        assert_eq!(s2.queue.current_index(), Some(0));
        assert_eq!(s2.title, "A");
        assert_eq!(s2.detail, "B");
        assert_eq!(s2.playback.state(), PlaybackState::Paused { generation: 1 });
        assert_eq!(s2.playback.position(), Duration::from_secs(30));
        assert_eq!(s2.playback.repeat_mode(), RepeatMode::One);
        assert_eq!(s2.history.len(), 1);
        let restored = &s2.history.entries()[0];
        assert_eq!(restored.track_source_id, original.track_source_id);
        assert_eq!(restored.title, original.title);
        assert_eq!(restored.artist, original.artist);
        assert_eq!(restored.played_at, expected_played_at);
        assert!(s2.player.is_none());
    }

    #[test]
    fn restore_empty_queue_keeps_history_and_repeat() {
        let entry = HistoryEntry {
            track_source_id: Some("abc-123_AAA".into()),
            title: "Lama".into(),
            artist: "Artis Lama".into(),
            played_at: SystemTime::UNIX_EPOCH + Duration::from_secs(1),
        };
        let snap = SessionSnapshot::new(vec![], None, Duration::ZERO, RepeatMode::All, &[entry]);
        let mut s = State::default();
        assert!(!s.restore_snapshot(&snap));
        assert_eq!(s.history.len(), 1);
        assert_eq!(s.playback.repeat_mode(), RepeatMode::All);
        assert_eq!(s.playback.state(), PlaybackState::Empty);
    }

    #[test]
    fn restore_replaces_playing_session() {
        let mut s = playing_state();
        s.playback.set_repeat_mode(RepeatMode::One);
        let snap = s.snapshot();
        s.playback.set_repeat_mode(RepeatMode::Off);
        assert!(s.restore_snapshot(&snap));
        assert_eq!(s.playback.repeat_mode(), RepeatMode::One);
        assert_eq!(s.playback.state(), PlaybackState::Paused { generation: 2 });
        assert!(s.player.is_none());
    }

    #[test]
    fn restore_drops_inflight_loading_slot() {
        let mut s = playing_state();
        let snap = s.snapshot();
        // Simulasi resolve yang sedang berjalan saat restore terjadi: Err
        // yang tiba sesudah restore tak boleh menimpa sesi hasil restore.
        s.loading = Some(worker(|| Err("Koneksi ke YouTube terputus. Coba lagi.")));
        assert!(s.restore_snapshot(&snap));
        assert!(s.loading.is_none());
        assert_eq!(s.playback.state(), PlaybackState::Paused { generation: 2 });
        assert_eq!(s.detail, "B");
    }

    static TEST_DIR_COUNTER: AtomicU64 = AtomicU64::new(0);

    fn fresh_temp_dir() -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "voidwave-state-test-{}-{}",
            std::process::id(),
            TEST_DIR_COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&path).expect("membuat direktori tes");
        path
    }

    fn drain_saving(s: &mut State) -> Option<Answer<()>> {
        for _ in 0..1_000_000 {
            if let Some(result) = take(&mut s.saving) {
                return Some(result);
            }
            std::thread::yield_now();
        }
        None
    }

    #[test]
    fn save_dispatch_writes_snapshot_file() {
        let dir = fresh_temp_dir();
        let path = voidwave_storage::snapshot_path_in(&dir);
        let mut s = playing_state();
        s.snapshot_dirty = true;
        let dispatched = dispatch_save_to(&mut s, Some(path.clone()));
        let drained = drain_saving(&mut s);
        let loaded = SessionSnapshot::load_from_path(&path);
        let dirty = s.snapshot_dirty;
        let _ = std::fs::remove_dir_all(&dir);
        assert!(dispatched);
        assert_eq!(drained, Some(Ok(())));
        match loaded {
            Ok(Some(snap)) => {
                assert_eq!(snap.queue.len(), 2);
                assert_eq!(snap.queue[0].source_id, "abc-123_AAA");
            }
            other => panic!("snapshot tidak termuat: {other:?}"),
        }
        assert!(!dirty);
    }

    #[test]
    fn save_dispatch_empty_removes_file() {
        let dir = fresh_temp_dir();
        let path = voidwave_storage::snapshot_path_in(&dir);
        let write_result = std::fs::write(&path, "x");
        let mut s = State::default();
        s.snapshot_dirty = true;
        let dispatched = dispatch_save_to(&mut s, Some(path.clone()));
        let drained = drain_saving(&mut s);
        let exists = path.exists();
        let _ = std::fs::remove_dir_all(&dir);
        write_result.expect("berkas dummy tertulis");
        assert!(dispatched);
        assert_eq!(drained, Some(Ok(())));
        assert!(!exists);
    }

    #[test]
    fn save_blocked_never_dispatches() {
        let dir = fresh_temp_dir();
        let path = voidwave_storage::snapshot_path_in(&dir);
        let mut s = playing_state();
        s.save_blocked = true;
        s.snapshot_dirty = true;
        let dispatched = dispatch_save_to(&mut s, Some(path.clone()));
        let dirty = s.snapshot_dirty;
        let saving_is_none = s.saving.is_none();
        let exists = path.exists();
        let _ = std::fs::remove_dir_all(&dir);
        assert!(!dispatched);
        assert!(dirty);
        assert!(saving_is_none);
        assert!(!exists);
    }

    #[test]
    fn dirty_marked_on_seek() {
        let mut s = playing_state();
        assert!(!s.snapshot_dirty);
        s.seek_by(10.);
        assert!(s.snapshot_dirty);
    }

    #[test]
    fn resume_toggle_loads_and_pauses_at_position() {
        let mut s = playing_state();
        for step in 1..=10 {
            s.sync_playback_progress(1, Duration::from_secs(step), Some(Duration::from_secs(60)));
        }
        let snap = s.snapshot();
        let mut s2 = State::default();
        assert!(s2.restore_snapshot(&snap));
        assert_eq!(
            s2.pending_restore_position,
            Some((0, Duration::from_secs(10)))
        );
        s2.toggle_playback();
        // play() men-spawn resolve asli di thread terpisah dan receiver-nya
        // dibuang saat s2 drop; loading_completed langsung di bawah sengaja
        // mensimulasikan penyelesaian tanpa mengambil slot loading asli.
        assert!(s2.loading.is_some());
        assert_eq!(
            s2.playback.state(),
            PlaybackState::Loading { generation: 2 }
        );
        loading_completed(&mut s2, Ok(wav_source()));
        assert!(s2.player.is_some());
        assert_eq!(s2.playback.state(), PlaybackState::Paused { generation: 2 });
        assert_eq!(s2.playback.position(), Duration::from_secs(10));
        assert!(s2.pending_restore_position.is_none());
        assert!(s2.snapshot_dirty);
    }

    #[test]
    fn toggle_without_matching_pending_is_noop() {
        let mut s = playing_state();
        for step in 1..=10 {
            s.sync_playback_progress(1, Duration::from_secs(step), Some(Duration::from_secs(60)));
        }
        let snap = s.snapshot();
        let mut s2 = State::default();
        assert!(s2.restore_snapshot(&snap));
        s2.queue.select(1);
        s2.toggle_playback();
        assert!(s2.loading.is_none());
        assert_eq!(s2.playback.state(), PlaybackState::Paused { generation: 1 });
    }

    #[test]
    fn manual_play_other_index_clears_pending() {
        let mut s = playing_state();
        for step in 1..=10 {
            s.sync_playback_progress(1, Duration::from_secs(step), Some(Duration::from_secs(60)));
        }
        let snap = s.snapshot();
        let mut s2 = State::default();
        assert!(s2.restore_snapshot(&snap));
        s2.play(1);
        // play(1) men-spawn resolve asli di thread terpisah; receiver dibuang
        // saat s2 drop sehingga hasil worker tak pernah dibaca.
        assert!(s2.loading.is_some());
        assert!(s2.pending_restore_position.is_none());
    }

    #[test]
    fn pending_kept_on_load_error() {
        let mut s = playing_state();
        for step in 1..=10 {
            s.sync_playback_progress(1, Duration::from_secs(step), Some(Duration::from_secs(60)));
        }
        let snap = s.snapshot();
        let mut s2 = State::default();
        assert!(s2.restore_snapshot(&snap));
        s2.toggle_playback();
        assert!(s2.loading.is_some());
        loading_completed(&mut s2, Err("Koneksi ke YouTube terputus. Coba lagi."));
        assert_eq!(
            s2.pending_restore_position,
            Some((0, Duration::from_secs(10)))
        );
        assert!(s2.player.is_none());
        assert_eq!(
            s2.playback.state(),
            PlaybackState::Failed {
                generation: 2,
                error: PlaybackError::Temporary,
            }
        );
    }
}
