#[cfg(voidwave_emulator)]
mod emulator;
mod music;
#[cfg(windows)]
mod windows;
use music::Track;
use rune::tok::type_;
use rune::{AppSpec, Cx, El, FileHandle, MediaSource, MediaStream, Tx, col, el, text};
#[cfg(not(windows))]
use rune::{FileDialogOptions, Player};
use rune::{PlayerState, ScrollSpec, TextEdit, TextStyle, hex, row, text_input};
use std::{io::Read, sync::mpsc, time::Duration};
#[cfg(windows)]
use windows::Player;

type Answer<T> = Result<T, &'static str>;
type Pending<T> = mpsc::Receiver<Answer<T>>;

fn worker<T: Send + 'static>(run: impl FnOnce() -> Answer<T> + Send + 'static) -> Pending<T> {
    let (send, receive) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = send.send(run());
    });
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
    file.reader()
        .and_then(|r| r.take(LIMIT + 1).read_to_end(&mut data))
        .map_err(|_| "Berkas tidak terbaca.")?;
    if data.len() as u64 > LIMIT {
        return Err("Batas berkas impor 64 MB.");
    }
    Ok(MediaStream::from_bytes(data.into(), mime, ext).into())
}

#[cfg(not(windows))]
fn pick(s: &mut State, tx: &mut Tx) {
    if s.loading.is_some() {
        return;
    }
    let options = FileDialogOptions::new().filter("Audio", &["mp3", "m4a", "wav"]);
    tx.pick_file(options, |s: &mut State, result, _| {
        picked(s, result.map_err(|_| "Gagal membuka pemilih berkas."))
    });
}

#[cfg(windows)]
fn pick(s: &mut State, _: &mut Tx) {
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
struct State {
    #[cfg(windows)]
    picking: Option<Pending<Option<FileHandle>>>,
    query: TextEdit,
    searching: Option<Pending<Vec<Track>>>,
    results: Vec<Track>,
    message: String,
    loading: Option<Pending<MediaSource>>,
    player: Option<Player>,
    title: String,
    detail: String,
    queue: Vec<Track>,
    index: usize,
    ended: bool,
}

impl State {
    fn search(&mut self) {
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

    fn play(&mut self, index: usize) {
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

fn poll(s: &mut State, _: f64, tx: &mut Tx) -> bool {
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
        emulator::observe(p);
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

fn clock(t: f64) -> String {
    let seconds = t as u64;
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

fn button(label: &'static str, primary: bool) -> El {
    let (bg, fg) = if primary {
        ("#93E2D3", "#102B32")
    } else {
        ("#2A344C", "#F5F6FF")
    };
    el().h(46.0)
        .px(14.0)
        .radius(16.0)
        .center()
        .fill(hex(bg).unwrap())
        .focusable(true)
        .label(label)
        .child(text(label).font(type_::LABEL).color(hex(fg).unwrap()))
}

fn view(s: &State, cx: &mut Cx<State>) -> El {
    let [top, right, bottom, left] = cx.safe_area();
    let ink = hex("#F5F6FF").unwrap();
    let subtle = hex("#B5BED5").unwrap();
    let accent = hex("#93E2D3").unwrap();
    let panel = hex("#1D263D").unwrap();
    let mut logo = row().gap(3.0).items_center();
    for h in [11., 23., 15., 31., 21., 9.] {
        logo = logo.child(el().size(4., h).radius(2.).fill(accent));
    }
    let heading = row()
        .w_full()
        .items_center()
        .gap(10.)
        .child(logo)
        .child(
            text("Voidwave")
                .font(TextStyle::new(24., 720.))
                .color(ink)
                .grow(1.),
        )
        .child(button("Buka file", false).key("file").on_press(pick));
    let search = row()
        .w_full()
        .gap(8.)
        .child(
            text_input(&s.query, type_::BODY)
                .key("query")
                .label("Cari di YouTube Music")
                .placeholder("Lagu, artis, atau URL HTTPS", subtle)
                .color(ink)
                .grow(1.)
                .shrink()
                .h(46.)
                .padding(13.)
                .radius(16.)
                .fill(panel)
                .on_edit(|s: &mut State| &mut s.query)
                .on_submit(|s: &mut State, _| s.search()),
        )
        .child(button("Cari", true).key("search").on_press(State::search));
    let mut list = col()
        .key("songs")
        .w_full()
        .grow(1.)
        .shrink()
        .gap(6.)
        .scroll(ScrollSpec {
            stick_bottom: false,
        });
    if s.message.is_empty() {
        list = list
            .child(text("Jelajahi YouTube Music").font(type_::TITLE).color(ink))
            .child(
                text("Pilih suasana untuk mulai mencari.")
                    .font(type_::BODY)
                    .color(subtle),
            );
        for (name, query, color) in [
            ("Senja akustik", "akustik indonesia", "#F5B399"),
            ("Fokus", "lofi instrumental", "#BBAAF9"),
            ("Jazz malam", "jazz piano", "#93E2D3"),
            ("Indie lokal", "indie indonesia", "#ABC9FF"),
        ] {
            let mut grooves = row().items_center().gap(3.);
            for i in 0..15 {
                let h = 8. + (i * name.len() % 17) as f32 * 2.;
                grooves = grooves.child(el().size(3., h).radius(2.).fill(hex(color).unwrap()));
            }
            list = list.child(
                row()
                    .w_full()
                    .h(76.)
                    .px(16.)
                    .items_center()
                    .radius(14.)
                    .fill(panel)
                    .focusable(true)
                    .label(name)
                    .on_press(move |s: &mut State| {
                        if s.searching.is_none() {
                            s.query = TextEdit::new(query);
                            s.search();
                        }
                    })
                    .child(
                        text(name)
                            .font(TextStyle::new(18., 630.))
                            .color(ink)
                            .grow(1.),
                    )
                    .child(grooves),
            );
        }
    } else {
        list = list.child(
            text(s.message.clone())
                .w_full()
                .font(type_::BODY)
                .color(subtle),
        );
        for (i, t) in s.results.iter().enumerate() {
            list = list.child(
                row()
                    .key(format!("track-{i}"))
                    .w_full()
                    .items_center()
                    .h(60.)
                    .gap(12.)
                    .focusable(true)
                    .label(t.title.clone())
                    .on_press(move |s: &mut State| {
                        if s.loading.is_none() {
                            s.queue = s.results.clone();
                            s.play(i);
                        }
                    })
                    .child(
                        text(format!("{:02}", i + 1))
                            .font(type_::LABEL)
                            .color(accent),
                    )
                    .child(
                        col()
                            .grow(1.)
                            .shrink()
                            .gap(3.)
                            .child(
                                text(t.title.clone())
                                    .truncate()
                                    .font(TextStyle::new(16., 600.))
                                    .color(ink),
                            )
                            .child(
                                text(t.artist.clone())
                                    .truncate()
                                    .font(type_::BODY)
                                    .color(subtle),
                            ),
                    ),
            );
        }
    }
    let mut root = col()
        .w_full()
        .h_full()
        .fill(hex("#10172A").unwrap())
        .pt(top + 14.)
        .pl(left + 16.)
        .pr(right + 16.)
        .pb(bottom.max(cx.keyboard_inset()) + 12.)
        .gap(16.)
        .child(heading)
        .child(search)
        .child(list);
    if !s.title.is_empty() && cx.keyboard_inset() == 0. {
        let info = if s.loading.is_some() {
            "Menyiapkan audio…"
        } else {
            &s.detail
        };
        let mut deck = col()
            .w_full()
            .radius(18.)
            .padding(14.)
            .gap(6.)
            .fill(panel)
            .child(
                text(s.title.clone())
                    .font(type_::TITLE)
                    .color(ink)
                    .truncate()
                    .w_full(),
            )
            .child(
                text(info.to_owned())
                    .font(type_::BODY)
                    .color(subtle)
                    .w_full(),
            );
        if s.player.is_none() && s.loading.is_none() && !s.queue.is_empty() {
            let mut recovery = row().gap(8.).w_full().child(
                button("Coba lagi", false)
                    .key("retry")
                    .on_press(|s: &mut State| s.play(s.index)),
            );
            if s.index + 1 < s.queue.len() {
                recovery = recovery.child(
                    button("Lewati", false)
                        .key("skip")
                        .on_press(|s: &mut State| s.play(s.index + 1)),
                );
            }
            deck = deck.child(recovery).child(
                button("Buka di YouTube Music", true)
                    .key("official")
                    .on_press(|s: &mut State, tx: &mut Tx| {
                        if let Some(t) = s.queue.get(s.index) {
                            if tx.open_url(&t.link()).is_err() {
                                s.detail = "Tidak bisa membuka tautan.".into();
                            }
                        }
                    }),
            );
        }
        if let Some(p) = &s.player {
            let duration = p.duration().unwrap_or(0.);
            let progress = (p.time() / duration.max(1.)).clamp(0., 1.) as f32;
            deck = deck.child(
                row()
                    .w_full()
                    .gap(8.)
                    .items_center()
                    .child(text(clock(p.time())).font(type_::LABEL).color(subtle))
                    .child(
                        row()
                            .grow(1.)
                            .h(4.)
                            .radius(2.)
                            .fill(subtle.alpha(0.25))
                            .child(el().h_full().grow(progress).radius(2.).fill(accent))
                            .child(el().h_full().grow(1. - progress)),
                    )
                    .child(text(clock(duration)).font(type_::LABEL).color(subtle)),
            );
            let mut controls = row().w_full().center().gap(6.);
            if s.index > 0 {
                controls = controls.child(
                    button("‹", false)
                        .label("Lagu sebelumnya")
                        .on_press(|s: &mut State| s.play(s.index.saturating_sub(1))),
                );
            }
            controls =
                controls
                    .child(button("−10", false).label("Mundur 10 detik").on_press(
                        |s: &mut State| {
                            if let Some(p) = &s.player {
                                p.seek((p.time() - 10.).max(0.));
                            }
                        },
                    ))
                    .child(
                        button(if p.is_playing() { "Jeda" } else { "Putar" }, true).on_press(
                            |s: &mut State| {
                                if let Some(p) = &s.player {
                                    if p.is_playing() {
                                        p.pause()
                                    } else {
                                        if s.ended {
                                            p.seek(0.);
                                            s.ended = false;
                                        }
                                        p.play()
                                    }
                                }
                            },
                        ),
                    )
                    .child(button("+10", false).label("Maju 10 detik").on_press(
                        |s: &mut State| {
                            if let Some(p) = &s.player {
                                p.seek(p.time() + 10.);
                            }
                        },
                    ));
            if s.index + 1 < s.queue.len() {
                controls = controls.child(
                    button("›", false)
                        .label("Lagu berikutnya")
                        .on_press(|s: &mut State| s.play(s.index + 1)),
                );
            }
            deck = deck.child(controls);
        }
        root = root.child(deck);
    }
    root
}

#[test]
fn mobile_search_validation() {
    let mut rt = rune::Runtime::new(
        State::default(),
        view,
        (360., 740.),
        rune::Env::new(true, 2.),
    );
    rt.frame(0.);
    let (x, y) = rt.find("search").unwrap();
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    rt.frame(0.02);
    assert!(rt.state.message.contains("160"));
}
pub fn start() {
    #[cfg(voidwave_emulator)]
    let init = emulator::init;
    #[cfg(not(voidwave_emulator))]
    let init = State::default;
    rune::run(AppSpec {
        poll: Some(poll),
        ..AppSpec::new("Voidwave", (460.0, 760.0), init, view)
    });
}

rune::android_main!(start);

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
