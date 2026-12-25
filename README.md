# Voidwave

[![Native](https://github.com/nazrulfajar/Rune-Rust-Android-Test/actions/workflows/native.yml/badge.svg)](https://github.com/nazrulfajar/Rune-Rust-Android-Test/actions/workflows/native.yml)

Pemutar musik eksperimental berbasis Rust dan [Rune](https://github.com/anomalyco/rune).
Terinspirasi oleh [Voidz Music](https://github.com/nazrulfajar/Voidz-Music).
Satu antarmuka berbahasa Indonesia dan satu modul pemutaran dipakai di ketiga platform.

## Desain antarmuka

[Voidwave-Apple.figcraft](docs/design/Voidwave-Apple.figcraft) adalah satu-satunya
acuan desain untuk Android, iOS, dan Windows. Buka berkas di FigCraft lalu
pilih alur **Mobile** atau **Desktop**. Lihat [cara menemukan frame](design.md)
untuk memeriksa Pustaka, variasi lebar layar, dan komponen.

Prototipe menunjukkan desain target. Bagian berikut menjelaskan fitur yang
tersedia di aplikasi. Pratinjau PNG dan render CI dapat berbeda dari desain
terbaru.

## Cara memakai

- **Buka file** memilih MP3, M4A, atau WAV. Dukungan codec mengikuti sistem. Untuk dokumen tanpa path, aplikasi membaca hingga 64 MiB ke memori.
- **Cari** menerima judul, artis, atau URL audio HTTPS langsung. Empat pilihan suasana menjalankan pencarian. Pencarian mengirim kueri ke YouTube Music.
- Pilih hasil untuk membentuk antrean. Putar, jeda, maju/mundur 10 detik, dan pindah lagu dari panel bawah. Jika lagu selesai, antrean berlanjut otomatis.
- **Buka di YouTube Music** membuka halaman resmi bila audio tidak tersedia. Aplikasi ini tidak terafiliasi dengan Google atau YouTube.

Integrasi YouTube Music memakai endpoint tidak resmi tanpa akun. Hanya stream MP4 audio dengan URL langsung dan dukungan HTTP Range yang bisa dibaca. Layanan dapat meminta login, membatasi jaringan atau wilayah, atau mengubah format respons. Gunakan konten yang boleh Anda putar dan patuhi ketentuan layanan. Tidak ada server perantara. URL audio yang Anda masukkan diakses langsung oleh perangkat.

Belum ada koleksi persisten, cache offline, lirik sinkron, atau layanan pemutaran latar belakang. Antrean hilang saat keluar.

## Build dan distribusi

[GitHub Actions](https://github.com/nazrulfajar/Rune-Rust-Android-Test/actions/workflows/native.yml) menjalankan build untuk setiap push ke `main`, pull request, dan tag `v*`. Buka run yang berhasil dan unduh **Artifacts**:

| Artefak | Isi | Catatan |
| --- | --- | --- |
| `Voidwave-android` | `Voidwave-arm64.apk` | Android 8+ arm64, ditandatangani dengan debug key runner. Instalasi dari run lain mungkin harus dihapus dulu. |
| `Voidwave-ios` | `Voidwave-unsigned.ipa` | iOS arm64. Perlu sertifikat dan provisioning profile Apple sebelum instalasi. |
| `Voidwave-windows` | `Voidwave.exe` | Windows x64, membutuhkan Media Foundation. Belum ditandatangani Authenticode. |
| `Preview` | `preview.png` | Render headless antarmuka Rune. |

Windows menjalankan pengujian Rust; Android memeriksa tanda tangan APK; macOS memeriksa arsip IPA. Pengujian jaringan YouTube dijalankan terpisah pada **Run workflow** manual. Tag `v*` menerbitkan ketiga berkas sebagai GitHub prerelease setelah seluruh build berhasil. Distribusi toko aplikasi belum dikonfigurasi.

## Struktur

- `src/lib.rs`: composition root - deklarasi modul, `start()`, dan `android_main!`.
- `src/state.rs`: state aplikasi, transisi pencarian dan pemutaran lewat domain `Playback`, serta polling.
- `src/ui/`: shell Rune (`mod.rs`), token tema, navigasi, layar, dan permukaan pemutar.
- `crates/core/src/queue.rs`: model antrean murni (urutan, posisi aktif, batas 500).
- `crates/core/src/job.rs`: pekerjaan latar (channel, worker, pengambilan hasil).
- `crates/core/src/playback.rs`: domain putar murni (status enum, generation, seek, mode ulangan, gerbang riwayat).
- `crates/core/src/history.rs`: log riwayat dengar murni (append-only, batas 10.000).
- `crates/sources/src/lib.rs`: pencarian, pemilihan stream, serta pembacaan data audio per blok 256 KiB.
- `crates/storage/src/lib.rs`: snapshot sesi JSON versi 1 (antrean, posisi, mode ulangan, riwayat).
- `src/windows.rs`: backend audio Rodio untuk Windows.
- `src/emulator.rs`: pengamat probe WAV untuk smoke test emulator Android di CI.
- `src/main.rs`: titik masuk desktop dan iOS. Android memakai `rune::android_main!` dan `AndroidManifest.xml`.
- `.github/workflows/native.yml`: build, verifikasi, dan publikasi. Jika memperbarui Rune, samakan revisi pada `Cargo.toml` dan checkout host native di workflow, kemudian perbarui `Cargo.lock`.