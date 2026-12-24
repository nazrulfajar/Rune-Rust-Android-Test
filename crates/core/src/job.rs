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

#[cfg(test)]
mod tests {
    use super::*;

    fn take_when_ready<T>(job: &mut Option<Pending<T>>) -> Option<Answer<T>> {
        for _ in 0..1_000_000 {
            if let Some(result) = take(job) {
                return Some(result);
            }
            std::thread::yield_now();
        }
        None
    }

    #[test]
    fn successful_job_is_delivered_exactly_once() {
        let mut job = Some(worker(|| Ok(42)));
        assert_eq!(take_when_ready(&mut job), Some(Ok(42)));
        assert!(job.is_none());
        assert_eq!(take(&mut job), None);
    }

    #[test]
    fn take_on_empty_keeps_the_pending_slot() {
        let (gate_send, gate_receive) = std::sync::mpsc::channel::<()>();
        let mut job = Some(worker(move || {
            let _ = gate_receive.recv();
            Ok("selesai")
        }));
        assert_eq!(take(&mut job), None);
        assert!(job.is_some());
        let _ = gate_send.send(());
        assert_eq!(take_when_ready(&mut job), Some(Ok("selesai")));
        assert!(job.is_none());
    }

    #[test]
    fn panicked_job_returns_error_and_clears_the_slot() {
        let (started_send, started_receive) = std::sync::mpsc::channel::<()>();
        let mut job = Some(worker::<i32>(move || {
            let _ = started_send.send(());
            panic!("pekerja sengaja gagal")
        }));
        // Pekerja sudah pasti berjalan sebelum panic; tinggal menunggu
        // disconnect-nya, bukan lagi spawn thread-nya.
        assert!(started_receive.recv().is_ok());
        assert_eq!(
            take_when_ready(&mut job),
            Some(Err("Proses terhenti. Coba lagi."))
        );
        assert!(job.is_none());
        assert_eq!(take(&mut job), None);
    }
}
