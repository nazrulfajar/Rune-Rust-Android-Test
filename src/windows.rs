//! Keep network reads and AAC decoding off the UI and WASAPI callback threads.
use rodio::{Decoder, OutputStreamBuilder, Sink, Source, buffer::SamplesBuffer};
use rune::{MediaSource, MediaStream, PlayerState};
use std::{
    fs::File,
    io::{self, Read, Seek, SeekFrom},
    sync::{Arc, Mutex, mpsc},
    time::Duration,
};

struct Reader(MediaStream, u64);

impl Read for Reader {
    fn read(&mut self, dst: &mut [u8]) -> io::Result<usize> {
        let n = self.0.read_at(self.1, dst)?;
        self.1 += n as u64;
        Ok(n)
    }
}

impl Seek for Reader {
    fn seek(&mut self, from: SeekFrom) -> io::Result<u64> {
        self.1 = match from {
            SeekFrom::Start(n) => Some(n),
            SeekFrom::Current(n) => self.1.checked_add_signed(n),
            SeekFrom::End(n) => self.0.len().checked_add_signed(n),
        }
        .ok_or(io::ErrorKind::InvalidInput)?;
        Ok(self.1)
    }
}

pub(super) struct Progress {
    state: PlayerState,
    pending: usize,
    time: f64,
    duration: Option<f64>,
}

pub(super) enum Command {
    Play,
    Pause,
    Seek(f64),
}

pub(super) enum Player {
    Url(rune::Player),
    Audio {
        commands: mpsc::Sender<Command>,
        progress: Arc<Mutex<Progress>>,
    },
}

impl Player {
    pub fn audio(source: MediaSource) -> Self {
        if matches!(source, MediaSource::Url(_)) {
            return Self::Url(rune::Player::audio(source));
        }
        let (commands, rx) = mpsc::channel();
        let progress = Arc::new(Mutex::new(Progress {
            state: PlayerState::Loading,
            pending: 0,
            time: 0.,
            duration: None,
        }));
        let shared = progress.clone();
        std::thread::spawn(move || {
            let result = match source {
                MediaSource::File(path) => File::open(path).map_err(|_| ()).and_then(|file| {
                    let len = file.metadata().map_err(|_| ())?.len();
                    run(file, len, None::<fn() -> File>, rx, &shared)
                }),
                MediaSource::Stream(stream) => {
                    let len = stream.len();
                    run(
                        Reader(stream.clone(), 0),
                        len,
                        Some(move || Reader(stream.clone(), 0)),
                        rx,
                        &shared,
                    )
                }
                _ => Err(()),
            };
            if result.is_err() {
                let mut p = shared.lock().unwrap();
                p.state = PlayerState::Failed("Windows audio".into());
                p.pending = 0;
            }
        });
        Self::Audio { commands, progress }
    }

    fn send(&self, command: Command) {
        if let Self::Audio { commands, progress } = self {
            let mut p = progress.lock().unwrap();
            if commands.send(command).is_ok() {
                p.pending += 1;
            }
        }
    }

    pub fn play(&self) {
        match self {
            Self::Url(p) => p.play(),
            Self::Audio { .. } => self.send(Command::Play),
        }
    }
    pub fn pause(&self) {
        match self {
            Self::Url(p) => p.pause(),
            Self::Audio { .. } => self.send(Command::Pause),
        }
    }
    pub fn seek(&self, t: f64) {
        match self {
            Self::Url(p) => p.seek(t),
            Self::Audio { .. } => self.send(Command::Seek(t)),
        }
    }
    pub fn time(&self) -> f64 {
        match self {
            Self::Url(p) => p.time(),
            Self::Audio { progress, .. } => progress.lock().unwrap().time,
        }
    }
    pub fn duration(&self) -> Option<f64> {
        match self {
            Self::Url(p) => p.duration(),
            Self::Audio { progress, .. } => progress.lock().unwrap().duration,
        }
    }
    pub fn state(&self) -> PlayerState {
        match self {
            Self::Url(p) => p.state(),
            Self::Audio { progress, .. } => {
                let p = progress.lock().unwrap();
                if p.pending > 0 {
                    PlayerState::Loading
                } else {
                    p.state.clone()
                }
            }
        }
    }
    pub fn is_playing(&self) -> bool {
        matches!(self.state(), PlayerState::Playing)
    }
}

fn run<R: Read + Seek + Send + Sync + 'static>(
    reader: R,
    len: u64,
    restart: Option<impl Fn() -> R>,
    rx: mpsc::Receiver<Command>,
    shared: &Mutex<Progress>,
) -> Result<(), ()> {
    // Seekable MP4 probing scans every fragment before producing the first sample.
    // Read network streams progressively and restart from cached bytes to rewind.
    let open = |reader: R| {
        Decoder::builder()
            .with_data(reader)
            .with_byte_len(len)
            .with_seekable(restart.is_none())
            .build()
            .map_err(|_| ())
    };
    let mut decoder = open(reader)?;
    let duration = decoder.total_duration().map(|d| d.as_secs_f64());
    let rate = decoder.sample_rate();
    let channels = decoder.channels();
    let per_second = rate as usize * channels as usize;
    let output = OutputStreamBuilder::open_default_stream().map_err(|_| ())?;
    let mut sink = Sink::connect_new(output.mixer());
    sink.pause();
    let mut paused = true;
    let mut eof = false;
    let mut queued_until = 0.;
    let mut position: f64 = 0.;
    // Eight quarter-second buffers bound memory and absorb jitter at HTTP block boundaries.
    loop {
        let wait = if !eof && sink.len() < 8 {
            Duration::ZERO
        } else {
            Duration::from_millis(30)
        };
        let event = rx.recv_timeout(wait);
        let handled = usize::from(event.is_ok());
        match event {
            Err(mpsc::RecvTimeoutError::Disconnected) => return Ok(()),
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Ok(Command::Play) => {
                paused = false;
                sink.play();
            }
            Ok(Command::Pause) => {
                paused = true;
                sink.pause();
            }
            Ok(Command::Seek(t)) => {
                let t = t.min(duration.map_or(t, |d| d - 0.05)).max(0.);
                sink.stop();
                sink = Sink::connect_new(output.mixer());
                if paused {
                    sink.pause();
                }
                if t < queued_until {
                    if let Some(reset) = &restart {
                        decoder = open(reset())?;
                    }
                }
                decoder
                    .try_seek(Duration::from_secs_f64(t))
                    .map_err(|_| ())?;
                position = t;
                queued_until = t;
                eof = false;
            }
        }
        if !eof && sink.len() < 8 {
            let samples: Vec<_> = decoder
                .by_ref()
                .take((rate / 4) as usize * channels as usize)
                .collect();
            eof = samples.is_empty();
            if !eof {
                queued_until += samples.len() as f64 / per_second as f64;
                sink.append(SamplesBuffer::new(channels, rate, samples));
            }
        }
        let pending = sink.len();
        let state = if eof && pending == 0 {
            if queued_until == 0. || duration.is_some_and(|d| queued_until + 1. < d) {
                return Err(());
            }
            position = queued_until;
            PlayerState::Ended
        } else if paused {
            PlayerState::Ready
        } else {
            PlayerState::Playing
        };
        if pending > 0 {
            position = position
                .max(queued_until - pending as f64 * 0.25 + sink.get_pos().as_secs_f64())
                .min(queued_until);
        }
        let mut p = shared.lock().unwrap();
        *p = Progress {
            pending: p.pending - handled,
            state,
            time: position,
            duration,
        };
    }
}

#[test]
fn stream_reader_seeks() {
    let mut r = Reader(
        MediaStream::from_bytes(vec![1, 2, 3].into(), "audio/mp4", "m4a"),
        0,
    );
    let mut b = [0; 2];
    assert_eq!(r.seek(SeekFrom::End(-1)).unwrap(), 2);
    assert_eq!(r.read(&mut b).unwrap(), 1);
    assert_eq!(b[0], 3);
    assert!(r.seek(SeekFrom::Current(-4)).is_err());
    r.rewind().unwrap();
    r.read_exact(&mut b).unwrap();
    assert_eq!(b, [1, 2]);
}
