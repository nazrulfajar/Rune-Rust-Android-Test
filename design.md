---
name: Voidwave
description: Panduan visual pemutar musik Rust dan Rune untuk Android, iOS, dan Windows.
colors:
  canvas: "#151515"
  ink: "#fffbeb"
  edge: "#383835"
  muted: "#b8b8b8"
  ash: "#a6a6a6"
  bronze: "#504f4a"
  primary: "#00b18c"
  coral: "#ff4a5f"
typography:
  title:
    fontFamily: "TASA Orbiter"
    fontSize: "24px"
    fontWeight: 600
    lineHeight: 1.1
    letterSpacing: "-0.02em"
  body:
    fontFamily: "TASA Orbiter"
    fontSize: "16px"
    fontWeight: 400
    lineHeight: 1.2
  label:
    fontFamily: "TASA Orbiter"
    fontSize: "14px"
    fontWeight: 500
    lineHeight: 1.2
    letterSpacing: "0.02em"
spacing:
  xs: "8px"
  sm: "16px"
  md: "24px"
  lg: "32px"
rounded:
  card: "12px"
  pill: "900px"
components:
  primary-action:
    backgroundColor: "{colors.primary}"
    textColor: "{colors.canvas}"
    rounded: "{rounded.pill}"
    padding: "12px 16px"
  player:
    backgroundColor: "{colors.canvas}"
    textColor: "{colors.ink}"
    rounded: "{rounded.card}"
    padding: "{spacing.sm}"
---

# Voidwave — Panduan desain lintas platform

## Overview

> Saat musik diputar, mata langsung menemukan judul lagu, posisi putar, dan tombol Jeda.

Voidwave memakai satu antarmuka berbahasa Indonesia di Android, iOS, dan Windows. Pengguna bisa membuka file lokal, mencari lagu di YouTube Music, atau memasukkan URL audio HTTPS langsung. Ketiga jalur berakhir di panel pemutar yang sama.

Struktur navigasi memakai Spotify dan YouTube Music sebagai acuan pola untuk desktop dan ponsel: sidebar di layar lebar, tab bawah di ponsel, pemutar yang selalu terlihat selama ada lagu aktif, dan antrean yang bisa dibuka tanpa kehilangan konteks. Acuan itu hanya untuk susunan dan interaksi. Warna, tipografi, bentuk, dan motif gelombang tetap milik Voidwave sesuai panduan ini.

Dokumen ini menetapkan **arah desain baru**: identitas visual dari Allfeat, struktur shell dari pola Spotify dan YouTube Music. Antarmuka Rune di [src/ui/](src/ui/) memakai token tema panduan ini. Panduan ini mempertahankan alur dan motif gelombang Voidwave dalam tema gelap. Cakupan fitur mengikuti [README](README.md).

Prioritas layar berubah sesuai aktivitas. Saat baru dibuka, tonjolkan pencarian dan empat pilihan suasana. Setelah pengguna memilih lagu, pertahankan panel pemutar di bawah selama hasil pencarian bergulir. Pencarian berikutnya boleh mengubah daftar tanpa mengubah identitas lagu yang sedang terdengar.

## Colors

| Token | Nilai | Pemakaian di Voidwave |
| --- | --- | --- |
| `canvas` | `#151515` | Latar jendela, kartu, bidang pencarian, panel pemutar |
| `ink` | `#fffbeb` | Nama aplikasi, judul lagu, teks masukan, ikon utama |
| `edge` | `#383835` | Garis dalam kartu, pemisah antarhasil, dan latar tipis item navigasi aktif |
| `muted` | `#b8b8b8` | Artis, sumber audio, petunjuk, waktu |
| `ash` | `#a6a6a6` | Nomor urut dan teks contoh masukan |
| `bronze` | `#504f4a` | Garis dekoratif dan tepi label sumber |
| `primary` | `#00b18c` | Aksi utama, bagian progres yang terlewati, penanda lagu aktif |
| `coral` | `#ff4a5f` | Aksen gelombang dan garis tipis pada panel gagal putar |

**Kontras tombol.** Gunakan teks dan ikon arang pada isi teal. Rasio kontrasnya sekitar 6,7:1, sedangkan krem pada teal hanya sekitar 2,6:1. Untuk tombol transparan, gunakan teks krem di atas arang. Pertahankan kontras teks biasa minimal 4,5:1 dan penanda kontrol penting minimal 3:1 dengan latar terdekat.

**Warna dan makna.** Satu tombol teal per kelompok aksi: **Cari** di area pencarian, **Putar** atau **Jeda** di pemutar. Saat sumber YouTube Music gagal, **Buka di YouTube Music** dapat mengambil posisi aksi utama di panel. Tulis pesan kesalahan dengan warna krem. Selalu sertakan teks atau bentuk yang menjelaskan status berwarna.

## Typography

Gunakan TASA Orbiter dengan bobot 400, 500, dan 600. Sertakan font dalam paket aplikasi agar tampil konsisten saat offline. Jika font atau glif judul lagu tidak tersedia, gunakan sans-serif sistem untuk karakter yang diperlukan. Pertahankan ejaan, aksara, dan kapitalisasi metadata asli.

| Peran | Ukuran logis | Bobot | Tinggi baris | Jarak huruf |
| --- | ---: | ---: | ---: | ---: |
| Judul pembuka pada jendela lebar | 40 | 600 | 1,00 | −0,02 em |
| Voidwave dan judul bagian ringkas | 24 | 600 | 1,10 | −0,02 em |
| Judul lagu di pemutar | 20 | 600 | 1,20 | −0,02 em |
| Pilihan suasana | 18 | 500 | 1,20 | normal |
| Judul hasil dan tombol utama | 16 | 500 | 1,20 | normal |
| Masukan dan pesan status | 16 | 400 | 1,20 | normal |
| Artis dan sumber | 14 | 400 | 1,20 | normal |
| Waktu dan nomor urut | 13 | 500 | 1,20 | +0,02 em |

Gunakan angka berlebar tetap jika tersedia agar waktu tidak menggeser bilah progres. Beri judul panjang hingga dua baris dan tampilkan elipsis di akhir. Sediakan judul lengkap bagi pembaca layar. Saat ukuran teks sistem membesar, tambah tinggi baris atau susun ulang kontrol.

## Layout

Semua ukuran `px` dalam token adalah **unit logis** pada skala dasar Rune. Gunakan lebar area konten setelah inset sistem untuk memilih susunan. Uji jendela Windows yang sempit dengan aturan yang sama seperti ponsel.

| Lebar tersedia | Shell navigasi | Tata letak konten | Jarak tepi | Pilihan suasana |
| --- | --- | --- | ---: | --- |
| < 600 | Tab bawah tiga tujuan; mini player di atas tab | Satu kolom, pemutar di bawah daftar | 16 | Empat baris |
| 600–959 | Rail kiri 72 dengan label sebagai tooltip saat fokus atau hover; panel antrean 320–360 bila dibuka | Satu kolom, judul dan kontrol pemutar dapat berdampingan | 24 | Kisi 2 × 2 |
| ≥ 960 | Sidebar kiri 240–280; panel antrean 320–360 bila dibuka | Konten di tengah, lebar maksimum 1.200; daftar dan pemutar sejajar tepinya | 32 | Empat kolom jika label muat, selain itu 2 × 2 |

Angka 600 dan 960 di sini menggantikan perkiraan awal 600/1000 di rencana rewrite; panduan ini yang mengikat.

**Susunan shell pada dua ujung breakpoint (ringkas; 600–959 memakai rail sesuai tabel):**

```text
┌─────────────┬────────────────────────────────────────────────┬─────────────────┐
│ Voidwave    │ [‹]  Beranda      [Cari lagu…] [Cari]          │ Antrean   [×]   │
│             ├────────────────────────────────────────────────┤                 │
│             │ Konten bergulir                                │ Gelombang Tenang│
│ Beranda     │                                                │ Laut Dalam      │
│ Cari        │                                                │                 │
│ Pustaka     │                                                │ Berikutnya      │
│             │                                                │ 03 Kota Tidur   │
│             │                                                │    Nadi         │
│ SESI INI    │                                                │                 │
│ Antrean 6   │                                                │                 │
├─────────────┴────────────────────────────────────────────────┴─────────────────┤
│ Gelombang Tenang · Laut Dalam   [‹][−10][Jeda][+10][›]  1:08 ━╸ 3:42  [Antrean]│
└────────────────────────────────────────────────────────────────────────────────┘

< 600
┌──────────────────────────────┐
│ Beranda              [Cari]  │
├──────────────────────────────┤
│ Konten bergulir              │
│                              │
├──────────────────────────────┤
│ Gelombang Tenang      [Jeda] │
├──────────────────────────────┤
│ Beranda   Cari   Pustaka     │
└──────────────────────────────┘
```

- Gunakan 8 unit di antara kontrol, 16 antarbagian yang terkait, 24 sebelum daftar. Sisakan ruang sesuai tinggi aktual panel agar lagu terakhir selalu dapat dijangkau.
- **Android:** jaga top bar dan kontrol bawah di luar bilah sistem serta area gestur. Saat papan ketik muncul, pastikan kueri dan aksi Cari terlihat.
- **iOS:** ikuti area aman di sekitar kamera dan indikator Home. Gunakan pemilih dokumen sistem untuk **Buka file**.
- **Windows:** ikuti urutan fokus kanonik di bagian Navigasi dan shell. Enter mengirim kueri saat masukan aktif. Enter atau Spasi mengaktifkan tombol yang memiliki fokus.
- Pada layar pendek atau teks besar, izinkan top bar dan hasil bergulir bersama. Jika lima kontrol tidak muat, pindahkan tombol sebelumnya dan berikutnya ke baris kedua. Pertahankan **Putar/Jeda** di tengah.

## Navigasi dan shell

Pola yang diambil dari Spotify dan YouTube Music adalah susunan tujuan, posisi pemutar, dan cara membuka antrean. Jangan meniru merek, ikon, ilustrasi, warna, atau aset mereka.

### Tujuan

Hanya tujuan berstatus **Sekarang** (cakupan shell issue 2–3) yang dirender di versi ini. Baris **Rencana** mencatat arah agar arsitektur tidak menghalanginya; itu bukan janji UI dan tidak boleh muncul sebagai tautan mati.

| Tujuan | Sekarang | Rencana | Tab bawah | Sidebar/rail |
| --- | --- | --- | --- | --- |
| Beranda | Suasana dan antrean sesi | Mix lokal, terakhir diputar | Ya | Ya |
| Cari | Kueri dan hasil YouTube Music | Riwayat, filter, jelajah | Ya | Ya |
| Pustaka | **Buka file** dan antrean sesi | Favorit, playlist, unduhan, riwayat, file perangkat | Ya | Ya |
| Pemutar | Bar bawah di desktop; mini player dan layar penuh di ponsel | Lirik, sleep timer | Tidak | Tidak |
| Pengaturan | Belum ada layar | Tema, cache, sumber, privasi, versi | Tidak | Nanti |
| Unduhan | Belum ada layar | Salinan offline | Tidak | Nanti |
| Terakhir diputar | Belum ada layar | Riwayat kronologis | Tidak | Nanti |
| Playlist | Belum ada layar | Daftar dan detail playlist | Tidak | Nanti |

**Buka file** hanya ada di layar Pustaka, satu tombol per pohon UI. Di ponsel, tujuan masa depan dibuka dari Pustaka saat layarnya tersedia. Jangan membuat tautan yang berakhir di layar kosong.

### Desktop dan tablet

- **≥ 960:** sidebar kiri selebar 240–280 unit, penuh dari atas sampai bar pemutar. Kelompokkan merek, tiga tujuan utama, lalu status sesi di bawah. Item aktif memakai teks krem, indikator teal 3 unit di kiri, dan latar `edge` tipis; jangan hanya mengandalkan warna.
- **600–959:** ganti sidebar dengan rail 72 unit. Tampilkan tujuan yang sama dengan penanda ringkas; label lengkap muncul sebagai tooltip dan menjadi nama aksesibel.
- Top bar berisi tombol kembali/riwayat, judul layar, dan bidang pencarian global. Tombol kembali hanya muncul bila riwayat bisa dikembalikan.
- **Antrean:** ≥ 600 berupa panel kanan opsional selebar 320–360 yang dapat ditutup; < 600 berupa bagian di layar pemutar penuh. Isinya lagu aktif, berikutnya, dan riwayat sesi. Buka lewat tombol antrean di bar pemutar atau layar pemutar.
- Bar pemutar berada di bawah kolom konten dan panel antrean. Ia memuat judul, artis/sumber, waktu, progres, lima kontrol transport, dan tombol antrean. Pada layar sempit, prioritas: judul, Putar/Jeda, lalu kontrol lain.

### Ponsel

- Top bar ringkas berisi judul tab aktif dan aksi **Cari** (kecuali di tab Cari). **Buka file** ada di Pustaka.
- Tab bawah tiga tujuan: **Beranda**, **Cari**, **Pustaka**. Indikator aktif berupa bentuk atau label tebal dan teal, bukan hanya warna.
- Mini player setinggi 56–64 unit berada tepat di atas tab bawah selama ada lagu aktif. Ketuk untuk membuka layar pemutar penuh; tombol Putar/Jeda tetap bisa diakses langsung.
- Saat papan ketik muncul, konten menyusut dan mini player serta tab bawah tetap terlihat, terdorong di atas papan ketik. Jangan menutupi bidang masukan.
- Layar pemutar penuh memuat judul panjang maksimal dua baris, artis/sumber, bilah geser dengan area sentuh 48 unit, lima kontrol transport, tombol antrean, dan bagian antrean di bawahnya.
- Kembali menutup pemutar penuh (termasuk bagian antreannya) sebelum berpindah tab atau keluar aplikasi. Fokus keyboard kembali ke tombol pembuka.

### Aksesibilitas dan fokus

- Setiap tujuan, tombol ikon, dan kontrol transport punya nama aksesibel lengkap dalam bahasa Indonesia.
- Urutan fokus mengikuti shell aktif. Sidebar/rail: sidebar atau rail, top bar, konten, panel antrean, bar pemutar. Tab bawah: top bar, konten, mini player, tab bawah. Layar pemutar penuh dibaca berurutan setelah dibuka; baris antrean inline adalah tab stop biasa setelah kontrol transport, lalu fokus kembali ke tombol pembuka saat layar ditutup.
- Umumkan perubahan lagu dan kegagalan sekali, bukan waktu yang berubah tiap detik.
- Target sentuh minimal 48 × 48 unit. Garis fokus krem 2 unit dengan celah arang 2 unit dan tidak terpotong.
- Keadaan aktif, sedang diputar, dan gagal selalu punya teks atau bentuk pendamping.

## Elevation & Depth

Gunakan sapuan radial teal beropasitas 25% di belakang judul **Jelajahi YouTube Music**, memudar hingga transparan dalam sekitar 70% tinggi area konten. Redupkan saat hasil muncul. Jika renderer belum mendukung gradien, pertahankan latar arang polos.

Kartu dan panel memakai garis dalam 1 unit `edge`. Tombol utama memakai garis dalam 2 unit krem beropasitas 25%. Saat audio gagal, satu garis horizontal setebal 1 unit dapat memudar dari arang ke koral lalu kembali ke arang di tepi atas panel. Hindari bayangan luar, efek kaca, dan blur.

## Shapes

| Elemen | Geometri |
| --- | --- |
| Cari, Buka file, kontrol putar, bidang masukan | Pil, radius 900; tombol ikon persegi menjadi lingkaran |
| Kartu suasana dan panel pemutar | Radius 12, isi 16 unit di ponsel dan hingga 24 di layar lebar |
| Hasil pencarian | Baris datar dalam satu daftar, tinggi minimum 64, pemisah 1 unit |
| Bilah progres | Tinggi 4, ujung bulat radius 2; hanya menampilkan posisi di panel bawah |
| Bilah geser (layar pemutar penuh) | Visual 4 unit di dalam area sentuh 48 unit |

Sediakan sasaran sentuh minimal 48 × 48 unit logis. Ikon 20–24 unit boleh berada di dalam sasaran yang lebih besar. Untuk fokus keyboard, gunakan garis luar krem 2 unit dengan celah arang 2 unit. Pastikan garis fokus tidak terpotong di tepi daftar.

## Components

### Top bar dan pencarian

Top bar adalah satu-satunya bilah aplikasi di luar layar. Di ≥ 600, ia berisi tombol kembali bila ada riwayat, judul layar, bidang pencarian, dan tombol **Cari**. Di < 600, ia berisi judul tab dan aksi **Cari**; bidang pencarian tampil di layar Cari. Merek tinggal di sidebar atau rail; di < 600 top bar memakai judul tab tanpa merek. **Buka file** hanya ada di Pustaka. Gunakan label aksesibel “Cari lagu, artis, atau masukkan URL audio HTTPS” dan contoh singkat “Lagu, artis, atau URL HTTPS”. Jika sempit, letakkan tombol Cari di bawah bidang.

| Masukan | Respons |
| --- | --- |
| Judul atau artis | Cari di YouTube Music. Tampilkan “Mencari ‘…’…” lalu jumlah lagu atau petunjuk untuk mengubah kueri. |
| URL audio HTTPS langsung | Tampilkan nama host dan “Audio HTTPS” di pemutar. Hindari menampilkan parameter URL. |
| File MP3, M4A, atau WAV | Tampilkan nama file dan “File lokal”. Jika pemilih dibatalkan, pertahankan layar sebelumnya. |
| Kueri kosong atau URL tidak valid | Pertahankan masukan agar bisa diperbaiki. Gunakan pesan spesifik seperti “Gunakan URL audio HTTPS.” |

### Jelajahi musik

Tampilkan **Jelajahi YouTube Music** dan “Pilih suasana untuk mulai mencari.” sebelum pencarian pertama. Setiap kartu menjalankan pencarian dan mengisi bidang dengan kueri yang dipakai.

| Kartu | Kueri | Bentuk gelombang di sisi kanan |
| --- | --- | --- |
| Senja akustik | `akustik indonesia` | Puncak lebar yang makin rendah, satu aksen koral |
| Fokus | `lofi instrumental` | Batang teal pendek dan berulang |
| Jazz malam | `jazz piano` | Tinggi berselang-seling, jeda di tengah |
| Indie lokal | `indie indonesia` | Dua kelompok puncak krem dengan ujung teal |

Pertahankan motif Voidwave berupa 15 batang selebar 3 unit dengan sela 3 unit. Buat motif statis dan sembunyikan dari pembaca layar. Animasi gelombang hanya untuk lagu yang benar-benar diputar. Saat pengurangan gerak aktif, gunakan ikon statis dan label status.

### Hasil dan antrean

Setiap baris hasil dan antrean memuat nomor urut, judul, dan artis; blok lagu aktif di atas antrean boleh tanpa nomor. Seluruh baris dapat dipilih. Memilih hasil menyalin daftar tersebut ke antrean sesi dan mulai memutar lagu pilihan. Jika pengguna mencari lagi, cocokkan penanda aktif berdasarkan identitas lagu, karena nomor baris bisa sama di daftar berbeda.

Tampilkan **Diputar** dengan ikon gelombang teal saat audio berjalan dan **Dijeda** dengan ikon jeda saat berhenti sementara. Jika lagu aktif tidak ada di hasil baru, cukup tunjukkan di panel bawah. Setelah lagu selesai, lanjutkan ke lagu berikutnya bila tersedia.

### Panel pemutar

| Keadaan | Isi dan tindakan |
| --- | --- |
| Belum memilih audio | Berikan seluruh ruang kepada pilihan suasana atau hasil. Sembunyikan panel kosong. |
| Menyiapkan sumber | Tampilkan judul dan “Menyiapkan audio…”. Cegah aktivasi ganda selama pemuatan. |
| Sedang diputar | Tampilkan judul, artis atau sumber, waktu, progres, dan **Jeda**. |
| Dijeda | Pertahankan posisi dan ubah **Jeda** menjadi **Putar** di tempat yang sama. |
| Durasi belum diketahui | Tampilkan waktu berjalan dan `–:––` untuk total. Hindari persentase perkiraan. |
| Akhir antrean | Kembalikan **Putar** untuk memulai ulang lagu terakhir. |
| Lagu YouTube Music gagal dimuat | Pertahankan judul dan alasan kegagalan. Sediakan **Coba lagi**, **Lewati** jika ada lagu berikutnya, serta **Buka di YouTube Music** untuk tautan resmi. |
| File atau URL langsung gagal | Tampilkan alasan yang tersedia dan arahkan pengguna ke **Buka file** atau bidang URL sesuai sumber. |

Urutan kontrol: **Lagu sebelumnya · Mundur 10 detik · Putar/Jeda · Maju 10 detik · Lagu berikutnya**. Sembunyikan perpindahan lagu yang tidak tersedia tanpa menggeser tombol tengah. Bilah progres panel bawah hanya menunjukkan posisi dan tidak dapat di-seek; bilah geser di layar pemutar penuh memakai area sentuh 48 unit. Gunakan tombol `−10` dan `+10` untuk berpindah waktu.

Berikan nama lengkap pada setiap tombol ikon. Umumkan pergantian judul dan kegagalan kepada pembaca layar satu kali. Hindari membacakan waktu yang berubah setiap detik.

Keadaan gagal memakai panel pemulihan setinggi isinya, bukan batas mini player 56–64. Di desktop aksi pemulihan disusun sebaris di dalam bar; di ponsel panelnya berada di atas tab bawah.

### Shell dan navigasi

| Komponen | Aturan |
| --- | --- |
| Item sidebar | Tinggi 48, radius 8, padding 12; indikator teal 3 unit saat aktif |
| Item rail | 48 × 48, radius 12, label aksesibel; penanda aktif terlihat |
| Tab bawah | Tinggi 56 ditambah safe area; tiga tujuan sama lebar; indikator aktif |
| Mini player | Tinggi 56–64, judul satu baris, tombol Putar/Jeda 48 |
| Bar pemutar desktop | Tinggi 72–88; info di kiri, progres dan transport di kolom kontrol, tombol antrean di kanan |
| Panel antrean | Lebar 320–360; header dengan tombol tutup; baris minimum 56 |
| Bilah geser pemutar | Hanya di layar pemutar penuh; area sentuh 48 unit dengan garis visual 4 unit; ketuk atau seret untuk seek |
| Top bar | Tinggi 56; tombol kembali 48; pencarian mengisi ruang tersisa |

## Do's and Don'ts

**Lakukan**

- Uji lebar 320, 460, 768, dan 1.200 unit dengan judul panjang, teks diperbesar, dan antrean satu lagu.
- Pastikan pencarian kedua, hasil kosong, dan gangguan jaringan tetap menyisakan akses ke pemutar aktif.
- Periksa urutan fokus di Windows serta label kontrol dengan TalkBack dan VoiceOver.
- Pertahankan pola yang sudah dikenal pengguna: sidebar di desktop, tab bawah di ponsel, dan permukaan pemutar yang selalu terlihat saat ada lagu aktif (mini player atau bar bawah).
- Uji navigasi dengan riwayat kembali, judul panjang, teks diperbesar, dan keyboard.

**Hindari**

- Menempatkan logo besar atau ilustrasi pembuka di antara pengguna dan pencarian.
- Menambah warna berbeda untuk setiap suasana atau mengambil warna tombol dari sampul album.
- Menyalin merek, ikon, warna, atau aset Spotify/YouTube Music, atau menambah tautan navigasi yang belum punya layar.
- Menyembunyikan kontrol transport penting saat antrean atau panel dibuka.
- Menampilkan kontrol unduh, koleksi permanen, lirik sinkron, atau janji pemutaran latar belakang. Antrean Voidwave hanya berlaku selama sesi berjalan.
