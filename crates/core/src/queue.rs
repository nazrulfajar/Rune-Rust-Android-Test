//! Antrean putar: urutan item, posisi aktif, dan batas ukuran.
//!
//! Identitas kemunculan, origin auto/user, repeat, shuffle dan snapshot
//! ditambahkan saat ada konsumen yang membacanya (enqueue atau storage).

const MAX_ENTRIES: usize = 500;

/// Antrean putar dengan posisi aktif tunggal dan batas 500 item.
pub struct Queue<T> {
    entries: Vec<T>,
    current: Option<usize>,
}

impl<T> Default for Queue<T> {
    fn default() -> Self {
        Self {
            entries: Vec::new(),
            current: None,
        }
    }
}

impl<T> Queue<T> {
    /// Mengganti isi antrean; item pertama menjadi aktif bila ada.
    pub fn set_tracks(&mut self, items: Vec<T>) {
        let excess = items.len().saturating_sub(MAX_ENTRIES);
        self.entries = items;
        self.entries.drain(..excess);
        self.current = (!self.entries.is_empty()).then_some(0);
    }

    /// Mengosongkan antrean dan posisinya.
    pub fn clear(&mut self) {
        self.entries.clear();
        self.current = None;
    }

    /// Apakah antrean tidak berisi item.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Jumlah item dalam antrean.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Semua item dalam urutan putar, termasuk yang sudah lewat.
    pub fn entries(&self) -> &[T] {
        &self.entries
    }

    /// Posisi aktif bila antrean berisi.
    pub fn current_index(&self) -> Option<usize> {
        self.current
    }

    /// Item pada posisi aktif.
    pub fn current(&self) -> Option<&T> {
        self.entries.get(self.current?)
    }

    /// Memilih posisi aktif bila masih dalam batas isi antrean.
    pub fn select(&mut self, index: usize) -> Option<usize> {
        (index < self.entries.len()).then(|| {
            self.current = Some(index);
            index
        })
    }

    /// Apakah ada item sebelum posisi aktif.
    pub fn has_previous(&self) -> bool {
        self.current.is_some_and(|index| index > 0)
    }

    /// Apakah ada item sesudah posisi aktif.
    pub fn has_next(&self) -> bool {
        self.current
            .is_some_and(|index| index + 1 < self.entries.len())
    }

    /// Memindahkan posisi aktif satu item ke belakang bila ada.
    pub fn previous(&mut self) -> Option<usize> {
        let index = self.current?;
        (index > 0).then(|| {
            self.current = Some(index - 1);
            index - 1
        })
    }

    /// Memindahkan posisi aktif satu item ke depan bila ada.
    pub fn advance(&mut self) -> Option<usize> {
        let index = self.current?;
        (index + 1 < self.entries.len()).then(|| {
            self.current = Some(index + 1);
            index + 1
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn queue(items: &[&'static str]) -> Queue<&'static str> {
        let mut queue = Queue::default();
        queue.set_tracks(items.to_vec());
        queue
    }

    #[test]
    fn set_selects_the_first_item() {
        let mut q = queue(&["a", "b"]);
        assert_eq!(q.current_index(), Some(0));
        assert_eq!(q.current(), Some(&"a"));
        assert_eq!(q.select(1), Some(1));
        assert_eq!(q.current(), Some(&"b"));
        assert_eq!(q.select(2), None);
        assert_eq!(q.current(), Some(&"b"));
    }

    #[test]
    fn navigation_stops_at_the_edges() {
        let mut q = queue(&["a", "b"]);
        assert!(!q.has_previous());
        assert!(q.has_next());
        assert_eq!(q.previous(), None);
        assert_eq!(q.advance(), Some(1));
        assert!(!q.has_next());
        assert_eq!(q.advance(), None);
        assert_eq!(q.previous(), Some(0));
    }

    #[test]
    fn empty_queue_has_no_current() {
        let mut q = Queue::<u8>::default();
        assert!(q.is_empty());
        assert_eq!(q.current(), None);
        assert_eq!(q.advance(), None);
        assert_eq!(q.select(0), None);
        q.set_tracks(vec![7]);
        assert_eq!(q.current(), Some(&7));
        q.clear();
        assert!(q.is_empty());
        assert_eq!(q.current_index(), None);
        assert_eq!(q.previous(), None);
        assert!(!q.has_previous());
        assert!(!q.has_next());
    }

    #[test]
    fn entries_expose_order_and_length() {
        let q = queue(&["a", "b", "c"]);
        assert_eq!(q.len(), 3);
        assert_eq!(q.entries(), ["a", "b", "c"]);
    }

    #[test]
    fn set_tracks_restarts_at_the_first_item() {
        let mut q = queue(&["a", "b", "c"]);
        q.select(2);
        q.set_tracks(vec!["d", "e"]);
        assert_eq!(q.current_index(), Some(0));
        assert_eq!(q.current(), Some(&"d"));
        assert!(!q.has_previous());
    }

    #[test]
    fn set_tracks_empty_clears_current() {
        let mut q = queue(&["a", "b"]);
        assert_eq!(q.select(1), Some(1));
        q.set_tracks(vec![]);
        assert!(q.is_empty());
        assert_eq!(q.current_index(), None);
        assert_eq!(q.current(), None);
        assert!(!q.has_previous());
        assert!(!q.has_next());
        assert_eq!(q.previous(), None);
        assert_eq!(q.advance(), None);
        assert!(q.entries().is_empty());
    }

    #[test]
    fn cap_keeps_the_newest_entries() {
        let mut q = Queue::default();
        q.set_tracks((0..501).collect::<Vec<u32>>());
        // Item tertua (0) dibuang; 500 item terbaru tersisa.
        assert_eq!(q.current(), Some(&1));
        assert_eq!(q.select(500), None);
        assert_eq!(q.select(499), Some(499));
        assert_eq!(q.current(), Some(&500));
        assert!(!q.has_next());
    }
}
