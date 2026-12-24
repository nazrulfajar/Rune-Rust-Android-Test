//! Isi layar di dalam shell. Hanya membaca State dan mengirim perintah.
//!
//! Acuan: Voidwave-Apple (revisi beku .scratch/figcraft/Voidwave-Apple.document.json).
//! Beranda: frame 2067/2085/1250/1260, komponen 1195 Antrean sesi, 1200 Buka antrean,
//! 1201 Keterangan sampul, 1202 Arus suara, 1203 Suasana Desktop, 1210 Suasana Daftar.
//! Cari: frame 2216/2175/1284/1290, komponen 1198 Pencarian, 1199 Tombol, 1213 Baris lagu.
//! Pustaka: frame 5412/5563, komponen 5400 Tujuan Pustaka. Hanya aksi yang tersedia
//! di State yang ditautkan di tepi bawah; tujuan lain pada desain belum ada layarnya.

use super::controls::{pill, search_bar, section_header, wave};
use super::layout::Layout;
use super::theme::{self, Theme};
use crate::state::{Route, State, pick};
use rune::{El, LiveRegion, ScrollSpec, col, el, row, text};
use voidwave_sources::Track;

/// Suasana Beranda: nama kartu dan kueri yang diisikan ke Cari.
const MOODS: [(&str, &str); 4] = [
    ("Senja akustik", "akustik indonesia"),
    ("Fokus", "lofi instrumental"),
    ("Jazz malam", "jazz piano"),
    ("Indie lokal", "indie indonesia"),
];

fn padding(layout: Layout) -> f32 {
    match layout {
        // Frame Mobile menempatkan konten 20 unit dari tepi (320/412/460).
        Layout::Mobile => 20.,
        Layout::Medium => 24.,
        Layout::Wide => 32.,
    }
}

/// Halaman yang menggulir penuh di dalam area konten.
fn page(layout: Layout) -> El {
    col()
        .w_full()
        .grow(1.)
        .shrink()
        .min_h(0.)
        .padding(padding(layout))
        .gap(16.)
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
}

/// Bingkai tetap: isi yang menggulir diletakkan sebagai anak.
fn frame(layout: Layout) -> El {
    col()
        .w_full()
        .grow(1.)
        .shrink()
        .min_h(0.)
        .padding(padding(layout))
        .gap(8.)
}

/// Garis pemisah dengan lekukan kiri, seperti Garis pada komponen Baris lagu.
fn divider(inset: f32, t: &Theme) -> El {
    row()
        .w_full()
        .child(el().w(inset))
        .child(el().h(1.).grow(1.).fill(t.edge))
}

/// Motif gelombang pendek untuk sampul pengganti dan slot ikon baris.
fn beat(seed: &str, bars: usize, t: &Theme) -> El {
    let mut strip = row().items_center().gap(2.);
    for i in 0..bars {
        let h = 6. + ((i * 7 + seed.len() * 3) % 4) as f32 * 4.;
        strip = strip.child(el().w(3.).h(h).radius(1.).fill(t.primary));
    }
    strip
}

/// Ketukan lagu aktif pada komponen Baris lagu dan Keterangan sampul:
/// lima batang 3 unit, tinggi 10/18/7/14/9.
fn ketukan(t: &Theme) -> El {
    let mut strip = row().items_center().gap(1.);
    for h in [10., 18., 7., 14., 9.] {
        strip = strip.child(el().w(3.).h(h).radius(1.).fill(t.primary));
    }
    strip
}

/// Penanda jeda pada Keterangan sampul lagu aktif yang dijeda.
fn pause_bars(t: &Theme) -> El {
    row()
        .items_center()
        .gap(4.)
        .child(el().w(4.).h(13.).radius(1.).fill(t.primary))
        .child(el().w(4.).h(13.).radius(1.).fill(t.primary))
}

/// Sampul pengganti 48 unit: aset album belum tersedia, motif gelombang mewakilinya.
fn cover(seed: &str, t: &Theme) -> El {
    el().size(48., 48.)
        .radius(8.)
        .fill(t.group)
        .center()
        .child(beat(seed, 4, t))
}

/// Slot ikon 20 unit di awal baris Antrean sesi Pustaka.
/// Vektor ikon per baris belum tersedia sebagai aset; motif gelombang
/// menandai posisinya agar teks sejajar seperti pada komponen.
fn row_icon(seed: &str, t: &Theme) -> El {
    el().size(20., 20.)
        .radius(6.)
        .fill(t.control)
        .center()
        .child(beat(seed, 3, t))
}

/// Glyph teks interim per suasana; ikon vektor sejati belum tersedia.
/// Senja U+2600 (matahari), Fokus U+25CE (pusat sasaran), Jazz U+263E
/// (bulan), Indie U+266A (not balok) — simbol teks umum, bukan emoji.
fn mood_glyph(name: &str) -> &'static str {
    match name {
        "Senja akustik" => "☀",
        "Fokus" => "◎",
        "Jazz malam" => "☾",
        _ => "♪",
    }
}

/// Glyph utama selebar 24 unit tanpa latar chip, warna primary.
fn glyph_icon(glyph: &'static str, t: &Theme) -> El {
    el().w(24.)
        .center()
        .child(text(glyph).font(theme::track()).color(t.primary))
}

/// Gelombang suasana: loop 15 batang yang sama dengan controls::wave,
/// tetapi warna per batang berbeda per suasana — Senja coral pada batang
/// indeks 5, Indie lokal krem (ink) pada batang 3..=13, lainnya primary.
/// Parameter bool controls::wave tidak dapat mewakili pola ini.
fn mood_wave(name: &str, t: &Theme) -> El {
    let mut bars = row().items_center().gap(3.);
    for i in 0..15 {
        let h = 6. + ((i * 7 + name.len() * 3) % 5) as f32 * 4.;
        let color = if name == "Senja akustik" && i == 5 {
            t.coral
        } else if name == "Indie lokal" && (3..=13).contains(&i) {
            t.ink
        } else {
            t.primary
        };
        bars = bars.child(el().size(3., h).radius(2.).fill(color));
    }
    bars
}

/// Membuka antrean; di ponsel antrean tampil di layar pemutar.
fn open_queue(s: &mut State, layout: Layout) {
    s.open_queue();
    if layout.is_mobile() {
        s.go(Route::Player);
    }
}

pub(crate) fn home(s: &State, t: &Theme, layout: Layout, width: f32) -> El {
    let pad = padding(layout);
    let mut root = col()
        .w_full()
        .grow(1.)
        .shrink()
        .min_h(0.)
        .scroll(ScrollSpec {
            stick_bottom: false,
        });
    // Blok Ambiente pada Beranda membentang penuh selebar konten, jadi
    // jarak tepi dipasang pada tiap blok, bukan pada halaman.
    let queue_empty = s.queue.is_empty();
    if !queue_empty {
        root = root.child(
            col()
                .w_full()
                .px(pad)
                .pt(pad)
                .child(queue_section(s, t, layout, width)),
        );
    }
    root.child(explore_section(
        t,
        layout,
        width,
        if queue_empty { pad } else { 0. },
    ))
}

/// Ukuran sampul antrean per frame: 208 Desktop, 182 pada Medium dan pada
/// lebar konten mobile >= 360, 166 di bawahnya.
fn queue_cover(layout: Layout, width: f32) -> f32 {
    match layout {
        Layout::Wide => 208.,
        Layout::Medium => 182.,
        Layout::Mobile => {
            if width >= 360. {
                182.
            } else {
                166.
            }
        }
    }
}

/// Antrean sesi mendatar di puncak Beranda (frame 2067/2085).
fn queue_section(s: &State, t: &Theme, layout: Layout, width: f32) -> El {
    let size = queue_cover(layout, width);
    let mut strip = row()
        .w_full()
        .gap(if layout == Layout::Wide { 22. } else { 13. })
        .scroll_x();
    for (index, track) in s.queue.entries().iter().enumerate() {
        let active = s.queue.current_index() == Some(index);
        let playing = active && s.player.as_ref().is_some_and(|p| p.is_playing());
        let paused = active && s.player.is_some() && !playing;
        strip = strip.child(queue_tile(
            index, track, size, active, playing, paused, layout, t,
        ));
    }
    col()
        .w_full()
        .gap(12.)
        .child(
            row()
                .w_full()
                .h(48.)
                .items_center()
                .gap(8.)
                .child(
                    text("Antrean sesi")
                        .font(theme::display())
                        .color(t.ink)
                        .grow(1.)
                        .truncate(),
                )
                .child(
                    // Komponen Buka antrean (1200): teks "Lihat semua" sorotan.
                    row()
                        .key("home-queue")
                        .h(48.)
                        .min_w(48.)
                        .px(8.)
                        .items_center()
                        .gap(4.)
                        .focusable(true)
                        .label("Buka antrean")
                        .on_press(move |s: &mut State| open_queue(s, layout))
                        .child(text("Lihat semua").font(theme::label()).color(t.highlight))
                        .child(text("›").font(theme::emphasis()).color(t.highlight)),
                ),
        )
        .child(strip)
}

#[allow(clippy::too_many_arguments)]
fn queue_tile(
    index: usize,
    track: &Track,
    size: f32,
    active: bool,
    playing: bool,
    paused: bool,
    layout: Layout,
    t: &Theme,
) -> El {
    let marker = if playing {
        ketukan(t)
    } else if paused {
        pause_bars(t)
    } else {
        el().hidden(true)
    };
    // Keterangan sampul (1201): nomor di kiri atas, penanda di kiri bawah,
    // judul dan artis bertumpuk mulai 26 unit dari tepi kiri keterangan.
    let caption = row()
        .w_full()
        .items_start()
        .gap(6.)
        .child(
            col()
                .w(20.)
                .gap(4.)
                .child(
                    text(format!("{:02}", index + 1))
                        .font(theme::caption())
                        .color(if active { t.primary } else { t.ash }),
                )
                .child(marker),
        )
        .child(
            col()
                .grow(1.)
                .shrink()
                .gap(2.)
                .child(
                    text(track.title.clone())
                        .truncate()
                        .font(if layout == Layout::Mobile {
                            theme::label()
                        } else {
                            theme::emphasis()
                        })
                        .color(if active { t.primary } else { t.ink }),
                )
                .child(
                    text(track.artist.clone())
                        .truncate()
                        .font(theme::label())
                        .color(t.muted),
                ),
        );
    col()
        .w(size)
        .gap(11.)
        .focusable(true)
        .label(format!("Putar {} \u{00b7} {}", track.title, track.artist))
        .on_press(move |s: &mut State| s.play(index))
        .child(
            el().size(size, size)
                .radius(if size >= 120. { 16. } else { 8. })
                .fill(t.canvas)
                .border(1., t.edge)
                .center()
                .child(wave(&track.title, false, t)),
        )
        .child(caption)
}

/// Blok Jelajahi di atas Ambiente: gradien radial teal dari kiri atas
/// (stop 0,14/0,31 menuju 0,91/0,31) yang membentang selebar konten.
fn explore_section(t: &Theme, layout: Layout, width: f32, top_gap: f32) -> El {
    let pad = padding(layout);
    let spacing = match layout {
        Layout::Wide => 48.,
        Layout::Medium => 32.,
        Layout::Mobile => 12.,
    };
    let bottom = match layout {
        Layout::Wide => 40.,
        Layout::Medium => 32.,
        Layout::Mobile => 20.,
    };
    let heading_font = if layout == Layout::Wide {
        theme::hero()
    } else {
        theme::display()
    };
    let titles = col()
        .gap(8.)
        .child(
            text("Jelajahi YouTube Music")
                .font(heading_font)
                .color(t.ink),
        )
        .child(
            text("Pilih suasana untuk mulai mencari.")
                .font(theme::body())
                .color(t.muted),
        );
    let header = if layout.is_mobile() {
        titles.w_full()
    } else {
        // Arus suara (1202) mengisi sisi kanan atas blok Ambiente pada
        // Desktop dan Medium; clamp Medium lebih kecil daripada Desktop.
        let (min_flow, max_flow) = if layout == Layout::Wide {
            (160., 579.)
        } else {
            (140., 320.)
        };
        let flow_width = ((width - pad * 2.) * 0.38).clamp(min_flow, max_flow);
        row()
            .w_full()
            .items_center()
            .gap(24.)
            .child(titles.grow(1.).shrink())
            .child(sound_flow("arus", flow_width, t))
    };
    let moods = if layout.is_mobile() {
        mood_list(t, width)
    } else {
        mood_grid(width, layout, t)
    };
    let available = (width - pad * 2.).max(120.);
    col()
        .key("explore")
        .w_full()
        .px(pad)
        .pt(top_gap + spacing)
        .pb(bottom)
        .gap(if layout == Layout::Wide { 24. } else { 12. })
        .fill(t.canvas)
        .radial_gradient(
            [0.14, 0.31],
            [available * 0.62, available * 0.31],
            [(0., t.primary.alpha(0.13)), (1., t.canvas.alpha(0.))],
        )
        .child(header)
        .child(moods)
}

/// Arus suara (1202) sebagai deretan batang beramplop sinus mengikuti motif
/// gelombang Voidwave; jalur arus vektornya belum tersedia sebagai aset
/// (interim). Tinggi batang 32 +/- 24 mengikuti kurva sine yang sama.
fn sound_flow(seed: &str, width: f32, t: &Theme) -> El {
    let bars = ((width / 6.).floor() as usize).clamp(24, 96);
    let mut strip = row().items_center().gap(3.);
    for i in 0..bars {
        let h = 32. + 24. * (i as f32 * 0.45 + seed.len() as f32 * 0.1).sin();
        strip = strip.child(el().w(3.).h(h).radius(1.).fill(t.primary));
    }
    strip
}

/// Pilihan suasana sebagai daftar bertumpuk (1210) pada ponsel.
fn mood_list(t: &Theme, width: f32) -> El {
    // Tinggi baris Daftar: 52 pada 320, 55 pada 412, 60 pada 460.
    // Pada <= 340 tanpa ikon sama sekali (frame 1260) dan garis mulai
    // dari tepi teks baris; di atasnya glyph primary tanpa chip (1210).
    let height = if width >= 440. {
        60.
    } else if width <= 340. {
        52.
    } else {
        55.
    };
    let show_icon = width > 340.;
    let inset = if show_icon { 54. } else { 18. };
    let mut group = col().w_full().radius(12.).fill(t.group);
    for (index, (name, query)) in MOODS.iter().enumerate() {
        if index > 0 {
            group = group.child(divider(inset, t));
        }
        group = group.child(mood_row(index, name, query, height, show_icon, t));
    }
    group
}

fn mood_row(
    index: usize,
    name: &'static str,
    query: &'static str,
    height: f32,
    show_icon: bool,
    t: &Theme,
) -> El {
    let mut bar = row()
        .key(format!("mood-{index}"))
        .w_full()
        .h(height)
        .px(18.)
        .items_center()
        .gap(16.)
        .focusable(true)
        .label(name)
        .on_press(move |s: &mut State| s.start_mood(query));
    if show_icon {
        bar = bar.child(glyph_icon(mood_glyph(name), t));
    }
    bar.child(
        text(name)
            .font(theme::emphasis())
            .color(t.ink)
            .grow(1.)
            .truncate(),
    )
    .child(mood_wave(name, t))
    .child(text("\u{203a}").font(theme::track()).color(t.ash))
}

fn mood_grid(width: f32, layout: Layout, t: &Theme) -> El {
    let per_row = mood_columns(width - padding(layout) * 2.);
    let mut grid = col().key("mood-grid").w_full().gap(8.);
    for (chunk_index, chunk) in MOODS.chunks(per_row).enumerate() {
        let mut line = row().w_full().gap(8.);
        for (offset, (name, query)) in chunk.iter().enumerate() {
            let index = chunk_index * per_row + offset;
            line = line.child(mood_card(index, name, query, per_row, t));
        }
        for _ in chunk.len()..per_row {
            line = line.child(el().grow(1.));
        }
        grid = grid.child(line);
    }
    grid
}

/// Kartu Suasana Desktop (1203): per_row 4 setinggi 88 tanpa ikon;
/// per_row <= 2 setinggi 70 dengan glyph suasana primary di kiri tanpa chip.
fn mood_card(
    index: usize,
    name: &'static str,
    query: &'static str,
    per_row: usize,
    t: &Theme,
) -> El {
    let wide_card = per_row >= 4;
    let mut card = row()
        .key(format!("mood-{index}"))
        .grow(1.)
        .h(if wide_card { 88. } else { 70. })
        .px(18.)
        .items_center()
        .gap(12.)
        .radius(12.)
        .fill(t.group)
        .focusable(true)
        .label(name)
        .on_press(move |s: &mut State| s.start_mood(query));
    if !wide_card {
        card = card.child(glyph_icon(mood_glyph(name), t));
    }
    card.child(
        text(name)
            .font(theme::emphasis())
            .color(t.ink)
            .grow(1.)
            .truncate(),
    )
    .child(mood_wave(name, t))
    .child(text("\u{203a}").font(theme::track()).color(t.ash))
}

/// Kartu suasana per baris dari lebar konten yang tersedia.
/// Panduan hanya mengizinkan 1, 2 (2x2) atau 4 kolom.
fn mood_columns(available: f32) -> usize {
    const MIN_CARD: f32 = 240.;
    let fit = ((available.max(0.) + 8.) / (MIN_CARD + 8.)).floor() as usize;
    match fit {
        0 | 1 => 1,
        2 | 3 => 2,
        _ => 4,
    }
}

pub(crate) fn search(s: &State, t: &Theme, layout: Layout) -> El {
    let mut outer = frame(layout);
    // Bidang pencarian hanya di layar ini pada Mobile; pada >=600 sudah
    // ada di top bar shell.
    if layout.is_mobile() {
        outer = outer.child(search_bar(s, t, 72.));
    }
    let mut list = col()
        .w_full()
        .grow(1.)
        .shrink()
        .min_h(0.)
        .gap(8.)
        .scroll(ScrollSpec {
            stick_bottom: false,
        });
    if !s.results.is_empty() {
        list = list
            .child(
                row()
                    .w_full()
                    .items_center()
                    .gap(8.)
                    .child(
                        text("Hasil pencarian")
                            .font(theme::display())
                            .color(t.ink)
                            .grow(1.)
                            .truncate(),
                    )
                    .child(
                        text(format!("{} lagu", s.results.len()))
                            .font(theme::label())
                            .color(t.muted),
                    ),
            )
            .child(text("YouTube Music").font(theme::body()).color(t.muted))
            .child(results_list(s, t, layout));
    } else if s.searching.is_some() {
        list = list.child(
            col()
                .w_full()
                .gap(12.)
                .child(
                    text(s.message.clone())
                        .font(theme::track())
                        .color(t.ink)
                        .live_region(LiveRegion::Polite)
                        .w_full(),
                )
                .child(wave("mencari", false, t)),
        );
    } else if s.loading.is_some() {
        list = list.child(
            col()
                .w_full()
                .gap(8.)
                .child(
                    text("Menyiapkan audio\u{2026}")
                        .font(theme::track())
                        .color(t.ink),
                )
                .child(
                    text(s.title.clone())
                        .font(theme::body())
                        .color(t.muted)
                        .truncate(),
                ),
        );
    } else if s.message.is_empty() {
        list = list.child(
            text("Cari lagu, artis, atau masukkan URL audio HTTPS.")
                .font(theme::body())
                .color(t.muted),
        );
    } else {
        list = list.child(no_results(s, t));
    }
    outer.child(list)
}

fn results_list(s: &State, t: &Theme, layout: Layout) -> El {
    let mut list = col().w_full();
    for (index, track) in s.results.iter().enumerate() {
        let active = s
            .queue
            .current()
            .is_some_and(|current| current.link() == track.link());
        let (status, playing, paused) = if active {
            match &s.player {
                Some(p) if p.is_playing() => ("Diputar", true, false),
                Some(_) => ("Dijeda", false, true),
                // Tanpa player tidak ada status lagu; hanya Diputar/Dijeda.
                None => ("", false, false),
            }
        } else {
            ("", false, false)
        };
        list = list.child(result_row(index, track, status, playing, paused, t, layout));
    }
    list
}

/// Baris lagu hasil pencarian (1213): nomor, sampul 48, dan penanda status
/// lagu aktif di sisi kanan. Mobile: judul/artis bertumpuk. Non-mobile
/// (frame 2216): judul fleksibel dan kolom artis tetap 200 unit di kanannya.
/// Durasi pada komponen tidak dirender karena Track tidak membawa durasi.
fn result_row(
    index: usize,
    track: &Track,
    status: &'static str,
    playing: bool,
    paused: bool,
    t: &Theme,
    layout: Layout,
) -> El {
    let active = !status.is_empty();
    let height = if layout.is_mobile() { 68. } else { 84. };
    let trailing = if playing {
        row()
            .items_center()
            .gap(8.)
            .child(ketukan(t))
            .child(text(status).font(theme::caption()).color(t.primary))
    } else if paused {
        row()
            .items_center()
            .gap(8.)
            .child(pause_bars(t))
            .child(text(status).font(theme::caption()).color(t.primary))
    } else if active {
        text(status).font(theme::caption()).color(t.primary)
    } else {
        el().hidden(true)
    };
    let mut bar = row()
        .key(format!("track-{index}"))
        .w_full()
        .h(height)
        .items_center()
        .gap(12.)
        .focusable(true)
        .label(format!("{} \u{00b7} {}", track.title, track.artist))
        .on_press(move |s: &mut State| s.select_result(index))
        .child(
            text(format!("{:02}", index + 1))
                .font(theme::caption())
                .color(if active { t.primary } else { t.ash })
                .w(24.),
        )
        .child(cover(&track.title, t));
    if layout.is_mobile() {
        bar = bar.child(
            col()
                .grow(1.)
                .shrink()
                .gap(2.)
                .child(
                    text(track.title.clone())
                        .truncate()
                        .font(theme::emphasis())
                        .color(if active { t.primary } else { t.ink }),
                )
                .child(
                    text(track.artist.clone())
                        .truncate()
                        .font(theme::label())
                        .color(t.muted),
                ),
        );
    } else {
        bar = bar
            .child(
                col().grow(1.).shrink().child(
                    text(track.title.clone())
                        .truncate()
                        .font(theme::emphasis())
                        .color(if active { t.primary } else { t.ink }),
                ),
            )
            .child(
                text(track.artist.clone())
                    .w(200.)
                    .truncate()
                    .font(theme::label())
                    .color(t.muted),
            );
    }
    col()
        .w_full()
        .child(bar.child(trailing))
        .child(divider(96., t))
}

/// Pesan validasi dari State yang bukan kegagalan jaringan; pesannya tetap
/// ditampilkan apa adanya, bukan diganti salinan frame koneksi terputus.
fn is_validation(message: &str) -> bool {
    message.starts_with("Masukkan")
        || message.starts_with("Gunakan URL")
        || message.starts_with("URL tidak valid")
}

/// Keadaan kosong atau gagal (frame 1290 dan 1284). State belum punya penanda
/// galat terpisah; satu-satunya pemeriksaan pesan yang dipakai adalah format
/// hasil selesai dari poll yang persis "0 lagu dari YouTube Music" untuk
/// hasil kosong. Validasi didahulukan agar pesannya tidak masuk cabang
/// kosong; cabang ini hanya tercapai saat tidak sedang mencari/memuat,
/// karena search() menangani ketiga keadaan itu lebih dulu.
fn no_results(s: &State, t: &Theme) -> El {
    let empty_finished = s.results.is_empty() && s.message == "0 lagu dari YouTube Music";
    let (title, hint, retry, empty) = if is_validation(&s.message) {
        ("Pencarian gagal", s.message.clone(), false, false)
    } else if empty_finished {
        (
            "Tidak ada hasil",
            "Periksa ejaan atau coba kata kunci lain.".to_owned(),
            false,
            true,
        )
    } else {
        (
            "Pencarian gagal",
            "Periksa koneksi internet, lalu coba lagi.".to_owned(),
            !s.query.text.trim().is_empty(),
            false,
        )
    };
    let mut block = col()
        .w_full()
        .gap(8.)
        .pt(8.)
        .child(text(title).font(theme::display()).color(t.ink))
        .child(
            text(hint)
                .font(theme::body())
                .color(t.muted)
                .live_region(LiveRegion::Polite)
                .w_full(),
        );
    if empty {
        // Kunci wadah keadaan kosong (frame 1290) untuk tes layar.
        block = block.key("search-empty");
    }
    if retry {
        block = block.child(
            pill("Coba lagi", false, t)
                .key("search-retry")
                .on_press(|s: &mut State| s.search()),
        );
    }
    block
}

pub(crate) fn library(s: &State, t: &Theme, layout: Layout) -> El {
    // Tujuan Pustaka (5400): 72 unit pada Mobile, 64 unit pada Desktop.
    let height = if layout.is_mobile() { 72. } else { 64. };
    // Ikon awal Lagu di Perangkat memakai motif chip row_icon yang sama
    // dengan Antrean sesi (digambar persegi, terbukti tampil); tidak ada
    // glyph folder astral/emoji yang bergantung pada fallback font.
    page(layout)
        .child(
            col().w_full().max_w(522.).radius(12.).fill(t.group).child(
                library_row(
                    "Lagu di Perangkat",
                    "MP3, M4A, WAV",
                    height,
                    "file",
                    row_icon("Lagu di Perangkat", t),
                    t,
                )
                .on_press(pick),
            ),
        )
        // Antrean sesi di luar grup Koleksi (frame 5412: grup hanya berisi
        // tujuan pustaka); wadahnya sendiri agar tetap dapat dibuka.
        .child(
            col().w_full().max_w(522.).radius(12.).fill(t.group).child(
                library_row(
                    "Antrean sesi",
                    &format!("{} lagu", s.queue.len()),
                    height,
                    "open-queue",
                    row_icon("Antrean sesi", t),
                    t,
                )
                .on_press(move |s: &mut State| open_queue(s, layout)),
            ),
        )
        .child(section_header("SESI INI", t))
        .child(session_track(s, t))
}

/// Baris tujuan Pustaka: seluruh baris membuka tujuannya. Ikon awal
/// diberikan pemanggil (glyph tanpa chip, atau slot motif row_icon).
fn library_row(
    title: &'static str,
    detail: &str,
    height: f32,
    key: &'static str,
    icon: El,
    t: &Theme,
) -> El {
    row()
        .key(key)
        .w_full()
        .h(height)
        .px(18.)
        .items_center()
        .gap(16.)
        .focusable(true)
        .label(format!("{title} \u{00b7} {detail}"))
        .child(icon)
        .child(
            text(title)
                .font(theme::emphasis())
                .color(t.ink)
                .grow(1.)
                .truncate(),
        )
        .child(
            text(detail.to_owned())
                .font(theme::label())
                .color(t.muted)
                .truncate(),
        )
        .child(text("\u{203a}").font(theme::track()).color(t.ash))
}

fn session_track(s: &State, t: &Theme) -> El {
    let Some(track) = s.queue.current() else {
        return text("Belum ada lagu di antrean sesi ini.")
            .font(theme::body())
            .color(t.muted);
    };
    let (status, marker) = match &s.player {
        Some(p) if p.is_playing() => ("Diputar", ketukan(t)),
        Some(_) => ("Dijeda", pause_bars(t)),
        None => ("Siap", el().hidden(true)),
    };
    row()
        .w_full()
        .h(64.)
        .gap(12.)
        .items_center()
        .child(cover(&track.title, t))
        .child(
            col()
                .grow(1.)
                .shrink()
                .gap(2.)
                .child(
                    text(track.title.clone())
                        .truncate()
                        .font(theme::emphasis())
                        .color(t.ink),
                )
                .child(
                    text(track.artist.clone())
                        .truncate()
                        .font(theme::label())
                        .color(t.muted),
                ),
        )
        .child(marker)
        .child(text(status).font(theme::caption()).color(t.primary))
}

#[cfg(test)]
mod tests {
    use super::{Layout, mood_columns, mood_glyph, queue_cover};

    #[test]
    fn mood_columns_follow_available_width() {
        assert_eq!(mood_columns(328.), 1);
        assert_eq!(mood_columns(534.), 2);
        assert_eq!(mood_columns(647.), 2);
        assert_eq!(mood_columns(875.), 2);
        assert_eq!(mood_columns(1180.), 4);
    }

    #[test]
    fn queue_cover_thresholds() {
        assert_eq!(queue_cover(Layout::Wide, 320.), 208.);
        assert_eq!(queue_cover(Layout::Medium, 600.), 182.);
        assert_eq!(queue_cover(Layout::Mobile, 359.), 166.);
        assert_eq!(queue_cover(Layout::Mobile, 360.), 182.);
    }

    #[test]
    fn mood_glyphs_are_text_symbols() {
        assert_eq!(mood_glyph("Senja akustik"), "\u{2600}");
        assert_eq!(mood_glyph("Fokus"), "\u{25ce}");
        assert_eq!(mood_glyph("Jazz malam"), "\u{263e}");
        assert_eq!(mood_glyph("Indie lokal"), "\u{266a}");
    }
}
