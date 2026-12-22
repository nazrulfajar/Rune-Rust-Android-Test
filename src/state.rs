//! State aplikasi dan transisi perintah, terpisah dari tampilan Rune.

use crate::music::{self, Track};
#[cfg(windows)]
use crate::windows::Player;
#[cfg(not(windows))]
use rune::{FileDialogOptions, Player};
use rune::{FileHandle, MediaSource, MediaStream, PlayerState, TextEdit, Tx};
use std::{io::Read, sync::mpsc, time::Duration};

pub(crate) type Answer<T> = Result<T, &'static str>;
pub(crate) type Pending<T> = mpsc::Receiver<Answer<T>>;

pub(crate) fn worker<T: Send + 'static>(
    run: impl FnOnce() -> Answer<T> + Send + 'static,
) -> Pending<T> {
    let (send, receive) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = send.send(run());
    });
    receive
}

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
            s.index = 0;
            s.detail = "File lokal".into();
            s.title = file.name().to_owned();
            s.player = None;
            s.loading = Some(worker(move || local(file)));
        }
        Ok(None) => {}
        Err(e) => s.message = e.into(),
    }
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
    pub(crate) queue: Vec<Track>,
    pub(crate) index: usize,
    pub(crate) ended: bool,
}

impl State {
    pub(crate) fn search(&mut self) {
        let q = self.query.text.trim().to_owned();
        if self.searching.is_some() {
            return;
        }
        if q.contains("://") {
            if !q.to_ascii_lowercase().starts_with("https://") {
                self.message = "Gunakan URL audio HTTPS.".into();
                return;
            }
            if self.loading.is_some() {
                return;
            }
            let Ok(url) = url::Url::parse(&q) else {
                self.message = "URL tidak valid.".into();
                return;
            };
            if !url.username().is_empty() || url.password().is_some() {
                self.message = "Gunakan URL tanpa kredensial.".into();
                return;
            }
            self.message.clear();
            self.results.clear();
            self.queue.clear();
            self.index = 0;
            self.player = None;
            self.title = url.host_str().unwrap_or("Streaming").to_string();
            self.detail = "Audio HTTPS".into();
            self.loading = Some(worker(move || Ok(MediaSource::Url(url.into()))));
            return;
        }
        if q.is_empty() || q.chars().count() > 160 {
            self.message = "Masukkan 1–160 karakter.".into();
            return;
        }
        self.results.clear();
        self.message = format!("Mencari “{q}”…");
        self.searching = Some(worker(move || music::search(&q)));
    }

    pub(crate) fn play(&mut self, index: usize) {
        if self.loading.is_some() {
            return;
        }
        let Some(t) = self.queue.get(index).cloned() else {
            return;
        };
        self.index = index;
        self.title = t.title.clone();
        self.detail = t.artist.clone();
        self.player = None;
        self.loading = Some(worker(move || music::resolve(t)));
    }
}

fn take<T>(job: &mut Option<Pending<T>>) -> Option<Answer<T>> {
    let result = match job.as_ref()?.try_recv() {
        Ok(v) => v,
        Err(mpsc::TryRecvError::Empty) => return None,
        Err(_) => Err("Proses terhenti. Coba lagi."),
    };
    *job = None;
    Some(result)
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
                s.play(s.index + 1);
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

#[cfg(test)]
mod tests {
    use super::*;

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
}
