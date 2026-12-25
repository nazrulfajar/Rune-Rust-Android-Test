//! Transisi putar deterministik: status, generation, posisi, dan gerbang riwayat.
//!
//! Modul ini murni domain, tanpa Rune, platform, jaringan, atau storage.
//! Pemanggil mengirim perintah dan membaca keadaan lewat getter.

use std::time::Duration;

const HISTORY_LISTENED: Duration = Duration::from_secs(30);
const MAX_SYNC_STEP: Duration = Duration::from_secs(1);

/// Galat putar bertipe; pesannya adalah teks lama yang siap tampil ke pengguna.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlaybackError {
    LoginRequired,
    Unavailable,
    RateLimited,
    Temporary,
    UnsupportedLocal,
    UnreadableLocal,
    OversizeLocal,
    JobFailed,
    PlayerFailed,
    Other(&'static str),
}

impl PlaybackError {
    /// Teks galat yang siap tampil; `Other` mengembalikan pesan asalnya.
    pub fn message(&self) -> &'static str {
        match self {
            Self::LoginRequired => "YouTube meminta login. Lanjutkan di YouTube Music.",
            Self::Unavailable => "Audio tidak tersedia. Coba lagu lain.",
            Self::RateLimited => "Terlalu banyak permintaan. Coba lagi nanti.",
            Self::Temporary => "Koneksi ke YouTube terputus. Coba lagi.",
            Self::UnsupportedLocal => "Pilih MP3, M4A, atau WAV.",
            Self::UnreadableLocal => "Berkas tidak terbaca.",
            Self::OversizeLocal => "Batas berkas impor 64 MB.",
            Self::JobFailed => "Proses terhenti. Coba lagi.",
            Self::PlayerFailed => "Gagal memutar audio. Coba lagu lain.",
            Self::Other(message) => message,
        }
    }

    /// Membangun dari pesan lama; teks selain yang terpin menjadi `Other`.
    pub fn from_message(message: &'static str) -> Self {
        match message {
            "YouTube meminta login. Lanjutkan di YouTube Music." => Self::LoginRequired,
            "Audio tidak tersedia. Coba lagu lain." => Self::Unavailable,
            "Terlalu banyak permintaan. Coba lagi nanti." => Self::RateLimited,
            "Koneksi ke YouTube terputus. Coba lagi." => Self::Temporary,
            "Pilih MP3, M4A, atau WAV." => Self::UnsupportedLocal,
            "Berkas tidak terbaca." => Self::UnreadableLocal,
            "Batas berkas impor 64 MB." => Self::OversizeLocal,
            "Proses terhenti. Coba lagi." => Self::JobFailed,
            "Gagal memutar audio. Coba lagu lain." => Self::PlayerFailed,
            other => Self::Other(other),
        }
    }
}

/// Status putar pada satu generation; `Empty` adalah awal sebelum pemuatan pertama.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PlaybackState {
    #[default]
    Empty,
    Loading {
        generation: u64,
    },
    Ready {
        generation: u64,
    },
    Playing {
        generation: u64,
    },
    Paused {
        generation: u64,
    },
    Ended {
        generation: u64,
    },
    Failed {
        generation: u64,
        error: PlaybackError,
    },
}

/// Perintah transport hasil `toggle`, untuk dijalankan pemanggil pada backend.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Transport {
    Play,
    Pause,
    Restart,
    None,
}

/// Mode ulangan putar; Off adalah perilaku default tanpa ulangan.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RepeatMode {
    #[default]
    Off,
    All,
    One,
}

/// Tindakan pemanggil saat lagu berakhir untuk mode ulangan saat ini.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EndedAction {
    Restart,
    Advance,
    Wrap,
    Stay,
}

/// Keadaan putar satu lagu. Generation menolak hasil dan laporan lagu sebelumnya.
#[derive(Default)]
pub struct Playback {
    state: PlaybackState,
    position: Duration,
    duration: Option<Duration>,
    listened: Duration,
    history_recorded: bool,
    repeat_mode: RepeatMode,
}

impl Playback {
    fn state_generation(state: PlaybackState) -> Option<u64> {
        match state {
            PlaybackState::Empty => None,
            PlaybackState::Loading { generation }
            | PlaybackState::Ready { generation }
            | PlaybackState::Playing { generation }
            | PlaybackState::Paused { generation }
            | PlaybackState::Ended { generation } => Some(generation),
            PlaybackState::Failed { generation, .. } => Some(generation),
        }
    }

    fn history_due(&self) -> bool {
        if self.history_recorded {
            return false;
        }
        if !matches!(self.state, PlaybackState::Playing { .. }) {
            return false;
        }
        if self.listened >= HISTORY_LISTENED {
            return true;
        }
        let Some(duration) = self.duration else {
            return false;
        };
        duration > Duration::ZERO && self.position >= duration / 2
    }

    /// Status putar saat ini.
    pub fn state(&self) -> PlaybackState {
        self.state
    }

    /// Generation aktif; keadaan `Empty` bernilai 0.
    pub fn generation(&self) -> u64 {
        Self::state_generation(self.state).unwrap_or_default()
    }

    /// Posisi putar tersimpan.
    pub fn position(&self) -> Duration {
        self.position
    }

    /// Durasi lagu bila sudah diketahui.
    pub fn duration(&self) -> Option<Duration> {
        self.duration
    }

    /// Total waktu yang didengar pada generation ini.
    pub fn listened(&self) -> Duration {
        self.listened
    }

    /// Apakah gerbang riwayat generation ini sudah terpenuhi.
    pub fn history_recorded(&self) -> bool {
        self.history_recorded
    }

    /// Mode ulangan putar saat ini.
    pub fn repeat_mode(&self) -> RepeatMode {
        self.repeat_mode
    }

    /// Mengatur mode ulangan putar.
    pub fn set_repeat_mode(&mut self, mode: RepeatMode) {
        self.repeat_mode = mode;
    }

    /// Memulai pemuatan baru dan mengembalikan generation-nya.
    pub fn begin_load(&mut self) -> u64 {
        let generation = self.generation().saturating_add(1);
        self.position = Duration::ZERO;
        self.duration = None;
        self.listened = Duration::ZERO;
        self.history_recorded = false;
        self.state = PlaybackState::Loading { generation };
        generation
    }

    /// Menerapkan hasil pemuatan untuk generation yang sama dari `Loading`.
    pub fn loaded(&mut self, generation: u64, duration: Option<Duration>) -> bool {
        let PlaybackState::Loading {
            generation: current,
        } = self.state
        else {
            return false;
        };
        if current != generation {
            return false;
        }
        self.duration = duration;
        self.state = PlaybackState::Ready { generation };
        true
    }

    /// Menandai kegagalan untuk generation yang sama dari status aktif.
    pub fn failed(&mut self, generation: u64, error: PlaybackError) -> bool {
        let current = match self.state {
            PlaybackState::Loading { generation }
            | PlaybackState::Ready { generation }
            | PlaybackState::Playing { generation }
            | PlaybackState::Paused { generation } => generation,
            PlaybackState::Empty | PlaybackState::Ended { .. } | PlaybackState::Failed { .. } => {
                return false;
            }
        };
        if current != generation {
            return false;
        }
        self.state = PlaybackState::Failed { generation, error };
        true
    }

    /// Beralih antara putar dan jeda; dari `Ended` mulai lagi dari awal.
    pub fn toggle(&mut self) -> Transport {
        match self.state {
            PlaybackState::Playing { generation } => {
                self.state = PlaybackState::Paused { generation };
                Transport::Pause
            }
            PlaybackState::Ready { generation } | PlaybackState::Paused { generation } => {
                self.state = PlaybackState::Playing { generation };
                Transport::Play
            }
            PlaybackState::Ended { generation } => {
                self.position = Duration::ZERO;
                self.listened = Duration::ZERO;
                self.state = PlaybackState::Playing { generation };
                Transport::Restart
            }
            PlaybackState::Empty | PlaybackState::Loading { .. } | PlaybackState::Failed { .. } => {
                Transport::None
            }
        }
    }

    /// Melompat ke posisi tujuan, dibatasi durasi yang diketahui bila ada.
    pub fn seek_to(&mut self, target: Duration) -> Option<Duration> {
        let generation = match self.state {
            PlaybackState::Ready { generation }
            | PlaybackState::Playing { generation }
            | PlaybackState::Paused { generation }
            | PlaybackState::Ended { generation } => generation,
            PlaybackState::Empty | PlaybackState::Loading { .. } | PlaybackState::Failed { .. } => {
                return None;
            }
        };
        let result = match self.duration {
            Some(duration) => target.min(duration),
            None => target,
        };
        if matches!(self.state, PlaybackState::Ended { .. }) {
            self.state = PlaybackState::Paused { generation };
        }
        self.position = result;
        Some(result)
    }

    /// Melompat relatif terhadap posisi tersimpan; bawahnya dibatasi 0.
    pub fn seek_by(&mut self, delta_ms: i64) -> Option<Duration> {
        let target = if delta_ms >= 0 {
            let millis = u64::try_from(delta_ms).unwrap_or(u64::MAX);
            self.position
                .checked_add(Duration::from_millis(millis))
                .unwrap_or(Duration::MAX)
        } else {
            self.position
                .checked_sub(Duration::from_millis(delta_ms.unsigned_abs()))
                .unwrap_or(Duration::ZERO)
        };
        self.seek_to(target)
    }

    /// Melompat ke pecahan durasi; menolak pecahan tak hingga dan durasi kosong.
    pub fn seek_fraction(&mut self, fraction: f32) -> Option<Duration> {
        if !fraction.is_finite() {
            return None;
        }
        let duration = self.duration?;
        self.seek_to(duration.mul_f64(f64::from(fraction.clamp(0.0, 1.0))))
    }

    /// Mencatat backend mulai memutar lagu dengan generation yang sama.
    pub fn note_playing(&mut self, generation: u64) -> bool {
        let current = match self.state {
            PlaybackState::Loading { generation }
            | PlaybackState::Ready { generation }
            | PlaybackState::Paused { generation }
            | PlaybackState::Playing { generation } => generation,
            PlaybackState::Empty | PlaybackState::Ended { .. } | PlaybackState::Failed { .. } => {
                return false;
            }
        };
        if current != generation {
            return false;
        }
        self.state = PlaybackState::Playing { generation };
        true
    }

    /// Mencatat backend menjeda lagu dengan generation yang sama.
    pub fn note_paused(&mut self, generation: u64) -> bool {
        let current = match self.state {
            PlaybackState::Ready { generation }
            | PlaybackState::Playing { generation }
            | PlaybackState::Paused { generation } => generation,
            PlaybackState::Empty
            | PlaybackState::Loading { .. }
            | PlaybackState::Ended { .. }
            | PlaybackState::Failed { .. } => return false,
        };
        if current != generation {
            return false;
        }
        self.state = PlaybackState::Paused { generation };
        true
    }

    /// Memulihkan jeda pada posisi tersimpan tanpa backend pemutar.
    ///
    /// Generation baru memagari hasil kerja lama; repeat_mode tidak disentuh
    /// karena diatur terpisah oleh pemanggil. Posisi dibatasi duration bila
    /// ada lewat seek_to, dan begin_load mereset listened/history_recorded
    /// untuk sesi hasil restore ini.
    pub fn restore_paused(&mut self, position: Duration, duration: Option<Duration>) -> u64 {
        let generation = self.begin_load();
        let loaded = self.loaded(generation, duration);
        debug_assert!(loaded);
        self.seek_to(position);
        let paused = self.note_paused(generation);
        debug_assert!(paused);
        generation
    }

    /// Mencatat lagu berakhir, tepat sekali untuk generation yang sama.
    pub fn track_ended(&mut self, generation: u64) -> bool {
        let current = match self.state {
            PlaybackState::Ready { generation }
            | PlaybackState::Playing { generation }
            | PlaybackState::Paused { generation } => generation,
            PlaybackState::Empty
            | PlaybackState::Loading { .. }
            | PlaybackState::Ended { .. }
            | PlaybackState::Failed { .. } => return false,
        };
        if current != generation {
            return false;
        }
        self.state = PlaybackState::Ended { generation };
        true
    }

    /// Keputusan tindakan saat lagu berakhir berdasarkan mode ulangan.
    ///
    /// Hanya berlaku dari status Ended; status lain selalu Stay.
    pub fn ended_action(&self, has_next: bool, has_any: bool) -> EndedAction {
        if !matches!(self.state, PlaybackState::Ended { .. }) {
            return EndedAction::Stay;
        }
        match self.repeat_mode {
            RepeatMode::One => EndedAction::Restart,
            RepeatMode::All => {
                if has_next {
                    EndedAction::Advance
                } else if has_any {
                    EndedAction::Wrap
                } else {
                    EndedAction::Stay
                }
            }
            RepeatMode::Off => {
                if has_next {
                    EndedAction::Advance
                } else {
                    EndedAction::Stay
                }
            }
        }
    }

    /// Menyinkronkan posisi dari backend. Mengembalikan true tepat pada
    /// panggilan yang memenuhi gerbang riwayat untuk generation ini.
    pub fn sync_progress(
        &mut self,
        generation: u64,
        position: Duration,
        duration: Option<Duration>,
    ) -> bool {
        if Self::state_generation(self.state) != Some(generation) {
            return false;
        }
        if let Some(duration) = duration {
            self.duration = Some(duration);
        }
        if matches!(self.state, PlaybackState::Playing { .. }) && position > self.position {
            let delta = position - self.position;
            if delta <= MAX_SYNC_STEP {
                self.listened = self.listened.saturating_add(delta);
            }
        }
        self.position = position;
        if self.history_due() {
            self.history_recorded = true;
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn secs(value: u64) -> Duration {
        Duration::from_secs(value)
    }

    fn ready(duration: Option<Duration>) -> (Playback, u64) {
        let mut playback = Playback::default();
        let generation = playback.begin_load();
        assert!(playback.loaded(generation, duration));
        (playback, generation)
    }

    fn playing(duration: Option<Duration>) -> (Playback, u64) {
        let (mut playback, generation) = ready(duration);
        assert_eq!(playback.toggle(), Transport::Play);
        (playback, generation)
    }

    fn ended_with_mode(mode: RepeatMode) -> Playback {
        let (mut playback, generation) = playing(Some(secs(60)));
        playback.set_repeat_mode(mode);
        assert!(playback.track_ended(generation));
        playback
    }

    #[test]
    fn messages_match_the_pinned_strings() {
        assert_eq!(
            PlaybackError::LoginRequired.message(),
            "YouTube meminta login. Lanjutkan di YouTube Music."
        );
        assert_eq!(
            PlaybackError::Unavailable.message(),
            "Audio tidak tersedia. Coba lagu lain."
        );
        assert_eq!(
            PlaybackError::RateLimited.message(),
            "Terlalu banyak permintaan. Coba lagi nanti."
        );
        assert_eq!(
            PlaybackError::Temporary.message(),
            "Koneksi ke YouTube terputus. Coba lagi."
        );
        assert_eq!(
            PlaybackError::UnsupportedLocal.message(),
            "Pilih MP3, M4A, atau WAV."
        );
        assert_eq!(
            PlaybackError::UnreadableLocal.message(),
            "Berkas tidak terbaca."
        );
        assert_eq!(
            PlaybackError::OversizeLocal.message(),
            "Batas berkas impor 64 MB."
        );
        assert_eq!(
            PlaybackError::JobFailed.message(),
            "Proses terhenti. Coba lagi."
        );
        assert_eq!(
            PlaybackError::PlayerFailed.message(),
            "Gagal memutar audio. Coba lagu lain."
        );
        assert_eq!(PlaybackError::Other("pesan lain").message(), "pesan lain");
    }

    #[test]
    fn from_message_roundtrips_pinned_strings_and_falls_back_to_other() {
        let pinned = [
            (
                PlaybackError::LoginRequired,
                "YouTube meminta login. Lanjutkan di YouTube Music.",
            ),
            (
                PlaybackError::Unavailable,
                "Audio tidak tersedia. Coba lagu lain.",
            ),
            (
                PlaybackError::RateLimited,
                "Terlalu banyak permintaan. Coba lagi nanti.",
            ),
            (
                PlaybackError::Temporary,
                "Koneksi ke YouTube terputus. Coba lagi.",
            ),
            (PlaybackError::UnsupportedLocal, "Pilih MP3, M4A, atau WAV."),
            (PlaybackError::UnreadableLocal, "Berkas tidak terbaca."),
            (PlaybackError::OversizeLocal, "Batas berkas impor 64 MB."),
            (PlaybackError::JobFailed, "Proses terhenti. Coba lagi."),
            (
                PlaybackError::PlayerFailed,
                "Gagal memutar audio. Coba lagu lain.",
            ),
        ];
        for (error, message) in pinned {
            assert_eq!(error.message(), message);
            assert_eq!(PlaybackError::from_message(message), error);
        }
        assert_eq!(
            PlaybackError::from_message("pesan lain"),
            PlaybackError::Other("pesan lain")
        );
    }

    #[test]
    fn begin_load_increments_generation_and_resets_progress() {
        let mut playback = Playback::default();
        assert_eq!(playback.state(), PlaybackState::Empty);
        assert_eq!(playback.generation(), 0);
        let generation = playback.begin_load();
        assert_eq!(generation, 1);
        assert!(playback.loaded(generation, Some(secs(90))));
        assert_eq!(playback.toggle(), Transport::Play);
        assert!(!playback.sync_progress(generation, secs(1), Some(secs(90))));
        assert!(playback.sync_progress(generation, secs(50), Some(secs(90))));
        assert_eq!(playback.listened(), secs(1));
        assert!(playback.history_recorded());

        let next = playback.begin_load();
        assert_eq!(next, 2);
        assert_eq!(playback.generation(), next);
        assert_eq!(
            playback.state(),
            PlaybackState::Loading { generation: next }
        );
        assert_eq!(playback.position(), Duration::ZERO);
        assert_eq!(playback.duration(), None);
        assert_eq!(playback.listened(), Duration::ZERO);
        assert!(!playback.history_recorded());
    }

    #[test]
    fn loaded_only_applies_from_loading_with_matching_generation() {
        let mut playback = Playback::default();
        assert!(!playback.loaded(1, Some(secs(10))));
        assert_eq!(playback.state(), PlaybackState::Empty);
        assert_eq!(playback.duration(), None);

        let generation = playback.begin_load();
        assert!(!playback.loaded(generation + 1, Some(secs(10))));
        assert_eq!(playback.state(), PlaybackState::Loading { generation });
        assert_eq!(playback.duration(), None);

        assert!(playback.loaded(generation, Some(secs(60))));
        assert_eq!(playback.state(), PlaybackState::Ready { generation });
        assert_eq!(playback.duration(), Some(secs(60)));
        assert!(!playback.loaded(generation, Some(secs(30))));
        assert_eq!(playback.duration(), Some(secs(60)));

        let next = playback.begin_load();
        assert!(playback.loaded(next, None));
        assert_eq!(playback.duration(), None);
        assert_eq!(playback.state(), PlaybackState::Ready { generation: next });
    }

    #[test]
    fn failed_only_applies_from_active_states_with_matching_generation() {
        let mut playback = Playback::default();
        assert!(!playback.failed(1, PlaybackError::Temporary));
        assert_eq!(playback.state(), PlaybackState::Empty);

        let generation = playback.begin_load();
        assert!(!playback.failed(generation + 1, PlaybackError::Temporary));
        assert!(playback.loaded(generation, Some(secs(60))));
        assert!(!playback.failed(generation + 1, PlaybackError::Temporary));
        assert_eq!(playback.state(), PlaybackState::Ready { generation });

        assert!(playback.failed(generation, PlaybackError::Unavailable));
        let failed = PlaybackState::Failed {
            generation,
            error: PlaybackError::Unavailable,
        };
        assert_eq!(playback.state(), failed);
        assert!(!playback.failed(generation, PlaybackError::Temporary));
        assert_eq!(playback.state(), failed);

        let ended = playback.begin_load();
        assert!(playback.loaded(ended, Some(secs(60))));
        assert_eq!(playback.toggle(), Transport::Play);
        assert!(playback.track_ended(ended));
        assert!(!playback.failed(ended, PlaybackError::Temporary));
        assert_eq!(playback.state(), PlaybackState::Ended { generation: ended });
    }

    #[test]
    fn stale_generation_is_rejected_by_state_notes_and_track_end() {
        let mut playback = Playback::default();
        assert!(!playback.note_playing(1));
        assert!(!playback.note_paused(1));
        assert!(!playback.track_ended(1));
        assert_eq!(playback.state(), PlaybackState::Empty);

        let generation = playback.begin_load();
        assert!(!playback.note_playing(generation + 1));
        assert!(!playback.note_paused(generation));
        assert_eq!(playback.state(), PlaybackState::Loading { generation });

        assert!(playback.note_playing(generation));
        assert_eq!(playback.state(), PlaybackState::Playing { generation });
        assert!(!playback.note_paused(generation + 1));
        assert!(playback.note_paused(generation));
        assert_eq!(playback.state(), PlaybackState::Paused { generation });
        assert!(!playback.note_playing(generation + 1));
        assert!(playback.note_playing(generation));
        assert!(!playback.track_ended(generation + 1));
        assert_eq!(playback.state(), PlaybackState::Playing { generation });

        assert!(playback.track_ended(generation));
        assert!(!playback.note_playing(generation));
        assert!(!playback.note_paused(generation));
        assert_eq!(playback.state(), PlaybackState::Ended { generation });
    }

    #[test]
    fn toggle_is_none_without_a_loaded_track() {
        let mut playback = Playback::default();
        assert_eq!(playback.toggle(), Transport::None);
        assert_eq!(playback.state(), PlaybackState::Empty);

        let generation = playback.begin_load();
        assert_eq!(playback.toggle(), Transport::None);
        assert_eq!(playback.state(), PlaybackState::Loading { generation });

        assert!(playback.loaded(generation, Some(secs(60))));
        assert!(playback.failed(generation, PlaybackError::Temporary));
        assert_eq!(playback.toggle(), Transport::None);
        assert_eq!(
            playback.state(),
            PlaybackState::Failed {
                generation,
                error: PlaybackError::Temporary
            }
        );
    }

    #[test]
    fn toggle_switches_between_ready_playing_and_paused() {
        let (mut playback, generation) = ready(Some(secs(60)));
        assert_eq!(playback.toggle(), Transport::Play);
        assert_eq!(playback.state(), PlaybackState::Playing { generation });
        assert_eq!(playback.toggle(), Transport::Pause);
        assert_eq!(playback.state(), PlaybackState::Paused { generation });
        assert_eq!(playback.toggle(), Transport::Play);
        assert_eq!(playback.state(), PlaybackState::Playing { generation });
    }

    #[test]
    fn toggle_from_ended_restarts_without_clearing_history() {
        let (mut playback, generation) = playing(Some(secs(90)));
        assert!(!playback.sync_progress(generation, secs(1), Some(secs(90))));
        assert!(playback.sync_progress(generation, secs(50), Some(secs(90))));
        assert_eq!(playback.listened(), secs(1));
        assert!(playback.history_recorded());
        assert!(playback.track_ended(generation));

        assert_eq!(playback.toggle(), Transport::Restart);
        assert_eq!(playback.state(), PlaybackState::Playing { generation });
        assert_eq!(playback.position(), Duration::ZERO);
        assert_eq!(playback.listened(), Duration::ZERO);
        assert!(playback.history_recorded());
        assert!(!playback.sync_progress(generation, secs(50), Some(secs(90))));
        assert!(playback.history_recorded());
    }

    #[test]
    fn seek_to_clamps_to_duration_and_is_rejected_without_a_track() {
        let mut playback = Playback::default();
        assert_eq!(playback.seek_to(secs(10)), None);
        assert_eq!(playback.position(), Duration::ZERO);

        let generation = playback.begin_load();
        assert_eq!(playback.seek_to(secs(10)), None);
        assert_eq!(playback.state(), PlaybackState::Loading { generation });

        assert!(playback.loaded(generation, Some(secs(60))));
        assert_eq!(playback.seek_to(secs(90)), Some(secs(60)));
        assert_eq!(playback.position(), secs(60));
        assert_eq!(playback.state(), PlaybackState::Ready { generation });
        assert_eq!(playback.seek_to(secs(30)), Some(secs(30)));

        assert!(playback.failed(generation, PlaybackError::Temporary));
        assert_eq!(playback.seek_to(secs(10)), None);
        assert_eq!(playback.position(), secs(30));
    }

    #[test]
    fn seek_by_clamps_and_saturates() {
        let (mut playback, _generation) = playing(Some(secs(60)));
        assert_eq!(playback.seek_by(15_000), Some(secs(15)));
        assert_eq!(playback.seek_by(-20_000), Some(Duration::ZERO));
        assert_eq!(playback.seek_by(120_000), Some(secs(60)));
        assert_eq!(playback.seek_by(i64::MIN), Some(Duration::ZERO));
        assert_eq!(playback.seek_by(i64::MAX), Some(secs(60)));
        assert_eq!(playback.position(), secs(60));
    }

    #[test]
    fn seek_fraction_clamps_rejects_nan_and_unknown_duration() {
        let (mut playback, _generation) = ready(Some(secs(60)));
        assert_eq!(playback.seek_fraction(1.5), Some(secs(60)));
        assert_eq!(playback.seek_fraction(-0.5), Some(Duration::ZERO));
        assert_eq!(playback.seek_fraction(0.5), Some(secs(30)));
        assert_eq!(playback.seek_fraction(f32::NAN), None);
        assert_eq!(playback.position(), secs(30));
        assert_eq!(playback.seek_fraction(f32::INFINITY), None);
        assert_eq!(playback.seek_fraction(f32::NEG_INFINITY), None);
        assert_eq!(playback.position(), secs(30));

        let (mut unknown, _generation) = ready(None);
        assert_eq!(unknown.seek_fraction(0.5), None);
        assert_eq!(unknown.position(), Duration::ZERO);
        assert_eq!(unknown.duration(), None);
    }

    #[test]
    fn seek_from_ended_moves_to_paused() {
        let (mut playback, generation) = playing(Some(secs(60)));
        assert!(playback.track_ended(generation));
        assert_eq!(playback.seek_to(secs(20)), Some(secs(20)));
        assert_eq!(playback.state(), PlaybackState::Paused { generation });
        assert_eq!(playback.position(), secs(20));
        assert_eq!(playback.seek_to(secs(30)), Some(secs(30)));
        assert_eq!(playback.state(), PlaybackState::Paused { generation });
    }

    #[test]
    fn track_ended_fires_exactly_once() {
        let mut playback = Playback::default();
        assert!(!playback.track_ended(1));

        let generation = playback.begin_load();
        assert!(!playback.track_ended(generation));
        assert!(playback.loaded(generation, Some(secs(60))));
        assert!(!playback.track_ended(generation + 1));
        assert!(playback.track_ended(generation));
        assert_eq!(playback.state(), PlaybackState::Ended { generation });
        assert!(!playback.track_ended(generation));

        let next = playback.begin_load();
        assert!(playback.loaded(next, Some(secs(60))));
        assert_eq!(playback.toggle(), Transport::Play);
        assert!(!playback.track_ended(next + 1));
        assert!(playback.track_ended(next));
        assert!(!playback.track_ended(next));
        assert_eq!(playback.state(), PlaybackState::Ended { generation: next });
    }

    #[test]
    fn sync_progress_accumulates_only_small_forward_steps_while_playing() {
        let (mut playback, generation) = playing(Some(secs(90)));
        assert!(!playback.sync_progress(generation, secs(1), Some(secs(90))));
        assert_eq!(playback.listened(), secs(1));
        assert!(!playback.sync_progress(generation, secs(2), None));
        assert_eq!(playback.listened(), secs(2));
        assert_eq!(playback.duration(), Some(secs(90)));
        assert!(!playback.sync_progress(generation, secs(2), None));
        assert_eq!(playback.listened(), secs(2));
        assert!(!playback.sync_progress(generation, secs(1), None));
        assert_eq!(playback.position(), secs(1));
        assert_eq!(playback.listened(), secs(2));

        assert_eq!(playback.toggle(), Transport::Pause);
        assert!(!playback.sync_progress(generation, secs(2), None));
        assert_eq!(playback.position(), secs(2));
        assert_eq!(playback.listened(), secs(2));

        assert_eq!(playback.toggle(), Transport::Play);
        assert!(!playback.sync_progress(generation, secs(3), None));
        assert_eq!(playback.listened(), secs(3));
    }

    #[test]
    fn sync_progress_does_not_accumulate_after_a_jump() {
        let (mut playback, generation) = playing(Some(secs(600)));
        assert!(!playback.sync_progress(generation, secs(1), Some(secs(600))));
        assert_eq!(playback.listened(), secs(1));
        assert!(!playback.sync_progress(generation, secs(5), Some(secs(600))));
        assert_eq!(playback.position(), secs(5));
        assert_eq!(playback.listened(), secs(1));
        assert!(!playback.sync_progress(generation, secs(6), Some(secs(600))));
        assert_eq!(playback.listened(), secs(2));
    }

    #[test]
    fn sync_progress_time_gate_fires_at_thirty_seconds_once() {
        let (mut playback, generation) = playing(None);
        for step in 1..30 {
            assert!(!playback.sync_progress(generation, secs(step), None));
        }
        assert_eq!(playback.listened(), secs(29));
        assert!(playback.sync_progress(generation, secs(30), None));
        assert_eq!(playback.listened(), secs(30));
        assert!(playback.history_recorded());
        assert!(!playback.sync_progress(generation, secs(31), None));
        assert_eq!(playback.listened(), secs(31));
        assert!(playback.history_recorded());
    }

    #[test]
    fn sync_progress_half_duration_gate_fires_with_little_listened() {
        let (mut playback, generation) = playing(Some(secs(90)));
        assert!(!playback.sync_progress(generation, secs(44), Some(secs(90))));
        assert!(playback.sync_progress(generation, secs(45), Some(secs(90))));
        assert_eq!(playback.listened(), secs(1));
        assert!(playback.history_recorded());
        assert!(!playback.sync_progress(generation, secs(46), Some(secs(90))));
    }

    #[test]
    fn sync_progress_gate_only_fires_while_playing() {
        let (mut playback, generation) = playing(Some(secs(90)));
        assert_eq!(playback.toggle(), Transport::Pause);
        assert!(!playback.sync_progress(generation, secs(45), Some(secs(90))));
        assert_eq!(playback.position(), secs(45));
        assert_eq!(playback.listened(), Duration::ZERO);
        assert!(!playback.history_recorded());

        assert_eq!(playback.toggle(), Transport::Play);
        assert!(playback.sync_progress(generation, secs(46), None));
        assert_eq!(playback.listened(), secs(1));
        assert!(playback.history_recorded());
    }

    #[test]
    fn sync_progress_none_duration_keeps_known_duration_and_has_no_half_gate() {
        let (mut known, generation) = playing(Some(secs(90)));
        assert!(known.sync_progress(generation, secs(45), None));
        assert_eq!(known.duration(), Some(secs(90)));

        let (mut unknown, generation) = playing(None);
        assert!(!unknown.sync_progress(generation, secs(100), None));
        assert_eq!(unknown.position(), secs(100));
        assert_eq!(unknown.duration(), None);
        assert_eq!(unknown.listened(), Duration::ZERO);
        assert!(!unknown.history_recorded());
    }

    #[test]
    fn sync_progress_seek_back_does_not_refire_gate() {
        let (mut playback, generation) = playing(Some(secs(90)));
        assert!(playback.sync_progress(generation, secs(45), Some(secs(90))));
        assert_eq!(playback.seek_to(secs(10)), Some(secs(10)));
        assert_eq!(playback.state(), PlaybackState::Playing { generation });
        assert!(!playback.sync_progress(generation, secs(11), Some(secs(90))));
        assert_eq!(playback.listened(), secs(1));
        assert!(!playback.sync_progress(generation, secs(45), Some(secs(90))));
        assert_eq!(playback.position(), secs(45));
        assert!(playback.history_recorded());
    }

    #[test]
    fn sync_progress_rejects_stale_generation_without_changes() {
        let (mut playback, generation) = playing(Some(secs(90)));
        assert!(!playback.sync_progress(generation, secs(1), Some(secs(90))));
        assert!(!playback.sync_progress(generation + 1, secs(50), Some(secs(120))));
        assert_eq!(playback.state(), PlaybackState::Playing { generation });
        assert_eq!(playback.position(), secs(1));
        assert_eq!(playback.listened(), secs(1));
        assert_eq!(playback.duration(), Some(secs(90)));
        assert!(!playback.history_recorded());
        assert!(!playback.sync_progress(0, secs(50), None));
        assert_eq!(playback.position(), secs(1));
    }

    #[test]
    fn repeat_mode_defaults_to_off_and_setter_updates_getter() {
        let mut playback = Playback::default();
        assert_eq!(playback.repeat_mode(), RepeatMode::Off);
        assert_eq!(RepeatMode::default(), RepeatMode::Off);

        playback.set_repeat_mode(RepeatMode::All);
        assert_eq!(playback.repeat_mode(), RepeatMode::All);
        playback.set_repeat_mode(RepeatMode::One);
        assert_eq!(playback.repeat_mode(), RepeatMode::One);
        playback.set_repeat_mode(RepeatMode::Off);
        assert_eq!(playback.repeat_mode(), RepeatMode::Off);
    }

    #[test]
    fn repeat_mode_survives_begin_load_loaded_and_toggle() {
        let mut playback = Playback::default();
        playback.set_repeat_mode(RepeatMode::One);

        let generation = playback.begin_load();
        assert_eq!(playback.repeat_mode(), RepeatMode::One);
        assert!(playback.loaded(generation, Some(secs(60))));
        assert_eq!(playback.repeat_mode(), RepeatMode::One);
        assert_eq!(playback.toggle(), Transport::Play);
        assert_eq!(playback.repeat_mode(), RepeatMode::One);

        let next = playback.begin_load();
        assert_eq!(playback.repeat_mode(), RepeatMode::One);
        assert!(playback.loaded(next, Some(secs(60))));
        assert_eq!(playback.repeat_mode(), RepeatMode::One);
        assert_eq!(playback.toggle(), Transport::Play);
        assert_eq!(playback.repeat_mode(), RepeatMode::One);
    }

    #[test]
    fn ended_action_is_stay_when_not_ended_for_every_mode() {
        for mode in [RepeatMode::Off, RepeatMode::All, RepeatMode::One] {
            let (mut playback, generation) = playing(Some(secs(60)));
            playback.set_repeat_mode(mode);
            assert_eq!(playback.state(), PlaybackState::Playing { generation });
            for has_next in [false, true] {
                for has_any in [false, true] {
                    assert_eq!(playback.ended_action(has_next, has_any), EndedAction::Stay);
                }
            }
        }

        let mut empty = Playback::default();
        empty.set_repeat_mode(RepeatMode::One);
        assert_eq!(empty.ended_action(true, true), EndedAction::Stay);
    }

    #[test]
    fn ended_action_follows_the_full_matrix_when_ended() {
        let off = ended_with_mode(RepeatMode::Off);
        assert_eq!(off.ended_action(true, true), EndedAction::Advance);
        assert_eq!(off.ended_action(true, false), EndedAction::Advance);
        assert_eq!(off.ended_action(false, true), EndedAction::Stay);
        assert_eq!(off.ended_action(false, false), EndedAction::Stay);

        let all = ended_with_mode(RepeatMode::All);
        assert_eq!(all.ended_action(true, true), EndedAction::Advance);
        assert_eq!(all.ended_action(true, false), EndedAction::Advance);
        assert_eq!(all.ended_action(false, true), EndedAction::Wrap);
        assert_eq!(all.ended_action(false, false), EndedAction::Stay);

        let one = ended_with_mode(RepeatMode::One);
        assert_eq!(one.ended_action(true, true), EndedAction::Restart);
        assert_eq!(one.ended_action(true, false), EndedAction::Restart);
        assert_eq!(one.ended_action(false, true), EndedAction::Restart);
        assert_eq!(one.ended_action(false, false), EndedAction::Restart);
    }

    #[test]
    fn restore_paused_from_empty_pauses_at_clamped_position() {
        let mut playback = Playback::default();
        let generation = playback.restore_paused(secs(90), Some(secs(60)));
        assert_eq!(generation, 1);
        assert_eq!(playback.state(), PlaybackState::Paused { generation: 1 });
        assert_eq!(playback.position(), secs(60));
        assert_eq!(playback.duration(), Some(secs(60)));
    }

    #[test]
    fn restore_paused_preserves_repeat_mode() {
        let mut playback = Playback::default();
        playback.set_repeat_mode(RepeatMode::One);
        let generation = playback.restore_paused(secs(10), Some(secs(60)));
        assert_eq!(playback.state(), PlaybackState::Paused { generation });
        assert_eq!(playback.repeat_mode(), RepeatMode::One);
        assert_eq!(playback.position(), secs(10));
        assert_eq!(playback.duration(), Some(secs(60)));
    }

    #[test]
    fn second_restore_paused_rejects_stale_sync_progress() {
        let mut playback = Playback::default();
        let first = playback.restore_paused(secs(10), Some(secs(60)));
        let second = playback.restore_paused(secs(20), Some(secs(60)));
        assert_eq!(first, 1);
        assert_eq!(second, 2);
        assert_eq!(playback.state(), PlaybackState::Paused { generation: 2 });
        assert_eq!(playback.position(), secs(20));

        assert!(!playback.sync_progress(first, secs(30), Some(secs(120))));
        assert_eq!(playback.position(), secs(20));
        assert_eq!(playback.duration(), Some(secs(60)));
        assert_eq!(playback.state(), PlaybackState::Paused { generation: 2 });
    }
}
