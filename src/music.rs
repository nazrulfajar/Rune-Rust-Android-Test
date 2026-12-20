use super::Answer;
use rune::{ByteStream, MediaSource, MediaStream};
use serde_json::{Value, json};
use std::{
    io,
    sync::{Arc, Mutex},
    time::Duration,
};
use ureq::Agent;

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

pub fn resolve(t: Track) -> Answer<MediaSource> {
    let agent = client();
    let raw = agent
        .get("https://www.youtube.com/sw.js_data")
        .call()
        .and_then(|mut r| r.body_mut().read_to_string())
        .map_err(|_| UNAVAILABLE)?;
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
    let data: Value = agent
        .post("https://www.youtube.com/youtubei/v1/player?prettyPrint=false")
        .send_json(payload)
        .and_then(|mut r| r.body_mut().read_json())
        .map_err(|_| UNAVAILABLE)?;
    if data
        .pointer("/playabilityStatus/status")
        .and_then(Value::as_str)
        == Some("LOGIN_REQUIRED")
    {
        return Err("YouTube meminta login untuk lagu ini.");
    }
    let (url, len) = select(&data).ok_or(UNAVAILABLE)?;
    let audio = Audio {
        url,
        len,
        agent,
        block: Mutex::default(),
    };
    Ok(MediaStream::new(Arc::new(audio)).into())
}

// Native decoders can seek between the MP4 index and samples. Retain only the latest block.
struct Audio {
    agent: Agent,
    url: String,
    len: u64,
    block: Mutex<(u64, Vec<u8>)>,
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
        let mut cache = self.block.lock().map_err(|_| io::Error::other("cache"))?;
        if offset < cache.0 || offset >= cache.0 + cache.1.len() as u64 {
            let end = (offset + 262143).min(self.len - 1);
            let mut response = self
                .agent
                .get(&self.url)
                .header("Range", format!("bytes={offset}-{end}"))
                .header("Accept-Encoding", "identity")
                .call()
                .map_err(|_| io::Error::other("audio request"))?;
            let expected = format!("bytes {offset}-{end}/{}", self.len);
            if response.status() != 206
                || response
                    .headers()
                    .get("Content-Range")
                    .and_then(|h| h.to_str().ok())
                    != Some(expected.as_str())
            {
                return Err(io::Error::other("invalid range"));
            }
            let bytes = response
                .body_mut()
                .with_config()
                .limit(262144)
                .read_to_vec()
                .map_err(|_| io::Error::other("audio data"))?;
            if bytes.len() as u64 != end - offset + 1 {
                return Err(io::ErrorKind::UnexpectedEof.into());
            }
            *cache = (offset, bytes);
        }
        let remaining = &cache.1[(offset - cache.0) as usize..];
        let n = remaining.len().min(dst.len());
        dst[..n].copy_from_slice(&remaining[..n]);
        Ok(n)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
    }

    #[test]
    fn cached_seek_and_end_of_stream() {
        let a = Audio {
            agent: client(),
            url: String::new(),
            len: 8,
            block: Mutex::new((3, vec![1, 2, 3, 4, 5])),
        };
        let mut buf = [0; 4];
        assert_eq!(a.read_at(6, &mut buf).unwrap(), 2);
        assert_eq!(buf, [4, 5, 0, 0]);
        assert_eq!(a.read_at(3, &mut buf).unwrap(), 4);
        assert_eq!(buf, [1, 2, 3, 4]);
        assert_eq!(a.read_at(8, &mut buf).unwrap(), 0);
    }
}
