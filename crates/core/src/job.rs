//! Pekerjaan latar dan hasilnya. Daun tanpa ketergantungan pada modul lain.

use std::sync::mpsc;

/// Hasil satu pekerjaan latar; pesan galat sudah siap tampil.
pub type Answer<T> = Result<T, &'static str>;
/// Penerima hasil pekerjaan yang belum diambil.
pub type Pending<T> = mpsc::Receiver<Answer<T>>;

/// Menjalankan pekerjaan di thread sendiri dan mengembalikan penerimanya.
pub fn worker<T: Send + 'static>(run: impl FnOnce() -> Answer<T> + Send + 'static) -> Pending<T> {
    let (send, receive) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = send.send(run());
    });
    receive
}

/// Mengambil hasil bila sudah siap; pekerjaan yang selesai dikosongkan.
pub fn take<T>(job: &mut Option<Pending<T>>) -> Option<Answer<T>> {
    let result = match job.as_ref()?.try_recv() {
        Ok(v) => v,
        Err(mpsc::TryRecvError::Empty) => return None,
        Err(_) => Err("Proses terhenti. Coba lagi."),
    };
    *job = None;
    Some(result)
}
