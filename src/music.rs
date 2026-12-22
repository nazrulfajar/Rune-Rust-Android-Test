use rune::{ByteStream, MediaSource, MediaStream};
use serde_json::{Value, json};
use std::{
    collections::VecDeque,
    io,
    sync::{Arc, Mutex},
    time::Duration,
};
use ureq::Agent;
use voidwave_core::job::Answer;

const UA: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 15_7_3) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/26.0 Safari/605.1.15";
const SEARCH_ERROR: &str = "Pencarian gagal. Periksa koneksi lalu coba lagi.";
const UNAVAILABLE: &str = "Audio tidak tersedia. Coba lagu lain.";

#[derive(Clone, Debug)]
pub struct Track {
    pub title: String,
    pub artist: String,
    id: String,
}

impl Track {
    pub fn link(&self) -> String {
        format!("https://music.youtube.com/watch?v={}", self.id)
    }
}

fn client() -> Agent {
    Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(18)))
        .user_agent(UA)
        .https_only(true)
        .build()
        .into()
}

pub fn search(query: &str) -> Answer<Vec<Track>> {
    let today = time::OffsetDateTime::now_utc();
    let version = format!(
        "1.{}{:02}{:02}.01.00",
        today.year(),
        today.month() as u8,
        today.day()
    );
    let payload = json!({
        "context":{"client":{"clientName":"WEB_REMIX","clientVersion":version,"hl":"id","gl":"ID"}},
        "query":query, "params":"EgWKAQIIAWoMEA4QChADEAQQCRAF"
    });
    let data: Value = client()
        .post("https://music.youtube.com/youtubei/v1/search?prettyPrint=false")
        .header("Origin", "https://music.youtube.com")
        .header("X-YouTube-Client-Name", "67")
        .header("X-YouTube-Client-Version", &version)
        .send_json(payload)
        .and_then(|mut r| r.body_mut().read_json())
        .map_err(|_| SEARCH_ERROR)?;
    let mut tracks = Vec::new();
    collect(&data["contents"], &mut tracks);
    if tracks.is_empty() {
        Err("Lagu tidak ditemukan. Coba kata lain.")
    } else {
        Ok(tracks)
    }
}

fn track(v: &Value) -> Option<Track> {
    let id = v.pointer("/playlistItemData/videoId")
        .or_else(|| v.pointer("/overlay/musicItemThumbnailOverlayRenderer/content/musicPlayButtonRenderer/playNavigationEndpoint/watchEndpoint/videoId"))?.as_str()?;
    if id.len() != 11
        || !id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    {
        return None;
    }
    let col = |n: usize| {
        v["flexColumns"][n]
            .pointer("/musicResponsiveListItemFlexColumnRenderer/text/runs/0/text")?
            .as_str()
    };
    Some(Track {
        id: id.into(),
        title: col(0)?.into(),
        artist: col(1).unwrap_or("YouTube Music").into(),
    })
}

fn collect(v: &Value, out: &mut Vec<Track>) {
    if out.len() >= 30 {
        return;
    }
    if let Some(item) = v.get("musicResponsiveListItemRenderer") {
        if let Some(t) = track(item) {
            if !out.iter().any(|other| other.id == t.id) {
                out.push(t);
            }
        }
        return;
    }
    match v {
        Value::Array(a) => a.iter().for_each(|x| collect(x, out)),
        Value::Object(m) => m.values().for_each(|x| collect(x, out)),
        _ => {}
    }
}

fn select(data: &Value) -> Option<(String, u64)> {
    data.pointer("/streamingData/adaptiveFormats")?
        .as_array()?
        .iter()
        .filter_map(|f| {
            if !f["mimeType"].as_str()?.starts_with("audio/mp4") {
                return None;
            }
            let url = url::Url::parse(f["url"].as_str()?).ok()?;
            let len = f["contentLength"].as_str()?.parse::<u64>().ok()?;
            if url.scheme() != "https"
                || !url.host_str()?.ends_with(".googlevideo.com")
                || !(1..=1_073_741_824).contains(&len)
            {
                return None;
            }
            Some((url.to_string(), len, f["bitrate"].as_u64().unwrap_or(0)))
        })
        .min_by_key(|(_, _, rate)| rate.abs_diff(128_000))
        .map(|(url, len, _)| (url, len))
}

const LOGIN: &str = "YouTube meminta login. Lanjutkan di YouTube Music.";
const TEMPORARY: &str = "Koneksi ke YouTube terputus. Coba lagi.";

fn retryable(error: &ureq::Error) -> bool {
    match error {
        ureq::Error::ConnectionFailed | ureq::Error::StatusCode(502..=504) => true,
        ureq::Error::Io(e) => e.kind() != io::ErrorKind::InvalidData,
        _ => false,
    }
}

fn request<T>(mut send: impl FnMut() -> Result<T, ureq::Error>) -> Result<T, ureq::Error> {
    match send() {
        Err(e) if retryable(&e) => send(),
        result => result,
    }
}

fn provider_error(error: ureq::Error) -> &'static str {
    match error {
        ureq::Error::StatusCode(401) => LOGIN,
        ureq::Error::StatusCode(403) => UNAVAILABLE,
        ureq::Error::StatusCode(429) => "Terlalu banyak permintaan. Coba lagi nanti.",
        _ => TEMPORARY,
    }
}

fn playable(data: &Value) -> Answer<(String, u64)> {
    match data
        .pointer("/playabilityStatus/status")
        .and_then(Value::as_str)
    {
        Some("OK") => select(data).ok_or(UNAVAILABLE),
        Some("LOGIN_REQUIRED") => Err(LOGIN),
        _ => Err(UNAVAILABLE),
    }
}

pub fn resolve(t: Track) -> Answer<MediaSource> {
    let agent = client();
    let raw = request(|| {
        agent
            .get("https://www.youtube.com/sw.js_data")
            .call()
            .and_then(|mut r| r.body_mut().read_to_string())
    })
    .map_err(provider_error)?;
    let info: Value =
        serde_json::from_str(raw.trim_start_matches(")]}'")).map_err(|_| UNAVAILABLE)?;
    let visitor = info
        .pointer("/0/2/0/0/13")
        .and_then(Value::as_str)
        .ok_or(UNAVAILABLE)?;
    let payload = json!({"videoId":t.id,"context":{"client":{
        "clientName":"VISIONOS","clientVersion":"1.02","deviceMake":"Apple",
        "deviceModel":"RealityDevice17,1","osName":"visionOS","osVersion":"26.5.23O471",
        "userAgent":UA,"visitorData":visitor,"hl":"en","gl":"US","utcOffsetMinutes":0
    }}});
    let data: Value = request(|| {
        agent
            .post("https://www.youtube.com/youtubei/v1/player?prettyPrint=false")
            .send_json(&payload)
            .and_then(|mut r| r.body_mut().read_json())
    })
    .map_err(provider_error)?;
    let (url, len) = playable(&data)?;
    let mut audio = Audio {
        url,
        len,
        agent,
        first: Vec::new(),
        block: Mutex::default(),
    };
    // Keep the MP4 header available when the decoder jumps to the index and back.
    audio.first = audio.fetch_block(0).map_err(|_| UNAVAILABLE)?;
    if audio.first.len() < 8 || &audio.first[4..8] != b"ftyp" {
        return Err(UNAVAILABLE);
    }
    Ok(MediaStream::new(Arc::new(audio)).into())
}

const BLOCK: u64 = 256 * 1024;

struct Audio {
    agent: Agent,
    url: String,
    len: u64,
    first: Vec<u8>,
    block: Mutex<VecDeque<(u64, Vec<u8>)>>,
}

impl Audio {
    fn fetch_block(&self, start: u64) -> io::Result<Vec<u8>> {
        let end = (start + BLOCK).min(self.len) - 1;
        let expected = format!("bytes {start}-{end}/{}", self.len);
        request(|| {
            let mut response = self
                .agent
                .get(&self.url)
                .header("Range", format!("bytes={start}-{end}"))
                .header("Accept-Encoding", "identity")
                .call()?;
            if response.status() != 206
                || response
                    .headers()
                    .get("Content-Range")
                    .and_then(|h| h.to_str().ok())
                    != Some(expected.as_str())
            {
                return Err(ureq::Error::Io(io::ErrorKind::InvalidData.into()));
            }
            let bytes = response
                .body_mut()
                .with_config()
                .limit(BLOCK)
                .read_to_vec()?;
            if bytes.len() as u64 != end - start + 1 {
                return Err(ureq::Error::Io(io::ErrorKind::UnexpectedEof.into()));
            }
            Ok(bytes)
        })
        .map_err(|err| match err {
            ureq::Error::StatusCode(code) => io::Error::other(format!("audio HTTP {code}")),
            ureq::Error::Io(err) => io::Error::from(err.kind()),
            _ => io::Error::other("audio transport"),
        })
    }
}

impl ByteStream for Audio {
    fn len(&self) -> u64 {
        self.len
    }
    fn mime(&self) -> &str {
        "audio/mp4"
    }
    fn ext(&self) -> &str {
        "m4a"
    }

    fn read_at(&self, offset: u64, dst: &mut [u8]) -> io::Result<usize> {
        if dst.is_empty() || offset >= self.len {
            return Ok(0);
        }
        let start = offset / BLOCK * BLOCK;
        let pos = (offset - start) as usize;
        let mut read = |bytes: &[u8]| {
            let n = dst.len().min(bytes.len() - pos);
            dst[..n].copy_from_slice(&bytes[pos..pos + n]);
            Ok(n)
        };
        if start == 0 {
            return read(&self.first);
        }
        let mut slot = self.block.lock().map_err(|_| io::Error::other("cache"))?;
        if let Some((_, bytes)) = slot.iter().find(|(offset, _)| *offset == start) {
            return read(bytes);
        }
        let bytes = self.fetch_block(start)?;
        let result = read(&bytes);
        // Windows reopens the progressive decoder on rewind. Retain up to 8 MiB.
        let capacity = if cfg!(windows) { 32 } else { 1 };
        if slot.len() == capacity {
            slot.pop_front();
        }
        slot.push_back((start, bytes));
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn login_required_stops_before_opening_any_stream() {
        let response = json!({
            "playabilityStatus":{"status":"LOGIN_REQUIRED"},
            "streamingData":{"adaptiveFormats":[{
                "mimeType":"audio/mp4", "url":"https://cdn.googlevideo.com/x", "contentLength":"999"
            }]}
        });
        assert_eq!(playable(&response), Err(LOGIN));
        assert_eq!(
            playable(&json!({"playabilityStatus":{"status":"ERROR"}})),
            Err(UNAVAILABLE)
        );
        assert_eq!(playable(&json!({})), Err(UNAVAILABLE));
    }

    #[test]
    fn official_link_uses_the_selected_track() {
        let t = Track {
            title: "A".into(),
            artist: "B".into(),
            id: "abc-123_AAA".into(),
        };
        assert_eq!(t.link(), "https://music.youtube.com/watch?v=abc-123_AAA");
    }

    #[test]
    fn only_network_or_server_failures_are_retried() {
        for code in [401, 403, 404, 429] {
            assert!(!retryable(&ureq::Error::StatusCode(code)));
        }
        assert!(retryable(&ureq::Error::StatusCode(503)));
    }
    #[test]
    fn songs_only_and_no_duplicates() {
        let col = |name: &str| json!({"musicResponsiveListItemFlexColumnRenderer":{"text":{"runs":[{"text":name}]}}});
        let item = json!({"musicResponsiveListItemRenderer":{"playlistItemData":{"videoId":"abc-123_AAA"},"flexColumns":[col("Halo"),col("Artis")]}});
        let mut hits = vec![];
        collect(&json!([{}, item, item]), &mut hits);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].artist, "Artis");
    }
    #[test]
    fn only_direct_mp4_from_media_host() {
        let f = |host: &str| json!({"mimeType":"audio/mp4; codecs=mp4a","url":format!("https://{host}/song"),"contentLength":"999"});
        let data = |x: Value| json!({"streamingData":{"adaptiveFormats":[x]}});
        assert!(select(&data(f("cdn.googlevideo.com.evil.test"))).is_none());
        assert_eq!(select(&data(f("cdn.googlevideo.com"))).unwrap().1, 999);
    }
    #[test]
    #[ignore = "live YouTube Music service"]
    fn live_audio() {
        let list = search("Debussy Clair de Lune").unwrap();
        let MediaSource::Stream(stream) = resolve(list[0].clone()).unwrap() else {
            panic!()
        };
        let mut buf = [0; 32];
        assert_eq!(stream.read_at(0, &mut buf).unwrap(), 32);
        assert_eq!(&buf[4..8], b"ftyp");
        let tail = stream.len() - 1;
        assert_eq!(stream.read_at(tail, &mut buf).unwrap(), 1);
        assert_eq!(stream.read_at(0, &mut buf).unwrap(), 32);
        assert_eq!(&buf[4..8], b"ftyp");
        #[cfg(windows)]
        {
            let info = rune::probe_media(MediaSource::Stream(stream)).expect("probe audio stream");
            assert!(info.has_sound && info.duration.is_some_and(|d| d > 0.));
        }
    }

    #[test]
    fn rewind_reuses_cached_ranges() {
        let audio = Audio {
            agent: client(),
            url: String::new(),
            len: 3 * BLOCK,
            first: vec![0; BLOCK as usize],
            block: Mutex::new(VecDeque::from([
                (BLOCK, vec![1; BLOCK as usize]),
                (2 * BLOCK, vec![2; BLOCK as usize]),
            ])),
        };
        let mut b = [0; 1];
        for i in [2, 0, 1, 2] {
            assert_eq!(audio.read_at(i * BLOCK, &mut b).unwrap(), 1);
            assert_eq!(b[0], i as u8);
        }
    }

    #[test]
    fn cached_seek_and_end_of_stream() {
        let a = Audio {
            agent: client(),
            url: String::new(),
            len: BLOCK + 5,
            first: vec![42; BLOCK as usize],
            block: Mutex::new(VecDeque::from([(BLOCK, vec![1, 2, 3, 4, 5])])),
        };
        let mut buf = [0; 4];
        assert_eq!(a.read_at(BLOCK + 3, &mut buf).unwrap(), 2);
        assert_eq!(buf, [4, 5, 0, 0]);
        assert_eq!(a.read_at(BLOCK, &mut buf).unwrap(), 4);
        assert_eq!(buf, [1, 2, 3, 4]);
        assert_eq!(a.read_at(BLOCK + 5, &mut buf).unwrap(), 0);
        assert_eq!(a.read_at(0, &mut buf).unwrap(), 4);
        assert_eq!(buf, [42; 4]);
    }

    #[test]
    fn denied_song_keeps_queue_and_recovery_actions() {
        let t = Track {
            title: "A".into(),
            artist: "B".into(),
            id: "abc-123_AAA".into(),
        };
        let mut state = crate::state::State::default();
        state.title = t.title.clone();
        state.queue.set_tracks(vec![t.clone(), t]);
        state.detail = LOGIN.into();
        let mut rt = rune::Runtime::new(
            state,
            crate::ui::view,
            (360., 740.),
            rune::Env::new(true, 2.),
        );
        rt.frame(0.);
        for key in ["official", "skip", "retry"] {
            assert!(rt.find(key).is_some(), "missing {key}");
        }
        assert!(rt.state.player.is_none());
        assert_eq!(rt.state.queue.current_index(), Some(0));
    }

    #[test]
    fn transient_failure_is_retried_once_but_login_is_not() {
        for (code, expected) in [(503, 2), (401, 1), (429, 1)] {
            let mut calls = 0;
            let result: Result<(), _> = request(|| {
                calls += 1;
                Err(ureq::Error::StatusCode(code))
            });
            assert!(result.is_err());
            assert_eq!(calls, expected);
        }
    }
}
