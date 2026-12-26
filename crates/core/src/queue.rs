//! Antrean putar: urutan item, posisi aktif, batas ukuran, identitas
//! kemunculan, dan shuffle deterministik.
//!
//! Persistensi metadata adalah urusan storage (snapshot v1 hanya menyimpan
//! urutan), begitu juga origin auto/user; repeat berada di playback.

const MAX_ENTRIES: usize = 500;

/// Antrean putar dengan posisi aktif tunggal dan batas 500 item.
pub struct Queue<T> {
    entries: Vec<T>,
    occurrence_ids: Vec<u64>,
    original_indices: Vec<usize>,
    next_occurrence: u64,
    shuffled: bool,
    current: Option<usize>,
}

impl<T> Default for Queue<T> {
    fn default() -> Self {
        Self {
            entries: Vec::new(),
            occurrence_ids: Vec::new(),
            original_indices: Vec::new(),
            next_occurrence: 1,
            shuffled: false,
            current: None,
        }
    }
}

impl<T> Queue<T> {
    /// Mengganti isi antrean; item pertama menjadi aktif bila ada.
    pub fn set_tracks(&mut self, items: Vec<T>) {
        let excess = items.len().saturating_sub(MAX_ENTRIES);
        let mut occurrence_ids = Vec::with_capacity(items.len());
        let mut original_indices = Vec::with_capacity(items.len());
        for index in 0..items.len() {
            occurrence_ids.push(self.next_occurrence);
            self.next_occurrence = self.next_occurrence.saturating_add(1);
            original_indices.push(index);
        }
        self.entries = items;
        self.occurrence_ids = occurrence_ids;
        self.original_indices = original_indices;
        self.entries.drain(..excess);
        self.occurrence_ids.drain(..excess);
        self.original_indices.drain(..excess);
        self.shuffled = false;
        self.current = (!self.entries.is_empty()).then_some(0);
    }

    /// Mengosongkan antrean dan posisinya.
    ///
    /// Counter kemunculan tidak direset, jadi ID tetap monoton naik.
    pub fn clear(&mut self) {
        self.entries.clear();
        self.occurrence_ids.clear();
        self.original_indices.clear();
        self.shuffled = false;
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

    /// ID kemunculan item pada index yang diberikan, bila ada.
    pub fn occurrence_at(&self, index: usize) -> Option<u64> {
        self.occurrence_ids.get(index).copied()
    }

    /// ID kemunculan item pada posisi aktif, bila ada.
    pub fn current_occurrence(&self) -> Option<u64> {
        self.occurrence_at(self.current?)
    }

    /// Posisi input awal item pada index yang diberikan, bila ada.
    pub fn original_index_at(&self, index: usize) -> Option<usize> {
        self.original_indices.get(index).copied()
    }

    /// Apakah antrean sedang dalam urutan acak.
    pub fn is_shuffled(&self) -> bool {
        self.shuffled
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

    /// Mengacak ekor antrean secara deterministik untuk seed yang sama.
    ///
    /// Item aktif dipindah ke depan, lalu sisa item diacak dengan
    /// Fisher-Yates memakai xorshift64* yang di-seed dari argumen.
    /// Antrean kosong atau tanpa posisi aktif tidak berubah.
    pub fn shuffle(&mut self, seed: u64) {
        if self.entries.is_empty() {
            return;
        }
        let Some(current_index) = self.current else {
            return;
        };
        let entry = self.entries.remove(current_index);
        self.entries.insert(0, entry);
        let occurrence = self.occurrence_ids.remove(current_index);
        self.occurrence_ids.insert(0, occurrence);
        let original_index = self.original_indices.remove(current_index);
        self.original_indices.insert(0, original_index);
        self.current = Some(0);
        let mut state = seed | 1;
        for i in (1..self.entries.len()).rev() {
            state ^= state >> 12;
            state ^= state << 25;
            state ^= state >> 27;
            let next = state.wrapping_mul(0x2545F4914F6CDD1D);
            let j = 1 + (next % i as u64) as usize;
            self.entries.swap(i, j);
            self.occurrence_ids.swap(i, j);
            self.original_indices.swap(i, j);
        }
        self.shuffled = true;
    }

    /// Mengembalikan urutan ke indeks input awal tiap item.
    ///
    /// Posisi aktif mengikuti kemunculan yang sama. No-op bila antrean
    /// tidak sedang diacak; antrean kosong hanya mematikan flag-nya.
    pub fn unshuffle(&mut self) {
        if !self.shuffled {
            return;
        }
        if self.entries.is_empty() {
            self.shuffled = false;
            return;
        }
        let current_occurrence = self.current_occurrence();
        let mut order: Vec<usize> = (0..self.entries.len()).collect();
        order.sort_by_key(|&index| self.original_indices[index]);
        self.permute_by(&order);
        self.current = current_occurrence.and_then(|occurrence| {
            self.occurrence_ids
                .iter()
                .position(|&id| id == occurrence)
        });
        self.shuffled = false;
    }

    /// Menyusun ulang ketiga vec mengikuti order (indeks lama per posisi baru).
    ///
    /// Perpindahan dilakukan dengan swap, sehingga T tidak perlu Clone.
    /// Kedua peta posisi diperbarui setiap swap agar pencarian posisi
    /// berikutnya tetap benar.
    fn permute_by(&mut self, order: &[usize]) {
        let len = self.entries.len();
        debug_assert_eq!(order.len(), len);
        let mut position_of: Vec<usize> = (0..len).collect();
        let mut element_at: Vec<usize> = (0..len).collect();
        for position in 0..len {
            let desired = order[position];
            let source = position_of[desired];
            if source != position {
                let displaced = element_at[position];
                self.entries.swap(position, source);
                self.occurrence_ids.swap(position, source);
                self.original_indices.swap(position, source);
                element_at.swap(position, source);
                position_of[desired] = position;
                position_of[displaced] = source;
            }
        }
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
        assert_eq!(q.original_index_at(0), Some(1));
        assert_eq!(q.original_index_at(499), Some(500));
        assert_eq!(q.occurrence_at(0), Some(2));
        assert_eq!(q.occurrence_at(499), Some(501));
        assert_eq!(q.occurrence_at(500), None);
        for index in 1..q.len() {
            assert!(q.occurrence_at(index).unwrap() > q.occurrence_at(index - 1).unwrap());
        }
    }

    #[test]
    fn occurrence_ids_distinguish_duplicate_content() {
        let q = queue(&["a", "a"]);
        assert_eq!(q.occurrence_at(0), Some(1));
        assert_eq!(q.occurrence_at(1), Some(2));
        assert_ne!(q.occurrence_at(0), q.occurrence_at(1));
        assert_eq!(q.current_occurrence(), Some(1));
        assert_eq!(q.occurrence_at(2), None);
        assert_eq!(q.original_index_at(0), Some(0));
        assert_eq!(q.original_index_at(1), Some(1));
    }

    #[test]
    fn occurrence_ids_stay_monotonic_across_set_tracks_and_clear() {
        let mut q = queue(&["a", "b"]);
        assert_eq!(q.occurrence_at(0), Some(1));
        assert_eq!(q.occurrence_at(1), Some(2));
        q.set_tracks(vec!["c"]);
        assert_eq!(q.occurrence_at(0), Some(3));
        assert!(q.occurrence_at(0).unwrap() > 2);
        assert_eq!(q.original_index_at(0), Some(0));
        q.clear();
        assert_eq!(q.current_occurrence(), None);
        assert_eq!(q.occurrence_at(0), None);
        assert_eq!(q.original_index_at(0), None);
        q.set_tracks(vec!["d", "e"]);
        assert_eq!(q.occurrence_at(0), Some(4));
        assert_eq!(q.occurrence_at(1), Some(5));
        assert!(q.occurrence_at(0).unwrap() > 3);
    }

    #[test]
    fn shuffle_order_is_deterministic_for_seed_42() {
        // Ekspektasi disimulasikan dari algoritme yang dipin: current "c"
        // ke depan, lalu Fisher-Yates ekor xorshift64* dengan seed 42.
        let mut q = queue(&["a", "b", "c", "d", "e", "f"]);
        assert_eq!(q.select(2), Some(2));
        q.shuffle(42);
        assert_eq!(q.entries(), ["c", "d", "f", "b", "e", "a"]);
        assert_eq!(q.occurrence_at(0), Some(3));
        assert_eq!(q.original_index_at(0), Some(2));
        assert!(q.is_shuffled());
        let mut again = queue(&["a", "b", "c", "d", "e", "f"]);
        assert_eq!(again.select(2), Some(2));
        again.shuffle(42);
        assert_eq!(again.entries(), q.entries());
        assert_eq!(again.current_occurrence(), q.current_occurrence());
    }

    #[test]
    fn shuffle_moves_current_item_to_the_front() {
        let mut q = queue(&["a", "b", "c", "d", "e", "f"]);
        assert_eq!(q.select(2), Some(2));
        let occurrence_before = q.current_occurrence();
        q.shuffle(42);
        assert_eq!(q.current_index(), Some(0));
        assert_eq!(q.entries()[0], "c");
        assert_eq!(q.current(), Some(&"c"));
        assert_eq!(q.current_occurrence(), occurrence_before);
    }

    #[test]
    fn unshuffle_restores_original_order_and_current() {
        let mut q = queue(&["a", "b", "c", "d", "e", "f"]);
        assert_eq!(q.select(2), Some(2));
        let occurrence_before = q.current_occurrence();
        q.shuffle(42);
        assert!(q.is_shuffled());
        q.unshuffle();
        assert_eq!(q.entries(), ["a", "b", "c", "d", "e", "f"]);
        assert_eq!(q.current_index(), Some(2));
        assert_eq!(q.current(), Some(&"c"));
        assert_eq!(q.current_occurrence(), occurrence_before);
        assert!(!q.is_shuffled());
        for index in 0..q.len() {
            assert_eq!(q.original_index_at(index), Some(index));
        }
    }

    #[test]
    fn shuffle_on_empty_queue_is_a_no_op() {
        let mut q = Queue::<&'static str>::default();
        q.shuffle(42);
        assert!(q.is_empty());
        assert!(!q.is_shuffled());
        assert_eq!(q.current_index(), None);
        assert_eq!(q.current_occurrence(), None);
        assert_eq!(q.occurrence_at(0), None);
        q.unshuffle();
        assert!(!q.is_shuffled());
        assert_eq!(q.current_index(), None);
    }

    #[test]
    fn shuffle_single_item_only_sets_the_flag() {
        let mut q = queue(&["only"]);
        let occurrence_before = q.current_occurrence();
        q.shuffle(42);
        assert_eq!(q.entries(), ["only"]);
        assert!(q.is_shuffled());
        assert_eq!(q.current_index(), Some(0));
        assert_eq!(q.current_occurrence(), occurrence_before);
        q.unshuffle();
        assert_eq!(q.entries(), ["only"]);
        assert!(!q.is_shuffled());
        assert_eq!(q.current_index(), Some(0));
    }

    #[test]
    fn unshuffle_without_shuffle_is_a_no_op() {
        let mut q = queue(&["a", "b", "c"]);
        assert_eq!(q.select(1), Some(1));
        let occurrence_before = q.current_occurrence();
        q.unshuffle();
        assert_eq!(q.entries(), ["a", "b", "c"]);
        assert_eq!(q.current_index(), Some(1));
        assert_eq!(q.current_occurrence(), occurrence_before);
        assert!(!q.is_shuffled());
    }

    #[test]
    fn reshuffle_keeps_current_front_and_all_items() {
        let mut q = queue(&["a", "b", "c", "d", "e", "f"]);
        assert_eq!(q.select(2), Some(2));
        let occurrence_before = q.current_occurrence();
        q.shuffle(42);
        q.shuffle(7);
        assert!(q.is_shuffled());
        assert_eq!(q.current_index(), Some(0));
        assert_eq!(q.current_occurrence(), occurrence_before);
        assert_eq!(q.entries()[0], "c");
        let mut sorted = q.entries().to_vec();
        sorted.sort_unstable();
        assert_eq!(sorted, ["a", "b", "c", "d", "e", "f"]);
    }
}
