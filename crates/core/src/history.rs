//! Riwayat putar: urutan pencatatan, entri, dan batas ukuran.
//!
//! Log ini append-only: entri lama tidak diubah atau diurut ulang;
//! entri tertua hanya dibuang bila batas ukuran terlampaui.

use std::time::SystemTime;

const MAX_ENTRIES: usize = 10_000;

/// Satu entri riwayat putar apa adanya saat diterima.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HistoryEntry {
    pub track_source_id: Option<String>,
    pub title: String,
    pub artist: String,
    pub played_at: SystemTime,
}

/// Log riwayat putar append-only dengan batas 10.000 entri.
#[derive(Default)]
pub struct HistoryLog {
    entries: Vec<HistoryEntry>,
}

impl HistoryLog {
    /// Menambahkan satu entri; entri tertua dibuang bila melebihi batas.
    pub fn record(&mut self, entry: HistoryEntry) {
        self.entries.push(entry);
        let excess = self.entries.len().saturating_sub(MAX_ENTRIES);
        self.entries.drain(..excess);
    }

    /// Semua entri dalam urutan pencatatan.
    pub fn entries(&self) -> &[HistoryEntry] {
        &self.entries
    }

    /// Jumlah entri dalam log.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Apakah log tidak berisi entri.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn entry(title: &str) -> HistoryEntry {
        HistoryEntry {
            track_source_id: None,
            title: title.to_string(),
            artist: "artist".to_string(),
            played_at: SystemTime::UNIX_EPOCH + Duration::from_secs(1),
        }
    }

    #[test]
    fn empty_log_has_no_entries() {
        let log = HistoryLog::default();
        assert!(log.is_empty());
        assert_eq!(log.len(), 0);
        assert!(log.entries().is_empty());
    }

    #[test]
    fn record_keeps_received_order() {
        let mut log = HistoryLog::default();
        assert!(log.is_empty());
        assert_eq!(log.len(), 0);

        let mut first = entry("pertama");
        first.track_source_id = Some("src-1".to_string());
        log.record(first);
        assert!(!log.is_empty());
        assert_eq!(log.len(), 1);

        log.record(entry("kedua"));
        assert_eq!(log.len(), 2);
        assert_eq!(log.entries()[0].track_source_id.as_deref(), Some("src-1"));
        assert_eq!(log.entries()[0].title, "pertama");
        assert_eq!(log.entries()[0].artist, "artist");
        assert_eq!(
            log.entries()[0].played_at,
            SystemTime::UNIX_EPOCH + Duration::from_secs(1)
        );
        assert_eq!(log.entries()[1].title, "kedua");
        assert_eq!(log.entries()[1].track_source_id, None);
    }

    #[test]
    fn cap_keeps_the_newest_entries() {
        let mut log = HistoryLog::default();
        for index in 0..10_001 {
            log.record(entry(&format!("lagu-{index}")));
        }
        assert_eq!(log.len(), MAX_ENTRIES);
        assert_eq!(log.entries()[0].title, "lagu-1");
        assert_eq!(log.entries()[MAX_ENTRIES - 1].title, "lagu-10000");
    }
}
