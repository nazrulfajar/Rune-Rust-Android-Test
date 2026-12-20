use rune::{AppSpec, Cx, El, FileDialogOptions, FileHandle, MediaSource, MediaStream, Player, Tx, col, el, text};
use rune::tok::{self, type_};
use std::{io::Read, sync::mpsc, time::Duration};

type Answer<T> = Result<T, &'static str>;
type Pending<T> = mpsc::Receiver<Answer<T>>;

fn worker<T: Send + 'static>(run: impl FnOnce() -> Answer<T> + Send + 'static) -> Pending<T> {
    let (send, receive) = mpsc::channel();
    std::thread::spawn(move || { let _ = send.send(run()); });
    receive
}

fn local(file: FileHandle) -> Answer<MediaSource> {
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
    file.reader().and_then(|r| r.take(LIMIT+1).read_to_end(&mut data))
        .map_err(|_| "Berkas tidak terbaca.")?;
    if data.len() as u64 > LIMIT { return Err("Batas berkas impor 64 MB."); }
    Ok(MediaStream::from_bytes(data.into(), mime, ext).into())
}

#[derive(Default)]
struct State {
    loading: Option<Pending<MediaSource>>,
    player: Option<Player>,
    title: String,
}

fn pick(_: &mut State, tx: &mut Tx) {
    let options = FileDialogOptions::new().filter("Audio", &["mp3", "m4a", "wav"]);
    tx.pick_file(options, |s: &mut State, result, _| match result {
        Ok(Some(file)) => {
            s.title = file.name().to_owned();
            s.player = None;
            s.loading = Some(worker(move || local(file)));
        }
        Ok(None) => {}
        Err(_) => s.title = "Gagal membuka pemilih berkas.".into(),
    });
}

fn poll(s: &mut State, _: f64, tx: &mut Tx) -> bool {
    if let Some(job) = &s.loading {
        tx.wake_after(Duration::from_millis(80));
        if let Ok(result) = job.try_recv() {
            s.loading = None;
            match result {
                Ok(source) => {
                    let player = Player::audio(source);
                    player.play();
                    s.player = Some(player);
                }
                Err(e) => s.title = e.into(),
            }
            return true;
        }
    }
    false
}

fn view(s: &State, _: &mut Cx<State>) -> El {
    let t = tok::theme(true);
    let mut root = col().w_full().h_full().center().gap(20.0).fill(t.bg)
        .child(text("Voidwave").font(type_::TITLE).color(t.text))
        .child(text(s.title.clone()).font(type_::BODY).color(t.text))
        .child(el().size(180.0,48.0).center().radius(24.0).fill(t.card).focusable(true)
            .key("file").on_press(pick).child(text("Buka audio").font(type_::BODY).color(t.text)));
    if let Some(p) = &s.player {
        root = root.child(text(if p.is_playing() {"Jeda"} else {"Putar"}).font(type_::BODY).color(t.text)
            .on_press(|s: &mut State| if let Some(p) = &s.player {
                if p.is_playing() {p.pause()} else {p.play()}
            }));
    }
    root
}

pub fn start() {
    rune::run(AppSpec { poll: Some(poll), ..AppSpec::new("Voidwave", (460.0,760.0), State::default, view) });
}

rune::android_main!(start);

#[test]
fn reject_unknown_import() {
    assert!(local(FileHandle::from_bytes("bad.txt", vec![0])).is_err());
}
