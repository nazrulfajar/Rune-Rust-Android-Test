//! Snapshot sesi versi 1: antrean, posisi, mode ulangan, dan riwayat
//! sebagai JSON datar milik Voidwave, dengan serialisasi berkap dan
//! persistensi berkas atomik lewat temp sibling dan rename; direktori
//! platform hanya ditentukan dari nilai env bawaan.

use serde_json::{Map, Value};
use std::fmt;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use voidwave_core::history::{HistoryEntry, HistoryLog};
use voidwave_core::playback::RepeatMode;
use voidwave_sources::Track;

/// Versi snapshot tertinggi yang dapat dibaca modul ini.
pub const SUPPORTED_VERSION: u32 = 1;

/// Batas ukuran snapshot JSON pada jalur berkas, dalam byte.
pub const MAX_SNAPSHOT_BYTES: u64 = 16 * 1024 * 1024;

/// Nama berkas snapshot sesi di dalam direktori data aplikasi.
pub const SNAPSHOT_FILE_NAME: &str = "session_snapshot.json";

static SAVE_COUNTER: AtomicU64 = AtomicU64::new(0);

const MAX_QUEUE_ENTRIES: usize = 500;
const MAX_HISTORY_ENTRIES: usize = 10_000;

/// Galat membaca atau menulis snapshot sesi.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StorageError {
    /// Versi snapshot lebih baru daripada yang didukung.
    UnsupportedVersion(u32),
    /// Isi snapshot rusak atau melanggar aturan versi 1.
    Invalid(String),
    /// Operasi berkas gagal; pesan memuat konteks operasi dan path.
    Io(String),
}

impl fmt::Display for StorageError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedVersion(version) => write!(
                formatter,
                "Versi snapshot tidak didukung: {version} (maksimum {SUPPORTED_VERSION})."
            ),
            Self::Invalid(message) => write!(formatter, "Snapshot tidak valid: {message}"),
            Self::Io(message) => write!(formatter, "Penyimpanan snapshot gagal: {message}"),
        }
    }
}

impl std::error::Error for StorageError {}

/// Menggabungkan nama berkas snapshot ke direktori data yang diberikan.
pub fn snapshot_path_in(dir: &Path) -> PathBuf {
    dir.join(SNAPSHOT_FILE_NAME)
}

fn snapshot_path_under(base: Option<PathBuf>) -> Option<PathBuf> {
    base.map(|base| snapshot_path_in(&base.join("Voidwave")))
}

fn env_non_empty(name: &str) -> Option<PathBuf> {
    match std::env::var_os(name) {
        Some(value) if !value.is_empty() => Some(PathBuf::from(value)),
        _ => None,
    }
}

/// Lokasi berkas snapshot bawaan untuk platform saat ini, bila direktori
/// data bawaan dapat ditentukan dari env.
///
/// Windows memakai APPDATA, iOS memakai HOME/Library, dan Unix lain
/// memakai XDG_DATA_HOME atau HOME/.local/share; env kosong dianggap
/// tidak ada dan tanpa env yang dapat dipakai hasilnya None tanpa
/// fallback ke direktori kerja. Di Android, std saja tidak menjanjikan
/// direktori yang dapat ditulis (HOME dan cwd tidak andal): lokasi yang
/// benar adalah filesDir lewat JNI, yang merupakan patch host di masa
/// depan; pemanggil memperlakukan None atau kegagalan simpan sebagai
/// persistensi nonaktif yang diam.
pub fn default_snapshot_path() -> Option<PathBuf> {
    #[cfg(windows)]
    let base: Option<PathBuf> = env_non_empty("APPDATA");
    #[cfg(target_os = "ios")]
    let base: Option<PathBuf> = env_non_empty("HOME").map(|home| home.join("Library"));
    #[cfg(not(any(windows, target_os = "ios")))]
    let base: Option<PathBuf> = match env_non_empty("XDG_DATA_HOME") {
        Some(value) => Some(value),
        None => env_non_empty("HOME").map(|home| home.join(".local").join("share")),
    };
    snapshot_path_under(base)
}

/// Satu lagu dalam antrean tersimpan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoredTrack {
    pub source_id: String,
    pub title: String,
    pub artist: String,
}

/// Satu entri riwayat tersimpan; waktu dicatat sebagai milidetik sejak epoch.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoredHistoryEntry {
    pub track_source_id: Option<String>,
    pub title: String,
    pub artist: String,
    pub played_at_ms: u64,
}

/// Snapshot sesi lengkap untuk disimpan dan dipulihkan sebagai jeda.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionSnapshot {
    pub version: u32,
    pub queue: Vec<StoredTrack>,
    pub current_index: Option<usize>,
    pub position_ms: u64,
    pub repeat_mode: RepeatMode,
    pub history: Vec<StoredHistoryEntry>,
}

impl SessionSnapshot {
    /// Menangkap keadaan saat ini; caps tidak diterapkan karena input dari
    /// Queue dan HistoryLog sudah berada dalam batas.
    pub fn new(
        queue: Vec<StoredTrack>,
        current_index: Option<usize>,
        position: Duration,
        repeat_mode: RepeatMode,
        history: &[HistoryEntry],
    ) -> Self {
        let mut stored_history = Vec::with_capacity(history.len());
        for entry in history {
            stored_history.push(StoredHistoryEntry {
                track_source_id: entry.track_source_id.clone(),
                title: entry.title.clone(),
                artist: entry.artist.clone(),
                played_at_ms: millis_of_system_time(entry.played_at),
            });
        }
        Self {
            version: SUPPORTED_VERSION,
            queue,
            current_index,
            position_ms: millis_of_duration(position),
            repeat_mode,
            history: stored_history,
        }
    }

    /// Apakah snapshot tidak berisi antrean maupun riwayat.
    pub fn is_empty(&self) -> bool {
        self.queue.is_empty() && self.history.is_empty()
    }

    /// Menyimpan snapshot ke berkas tujuan secara atomik: isi JSON ditulis
    /// ke berkas sementara sibling lalu di-rename ke tujuan, sehingga
    /// kegagalan tulis mempertahankan berkas lama dan tidak ada jalur
    /// hapus-lalu-rename. Ini operasi blocking; pemanggil wajib
    /// menserialkan save, misalnya lewat satu slot worker latar.
    pub fn save_to_path(&self, path: &Path) -> Result<(), StorageError> {
        let json = self.to_json()?;
        if json.len() as u64 > MAX_SNAPSHOT_BYTES {
            let message = format!(
                "Snapshot berukuran {} byte melebihi batas {} byte.",
                json.len(),
                MAX_SNAPSHOT_BYTES
            );
            return Err(invalid(message));
        }
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                let result = std::fs::create_dir_all(parent);
                if let Err(error) = result {
                    let message = format!(
                        "Membuat direktori snapshot {}: {error}",
                        parent.display()
                    );
                    return Err(io_error(message));
                }
            }
        }
        for _attempt in 0..100 {
            let temp_path = temp_sibling_path(
                path,
                std::process::id(),
                SAVE_COUNTER.fetch_add(1, Ordering::Relaxed),
            );
            let mut file = match std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&temp_path)
            {
                Ok(file) => file,
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {
                    continue;
                }
                Err(error) => {
                    let message = format!(
                        "Membuat berkas sementara {}: {error}",
                        temp_path.display()
                    );
                    return Err(io_error(message));
                }
            };
            let write_result = file
                .write_all(json.as_bytes())
                .and_then(|()| file.sync_all());
            if let Err(error) = write_result {
                drop(file);
                let _ = std::fs::remove_file(&temp_path);
                let message = format!(
                    "Menulis berkas sementara {}: {error}",
                    temp_path.display()
                );
                return Err(io_error(message));
            }
            drop(file);
            if let Err(error) = std::fs::rename(&temp_path, path) {
                let _ = std::fs::remove_file(&temp_path);
                let message = format!(
                    "Menyimpan snapshot ke {}: {error}",
                    path.display()
                );
                return Err(io_error(message));
            }
            return Ok(());
        }
        let message = format!(
            "Membuat berkas sementara untuk {} melebihi batas percobaan.",
            path.display()
        );
        Err(io_error(message))
    }

    /// Memuat snapshot dari berkas tujuan; berkas yang tidak ada
    /// menghasilkan Ok(None), versi baru diteruskan sebagai
    /// UnsupportedVersion, dan isi rusak atau melebihi
    /// MAX_SNAPSHOT_BYTES menghasilkan Invalid.
    pub fn load_from_path(path: &Path) -> Result<Option<Self>, StorageError> {
        match std::fs::File::open(path) {
            Ok(file) => Self::load_from_reader_with_cap(file, MAX_SNAPSHOT_BYTES),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(error) => {
                let message = format!(
                    "Membuka berkas snapshot {}: {error}",
                    path.display()
                );
                Err(io_error(message))
            }
        }
    }

    fn load_from_reader_with_cap(
        reader: impl Read,
        cap: u64,
    ) -> Result<Option<Self>, StorageError> {
        let mut limited = reader.take(cap.saturating_add(1));
        let mut bytes = Vec::new();
        let read_result = limited.read_to_end(&mut bytes);
        if let Err(error) = read_result {
            let message = format!("Membaca snapshot: {error}");
            return Err(io_error(message));
        }
        if bytes.len() as u64 > cap {
            let message = format!("Snapshot melebihi batas {cap} byte.");
            return Err(invalid(message));
        }
        let text = match String::from_utf8(bytes) {
            Ok(text) => text,
            Err(error) => {
                let message = format!("Snapshot bukan UTF-8 valid: {error}");
                return Err(invalid(message));
            }
        };
        Self::from_json(&text).map(Some)
    }

    /// Menghapus berkas snapshot di tujuan; berkas yang sudah tidak
    /// ada bukan galat.
    pub fn remove_from_path(path: &Path) -> Result<(), StorageError> {
        match std::fs::remove_file(path) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => {
                let message = format!(
                    "Menghapus berkas snapshot {}: {error}",
                    path.display()
                );
                Err(io_error(message))
            }
        }
    }

    /// Menserialisasi snapshot ke JSON versi 1.
    pub fn to_json(&self) -> Result<String, StorageError> {
        let mut queue_values = Vec::with_capacity(self.queue.len());
        for track in &self.queue {
            let mut item = Map::new();
            item.insert(
                "source_id".to_string(),
                Value::from(track.source_id.clone()),
            );
            item.insert("title".to_string(), Value::from(track.title.clone()));
            item.insert("artist".to_string(), Value::from(track.artist.clone()));
            queue_values.push(Value::Object(item));
        }
        let mut history_values = Vec::with_capacity(self.history.len());
        for entry in &self.history {
            let mut item = Map::new();
            let track_source_id = match &entry.track_source_id {
                Some(source_id) => Value::from(source_id.clone()),
                None => Value::Null,
            };
            item.insert("track_source_id".to_string(), track_source_id);
            item.insert("title".to_string(), Value::from(entry.title.clone()));
            item.insert("artist".to_string(), Value::from(entry.artist.clone()));
            item.insert("played_at_ms".to_string(), Value::from(entry.played_at_ms));
            history_values.push(Value::Object(item));
        }
        let current_index = match self.current_index {
            Some(index) => match u64::try_from(index) {
                Ok(value) => Value::from(value),
                Err(_) => Value::Null,
            },
            None => Value::Null,
        };
        let mut root = Map::new();
        root.insert("version".to_string(), Value::from(self.version));
        root.insert("queue".to_string(), Value::Array(queue_values));
        root.insert("current_index".to_string(), current_index);
        root.insert("position_ms".to_string(), Value::from(self.position_ms));
        root.insert(
            "repeat_mode".to_string(),
            Value::from(repeat_mode_name(self.repeat_mode)),
        );
        root.insert("history".to_string(), Value::Array(history_values));
        let object = Value::Object(root);
        serde_json::to_string(&object)
            .map_err(|error| invalid(format!("Serialisasi snapshot gagal: {error}")))
    }

    /// Membaca snapshot JSON versi 1 dan menormalisasi caps antrean dan
    /// riwayat; field tak dikenal diabaikan.
    pub fn from_json(text: &str) -> Result<Self, StorageError> {
        let value: Value = serde_json::from_str(text)
            .map_err(|error| invalid(format!("JSON snapshot tidak valid: {error}")))?;
        let object = required_object(&value, "Snapshot")?;
        let version_raw = required_u64(object, "version", "pada snapshot")?;
        if version_raw == 0 {
            let message = "Field version pada snapshot wajib berupa bilangan bulat positif.";
            return Err(invalid(message.to_string()));
        }
        if version_raw > u64::from(SUPPORTED_VERSION) {
            let version = u32::try_from(version_raw).unwrap_or(u32::MAX);
            return Err(StorageError::UnsupportedVersion(version));
        }

        let queue_values = required_array(object, "queue", "pada snapshot")?;
        let mut queue = Vec::with_capacity(queue_values.len());
        for (index, item) in queue_values.iter().enumerate() {
            let item_subject = format!("Item queue ke-{index}");
            let item_object = required_object(item, &item_subject)?;
            let subject = format!("pada item queue ke-{index}");
            let source_id = required_string(item_object, "source_id", &subject)?;
            if !is_valid_source_id(&source_id) {
                let message = format!("source_id {subject} tidak valid.");
                return Err(invalid(message));
            }
            let title = required_string(item_object, "title", &subject)?;
            let artist = required_string(item_object, "artist", &subject)?;
            queue.push(StoredTrack {
                source_id,
                title,
                artist,
            });
        }

        let mut current_index = match object.get("current_index") {
            None | Some(Value::Null) => None,
            Some(value) => match value.as_u64() {
                Some(raw) => usize::try_from(raw).ok(),
                None => {
                    let message = "Field current_index wajib berupa bilangan bulat atau null.";
                    return Err(invalid(message.to_string()));
                }
            },
        };

        let position_ms = required_u64(object, "position_ms", "pada snapshot")?;
        let repeat_name = required_string(object, "repeat_mode", "pada snapshot")?;
        let repeat_mode = match repeat_mode_from_name(&repeat_name) {
            Some(mode) => mode,
            None => {
                let message = format!("Field repeat_mode {repeat_name} tidak dikenal.");
                return Err(invalid(message));
            }
        };

        let history_values = required_array(object, "history", "pada snapshot")?;
        let mut history = Vec::with_capacity(history_values.len());
        for (index, item) in history_values.iter().enumerate() {
            let item_subject = format!("Item history ke-{index}");
            let item_object = required_object(item, &item_subject)?;
            let subject = format!("pada item history ke-{index}");
            let Some(track_value) = item_object.get("track_source_id") else {
                let message = format!("Field track_source_id {subject} wajib ada.");
                return Err(invalid(message));
            };
            let track_source_id = match track_value {
                Value::Null => None,
                Value::String(text) => Some(text.clone()),
                _ => {
                    let message =
                        format!("Field track_source_id {subject} wajib string atau null.");
                    return Err(invalid(message));
                }
            };
            let title = required_string(item_object, "title", &subject)?;
            let artist = required_string(item_object, "artist", &subject)?;
            let played_at_ms = required_u64(item_object, "played_at_ms", &subject)?;
            let converted = UNIX_EPOCH.checked_add(Duration::from_millis(played_at_ms));
            if converted.is_none() {
                let message =
                    format!("Field played_at_ms {subject} tidak dapat dikonversi ke waktu sistem.");
                return Err(invalid(message));
            }
            history.push(StoredHistoryEntry {
                track_source_id,
                title,
                artist,
                played_at_ms,
            });
        }

        if queue.len() > MAX_QUEUE_ENTRIES {
            let excess = queue.len() - MAX_QUEUE_ENTRIES;
            queue.drain(..excess);
            current_index = current_index.map(|index| index.saturating_sub(excess));
        }
        if history.len() > MAX_HISTORY_ENTRIES {
            let excess = history.len() - MAX_HISTORY_ENTRIES;
            history.drain(..excess);
        }
        if let Some(index) = current_index {
            if index >= queue.len() {
                current_index = None;
            }
        }

        Ok(Self {
            version: SUPPORTED_VERSION,
            queue,
            current_index,
            position_ms,
            repeat_mode,
            history,
        })
    }

    /// Membangun ulang track antrean dalam urutan tersimpan.
    pub fn tracks(&self) -> Vec<Track> {
        self.queue
            .iter()
            .map(|track| {
                Track::new(
                    track.title.clone(),
                    track.artist.clone(),
                    track.source_id.clone(),
                )
            })
            .collect()
    }

    /// Memutar ulang entri tersimpan menjadi log riwayat.
    ///
    /// played_at_ms dari from_json sudah tervalidasi dapat dikonversi;
    /// snapshot yang dibangun manual dengan ms ekstrem memakai UNIX_EPOCH
    /// sebagai fallback bila checked_add gagal, alih-alih menolak log.
    pub fn history_log(&self) -> HistoryLog {
        let mut log = HistoryLog::default();
        for entry in &self.history {
            let played_at = UNIX_EPOCH
                .checked_add(Duration::from_millis(entry.played_at_ms))
                .unwrap_or(UNIX_EPOCH);
            log.record(HistoryEntry {
                track_source_id: entry.track_source_id.clone(),
                title: entry.title.clone(),
                artist: entry.artist.clone(),
                played_at,
            });
        }
        log
    }
}

fn invalid(message: String) -> StorageError {
    StorageError::Invalid(message)
}

fn io_error(message: String) -> StorageError {
    StorageError::Io(message)
}

fn temp_sibling_path(path: &Path, pid: u32, counter: u64) -> PathBuf {
    let file_name = match path.file_name() {
        Some(name) => name.to_string_lossy().into_owned(),
        None => SNAPSHOT_FILE_NAME.to_string(),
    };
    let temp_name = format!("{file_name}.tmp.{pid}.{counter}");
    match path.parent() {
        Some(parent) => parent.join(temp_name),
        None => PathBuf::from(temp_name),
    }
}

fn millis_of_duration(duration: Duration) -> u64 {
    u64::try_from(duration.as_millis()).unwrap_or(u64::MAX)
}

fn millis_of_system_time(time: SystemTime) -> u64 {
    match time.duration_since(UNIX_EPOCH) {
        Ok(duration) => millis_of_duration(duration),
        Err(_) => 0,
    }
}

fn is_valid_source_id(source_id: &str) -> bool {
    source_id.len() == 11
        && source_id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-')
}

fn repeat_mode_name(mode: RepeatMode) -> &'static str {
    match mode {
        RepeatMode::Off => "off",
        RepeatMode::All => "all",
        RepeatMode::One => "one",
    }
}

fn repeat_mode_from_name(name: &str) -> Option<RepeatMode> {
    match name {
        "off" => Some(RepeatMode::Off),
        "all" => Some(RepeatMode::All),
        "one" => Some(RepeatMode::One),
        _ => None,
    }
}

fn required_object<'a>(
    value: &'a Value,
    subject: &str,
) -> Result<&'a Map<String, Value>, StorageError> {
    match value.as_object() {
        Some(object) => Ok(object),
        None => Err(invalid(format!("{subject} wajib berupa objek."))),
    }
}

fn required_array<'a>(
    object: &'a Map<String, Value>,
    field: &str,
    subject: &str,
) -> Result<&'a [Value], StorageError> {
    match object.get(field).and_then(Value::as_array) {
        Some(values) => Ok(values),
        None => Err(invalid(format!(
            "Field {field} {subject} wajib berupa array."
        ))),
    }
}

fn required_string(
    object: &Map<String, Value>,
    field: &str,
    subject: &str,
) -> Result<String, StorageError> {
    match object.get(field).and_then(Value::as_str) {
        Some(value) => Ok(value.to_string()),
        None => Err(invalid(format!(
            "Field {field} {subject} wajib berupa string."
        ))),
    }
}

fn required_u64(
    object: &Map<String, Value>,
    field: &str,
    subject: &str,
) -> Result<u64, StorageError> {
    match object.get(field).and_then(Value::as_u64) {
        Some(value) => Ok(value),
        None => Err(invalid(format!(
            "Field {field} {subject} wajib berupa bilangan bulat."
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stored_track(index: usize) -> StoredTrack {
        StoredTrack {
            source_id: format!("{index:011}"),
            title: format!("Lagu {index}"),
            artist: format!("Artis {index}"),
        }
    }

    fn stored_history(index: usize) -> StoredHistoryEntry {
        StoredHistoryEntry {
            track_source_id: Some(format!("{index:011}")),
            title: format!("Riwayat {index}"),
            artist: "Artis".to_string(),
            played_at_ms: 1_700_000_000_000 + u64::try_from(index).unwrap_or(0),
        }
    }

    fn sample_snapshot() -> SessionSnapshot {
        let queue = vec![
            StoredTrack {
                source_id: "dQw4w9WgXcQ".to_string(),
                title: "Lagu Satu".to_string(),
                artist: "Artis Satu".to_string(),
            },
            StoredTrack {
                source_id: "abc-123_AAA".to_string(),
                title: "Lagu Dua".to_string(),
                artist: "Artis Dua".to_string(),
            },
        ];
        let history = vec![
            HistoryEntry {
                track_source_id: Some("dQw4w9WgXcQ".to_string()),
                title: "Lagu Satu".to_string(),
                artist: "Artis Satu".to_string(),
                played_at: UNIX_EPOCH + Duration::from_millis(1_700_000_000_000),
            },
            HistoryEntry {
                track_source_id: None,
                title: "Lokal".to_string(),
                artist: "Tanpa Artis".to_string(),
                played_at: UNIX_EPOCH + Duration::from_millis(1_700_000_060_000),
            },
        ];
        SessionSnapshot::new(
            queue,
            Some(1),
            Duration::from_millis(12_345),
            RepeatMode::All,
            &history,
        )
    }

    fn mutated_json(mutate: impl Fn(&mut Map<String, Value>)) -> String {
        let text = sample_snapshot().to_json().expect("snapshot contoh valid");
        let mut value: Value = serde_json::from_str(&text).expect("JSON contoh valid");
        let object = value.as_object_mut().expect("snapshot berupa objek");
        mutate(object);
        value.to_string()
    }

    fn assert_invalid(text: &str) {
        assert!(matches!(
            SessionSnapshot::from_json(text),
            Err(StorageError::Invalid(_))
        ));
    }

    static TEST_DIR_COUNTER: AtomicU64 = AtomicU64::new(0);

    fn fresh_temp_dir() -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "voidwave-storage-test-{}-{}",
            std::process::id(),
            TEST_DIR_COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&path).expect("membuat direktori tes");
        path
    }

    #[test]
    fn round_trip_preserves_snapshot() {
        let snapshot = sample_snapshot();
        let text = snapshot.to_json().expect("snapshot contoh valid");
        let value: Value = serde_json::from_str(&text).expect("JSON contoh valid");
        assert_eq!(value["version"], 1);
        assert_eq!(value["current_index"], 1);
        assert_eq!(value["position_ms"], 12_345);
        assert_eq!(value["repeat_mode"], "all");
        assert_eq!(value["queue"][0]["source_id"], "dQw4w9WgXcQ");
        assert_eq!(value["queue"][0]["title"], "Lagu Satu");
        assert_eq!(value["queue"][0]["artist"], "Artis Satu");
        assert_eq!(value["queue"][1]["source_id"], "abc-123_AAA");
        assert_eq!(value["history"][0]["track_source_id"], "dQw4w9WgXcQ");
        assert_eq!(value["history"][0]["played_at_ms"], 1_700_000_000_000_u64);
        assert_eq!(value["history"][1]["track_source_id"], Value::Null);
        assert_eq!(SessionSnapshot::from_json(&text), Ok(snapshot));
    }

    #[test]
    fn unsupported_version_two_is_rejected() {
        let text = mutated_json(|object| {
            object.insert("version".to_string(), Value::from(2));
        });
        assert_eq!(
            SessionSnapshot::from_json(&text),
            Err(StorageError::UnsupportedVersion(2))
        );
    }

    #[test]
    fn broken_json_is_invalid() {
        assert_invalid("{");
    }

    #[test]
    fn non_object_json_is_invalid() {
        assert_invalid("[]");
    }

    #[test]
    fn missing_version_is_invalid() {
        let text = mutated_json(|object| {
            object.remove("version");
        });
        assert_invalid(&text);
    }

    #[test]
    fn invalid_source_id_is_rejected() {
        let text = mutated_json(|object| {
            let queue = object
                .get_mut("queue")
                .and_then(Value::as_array_mut)
                .expect("queue contoh berupa array");
            let first = queue.first_mut().expect("queue contoh tidak kosong");
            let item = first.as_object_mut().expect("item queue berupa objek");
            item.insert("source_id".to_string(), Value::from("pendek"));
        });
        assert_invalid(&text);
    }

    #[test]
    fn unknown_repeat_mode_is_invalid() {
        let text = mutated_json(|object| {
            object.insert("repeat_mode".to_string(), Value::from("loop"));
        });
        assert_invalid(&text);
    }

    #[test]
    fn missing_position_ms_is_invalid() {
        let text = mutated_json(|object| {
            object.remove("position_ms");
        });
        assert_invalid(&text);
    }

    #[test]
    fn queue_over_cap_truncates_front_and_shifts_current_index() {
        let queue: Vec<StoredTrack> = (0..501).map(stored_track).collect();
        let snapshot = SessionSnapshot {
            version: SUPPORTED_VERSION,
            queue,
            current_index: Some(500),
            position_ms: 0,
            repeat_mode: RepeatMode::Off,
            history: Vec::new(),
        };
        let text = snapshot.to_json().expect("snapshot 501 entri valid");
        let restored = SessionSnapshot::from_json(&text).expect("snapshot valid");
        assert_eq!(restored.queue.len(), 500);
        assert_eq!(restored.queue[0].source_id, "00000000001");
        assert_eq!(restored.queue[499].source_id, "00000000500");
        assert_eq!(restored.current_index, Some(499));
    }

    #[test]
    fn history_over_cap_keeps_newest_entries() {
        let history: Vec<StoredHistoryEntry> = (0..10_001).map(stored_history).collect();
        let snapshot = SessionSnapshot {
            version: SUPPORTED_VERSION,
            queue: Vec::new(),
            current_index: None,
            position_ms: 0,
            repeat_mode: RepeatMode::Off,
            history,
        };
        let text = snapshot.to_json().expect("snapshot 10001 entri valid");
        let restored = SessionSnapshot::from_json(&text).expect("snapshot valid");
        assert_eq!(restored.history.len(), 10_000);
        assert_eq!(restored.history[0].title, "Riwayat 1");
        assert_eq!(restored.history[9_999].title, "Riwayat 10000");
    }

    #[test]
    fn out_of_range_current_index_becomes_none() {
        let snapshot = SessionSnapshot {
            version: SUPPORTED_VERSION,
            queue: vec![stored_track(0), stored_track(1)],
            current_index: Some(99),
            position_ms: 0,
            repeat_mode: RepeatMode::Off,
            history: Vec::new(),
        };
        let text = snapshot.to_json().expect("snapshot contoh valid");
        let restored = SessionSnapshot::from_json(&text).expect("snapshot valid");
        assert_eq!(restored.queue.len(), 2);
        assert_eq!(restored.current_index, None);
    }

    #[test]
    fn tracks_rebuilds_queue_in_order() {
        let tracks = sample_snapshot().tracks();
        assert_eq!(tracks.len(), 2);
        assert_eq!(tracks[0].title, "Lagu Satu");
        assert_eq!(tracks[0].artist, "Artis Satu");
        assert_eq!(tracks[0].source_id(), "dQw4w9WgXcQ");
        assert_eq!(tracks[1].title, "Lagu Dua");
        assert_eq!(tracks[1].artist, "Artis Dua");
        assert_eq!(tracks[1].source_id(), "abc-123_AAA");
    }

    #[test]
    fn history_log_replays_entries_in_order() {
        let expected = vec![
            HistoryEntry {
                track_source_id: Some("dQw4w9WgXcQ".to_string()),
                title: "Lagu Satu".to_string(),
                artist: "Artis Satu".to_string(),
                played_at: UNIX_EPOCH + Duration::from_millis(1_700_000_000_000),
            },
            HistoryEntry {
                track_source_id: None,
                title: "Lokal".to_string(),
                artist: "Tanpa Artis".to_string(),
                played_at: UNIX_EPOCH + Duration::from_millis(1_700_000_060_000),
            },
        ];
        let log = sample_snapshot().history_log();
        assert_eq!(log.entries(), expected.as_slice());
    }

    #[test]
    fn save_and_load_round_trip_in_temp_dir() {
        let dir = fresh_temp_dir();
        let path = snapshot_path_in(&dir);
        let snapshot = sample_snapshot();
        let save_result = snapshot.save_to_path(&path);
        let load_result = SessionSnapshot::load_from_path(&path);
        let _ = std::fs::remove_dir_all(&dir);
        save_result.expect("snapshot contoh tersimpan");
        assert_eq!(load_result, Ok(Some(snapshot)));
    }

    #[test]
    fn load_missing_file_is_none() {
        let dir = fresh_temp_dir();
        let path = snapshot_path_in(&dir);
        let load_result = SessionSnapshot::load_from_path(&path);
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(load_result, Ok(None));
    }

    #[test]
    fn load_corrupt_file_is_invalid() {
        let dir = fresh_temp_dir();
        let path = snapshot_path_in(&dir);
        let write_result = std::fs::write(&path, "{");
        let load_result = SessionSnapshot::load_from_path(&path);
        let _ = std::fs::remove_dir_all(&dir);
        write_result.expect("berkas korup tertulis");
        assert!(matches!(
            load_result,
            Err(StorageError::Invalid(_))
        ));
    }

    #[test]
    fn load_newer_version_is_unsupported() {
        let dir = fresh_temp_dir();
        let path = snapshot_path_in(&dir);
        let text = r#"{
            "version": 2,
            "queue": [],
            "current_index": null,
            "position_ms": 0,
            "repeat_mode": "off",
            "history": []
        }"#;
        let write_result = std::fs::write(&path, text);
        let load_result = SessionSnapshot::load_from_path(&path);
        let _ = std::fs::remove_dir_all(&dir);
        write_result.expect("berkas versi baru tertulis");
        assert_eq!(load_result, Err(StorageError::UnsupportedVersion(2)));
    }

    #[test]
    fn second_save_replaces_first() {
        let dir = fresh_temp_dir();
        let path = snapshot_path_in(&dir);
        let first = sample_snapshot();
        let mut second = sample_snapshot();
        second.position_ms = 99_000;
        let first_save = first.save_to_path(&path);
        let second_save = second.save_to_path(&path);
        let load_result = SessionSnapshot::load_from_path(&path);
        let _ = std::fs::remove_dir_all(&dir);
        first_save.expect("snapshot pertama tersimpan");
        second_save.expect("snapshot kedua tersimpan");
        assert_eq!(load_result, Ok(Some(second)));
    }

    #[test]
    fn failed_save_keeps_existing_destination_and_no_temp_leftovers() {
        let dir = fresh_temp_dir();
        let path = snapshot_path_in(&dir);
        let first = sample_snapshot();
        let mut second = sample_snapshot();
        second.position_ms = 99_000;
        let first_save = first.save_to_path(&path);
        let remove_result = std::fs::remove_file(&path);
        let mkdir_result = std::fs::create_dir_all(&path);
        let second_save = second.save_to_path(&path);
        let second_is_io = matches!(second_save, Err(StorageError::Io(_)));
        let destination_is_dir = path.is_dir();
        let temp_leftovers = match std::fs::read_dir(&dir) {
            Ok(entries) => entries
                .filter_map(|entry| entry.ok())
                .map(|entry| entry.file_name().to_string_lossy().into_owned())
                .filter(|name| name.contains(".tmp."))
                .collect::<Vec<String>>(),
            Err(_) => vec!["<direktori tidak dapat dibaca>".to_string()],
        };
        let _ = std::fs::remove_dir_all(&dir);
        first_save.expect("snapshot pertama tersimpan");
        remove_result.expect("berkas pertama terhapus");
        mkdir_result.expect("direktori tujuan tercipta");
        assert!(second_is_io);
        assert!(destination_is_dir);
        assert!(temp_leftovers.is_empty(), "sisa temp: {temp_leftovers:?}");
    }

    #[test]
    fn load_reader_cap_rejects_oversized() {
        let text = sample_snapshot().to_json().expect("snapshot contoh valid");
        let bytes = text.into_bytes();
        let cap = (bytes.len() as u64).saturating_sub(1);
        let result = SessionSnapshot::load_from_reader_with_cap(
            std::io::Cursor::new(bytes),
            cap,
        );
        assert!(matches!(
            result,
            Err(StorageError::Invalid(_))
        ));
    }

    #[test]
    fn remove_from_path_missing_is_ok_and_existing_removed() {
        let dir = fresh_temp_dir();
        let path = snapshot_path_in(&dir);
        let snapshot = sample_snapshot();
        let save_result = snapshot.save_to_path(&path);
        let remove_existing = SessionSnapshot::remove_from_path(&path);
        let load_result = SessionSnapshot::load_from_path(&path);
        let remove_missing = SessionSnapshot::remove_from_path(&path);
        let _ = std::fs::remove_dir_all(&dir);
        save_result.expect("snapshot contoh tersimpan");
        assert_eq!(remove_existing, Ok(()));
        assert_eq!(load_result, Ok(None));
        assert_eq!(remove_missing, Ok(()));
    }

    #[test]
    fn empty_snapshot_round_trips_through_file() {
        let empty = SessionSnapshot::new(
            Vec::new(),
            None,
            Duration::from_millis(0),
            RepeatMode::Off,
            &[],
        );
        let queue_only = SessionSnapshot {
            queue: vec![stored_track(0)],
            ..empty.clone()
        };
        let history_only = SessionSnapshot {
            history: vec![stored_history(0)],
            ..empty.clone()
        };
        let empty_is_empty = empty.is_empty();
        let queue_only_is_empty = queue_only.is_empty();
        let history_only_is_empty = history_only.is_empty();
        let dir = fresh_temp_dir();
        let path = snapshot_path_in(&dir);
        let save_result = empty.save_to_path(&path);
        let load_result = SessionSnapshot::load_from_path(&path);
        let _ = std::fs::remove_dir_all(&dir);
        assert!(empty_is_empty);
        assert!(!queue_only_is_empty);
        assert!(!history_only_is_empty);
        save_result.expect("snapshot kosong tersimpan");
        assert_eq!(load_result, Ok(Some(empty)));
    }

    #[test]
    fn snapshot_path_in_joins_file_name() {
        let dir = PathBuf::from("data").join("Voidwave");
        let path = snapshot_path_in(&dir);
        assert_eq!(path, dir.join(SNAPSHOT_FILE_NAME));
        assert_eq!(
            path.file_name().and_then(|name| name.to_str()),
            Some(SNAPSHOT_FILE_NAME)
        );
    }

    #[test]
    fn temp_sibling_path_format() {
        let dest = PathBuf::from("data").join(SNAPSHOT_FILE_NAME);
        let temp = temp_sibling_path(&dest, 123, 7);
        let name = temp
            .file_name()
            .and_then(|name| name.to_str())
            .expect("nama temp valid");
        assert_eq!(temp.parent(), dest.parent());
        assert!(name.ends_with(".tmp.123.7"), "{name}");
        assert!(name.starts_with(SNAPSHOT_FILE_NAME), "{name}");
    }
}
