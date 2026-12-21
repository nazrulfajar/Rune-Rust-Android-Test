# Pengembangan Voidwave sesuai perintah owner

OpenCode menjalankan loop dalam sesi chat. Python 3.10+, Git dan gh yang sudah
login menangani checkpoint dan integrasi. Semua perintah dijalankan dari root.
Tidak ada daemon. /progress dan /agent-review hanya membaca; /audit-parity
hanya boleh menulis matriks lokal. /develop <slug> <tujuan>, /fix dan /optimize
menangani satu fitur. /rewrite membuat .scratch/roadmap.md dari rencana lokal
atau matriks paritas, lalu mengambil fitur siap sesuai dependensi. Referensi
Voidz Music a6f9cc4 di ../MyMusicPlayerGw hanya dibaca dengan git show.
Jika acuan tak tersedia, tandai bagian terkait BLOCKED. Jangan ubah repo lama.

## Acuan UI

Untuk perubahan antarmuka, termasuk saat /resume, berikan [design.md](design.md)
kepada pelaksana, penguji dan reviewer. Saat /audit-parity, pisahkan selisih
perilaku terhadap Flutter dari selisih tampilan terhadap panduan ini.

- **Spesifikasi:** di spec.md dan issue terkait, rujuk bagian panduan yang
  berlaku dan tulis kriteria penerimaan per layar, keadaan dan platform.
  Jika cakupan fitur baru bertentangan dengan panduan, catat konflik dan
  keputusan owner yang berlaku sebelum mengubah perilaku.
- **Implementasi:** gunakan kembali token dan komponen Rune bersama. Ikuti
  aturan tata letak, interaksi, aksesibilitas dan fallback platform di panduan.
- **Pengujian:** simpan bukti revisi yang diuji di .scratch/<slug>/evidence/.
  Bandingkan tangkapan layar pada lebar logis 320, 460, 768 dan 1.200 dengan
  panduan. Uji judul panjang, teks diperbesar, antrean satu lagu dan keadaan
  komponen yang terdampak. Periksa kontras, sasaran sentuh, fokus keyboard
  dan pembaca layar pada platform terkait. Catat hasil per skenario.
- **Review:** cocokkan bukti dengan bagian design.md yang dirujuk. Minta
  REWORK untuk penyimpangan; tandai BLOCKED jika bukti wajib belum tersedia.
  Ulangi pemeriksaan terdampak bila panduan berubah selama pengerjaan.

## Siklus koordinator

1. Baca AGENTS.md, git status -sb, git worktree list, gh pr list dan
   .scratch/progress.md bila ada. Satu koordinator aktif, satu branch.
   Simpan mode, batas owner, branch, base SHA, daftar penulis, PR, percobaan
   dan aksi berikutnya di progress.md setiap transisi. /resume cocokkan dengan
   Git, status issue dan PR aktual; lanjutkan tahap terakhir, termasuk CI
   setelah merge. Hentikan jika ada sesi penulis lain atau perubahan yang
   bertabrakan. Biarkan file owner di luar cakupan tetap utuh.
2. Untuk fitur baru dari main yang sinkron (git fetch origin lalu git merge
   --ff-only origin/main, pastikan SHA sama), jalankan git switch -c feat/<slug>.
   Gunakan fix/, perf/, refactor/ atau chore/ sesuai tujuan. Jalankan
   `python tools/tasks.py <slug> init "Judul pertama" "Judul kedua"` sekali.
   Isi .scratch/<slug>/spec.md dan issue/1.md sampai issue/N.md dengan
   dependensi, file, kriteria terukur, skenario gagal, tes dan anggaran.
   Jangan publikasikan .scratch, dokumen privat, token atau log mentah.
3. Gunakan `python tools/tasks.py <slug> status`. Pilih READY atau REWORK
   yang dependensinya VERIFIED. Jalankan `python tools/tasks.py <slug> begin
   <nomor> "cakupan"`. /resume melanjutkan ACTIVE tanpa begin kedua.
   Koordinator boleh mengimplementasi sendiri atau menugaskan subagent general
   (maksimal tiga penulis paralel dengan file terpisah). Jangan set model
   kecuali ditentukan owner di chat; ikuti override per peran untuk batch ini.
   Berikan spec, file milik agen dan batas peran. Integrasi, manifest, lockfile
   dan checkpoint hanya oleh koordinator. Tunggu semua penulis selesai.
4. Buat tes kontrak atau reproduksi, implementasikan perubahan terkecil,
   jalankan tes terarah dan git diff --check. Untuk Rust jalankan format,
   Clippy dan tes sesuai Native; bila toolchain lokal tidak lengkap gunakan
   CI PR untuk hasilnya sebelum verifikasi akhir. Perubahan runtime perlu
   bukti perangkat yang sesuai; build saja tidak cukup. /optimize ukur sebelum
   dan sesudah pada fixture, perangkat dan profil sama (30 sampel p95, pisahkan
   cold/warm); pertahankan hanya perbaikan tanpa regresi. Catat perintah,
   hasil, metrik dan keterbatasan di issue dan evidence/. Stage path eksplisit,
   periksa git diff --cached, commit per issue. Jangan stage file owner.
5. Push hanya branch fitur dengan git push -u origin HEAD. Buat satu PR ke
   main via gh pr create dengan ringkasan publik, tes dan risiko; gunakan ulang
   PR saat memperbaiki. Tunggu gh pr checks <PR> --watch --fail-fast dengan
   batas 65 menit. Bila checks belum terdaftar cari run untuk SHA itu.
   Catat link. Periksa log kegagalan dan perbaiki penyebabnya.
6. Wajib tugaskan sesi subagent general baru yang tidak menulis implementasi
   untuk review read-only. Berikan base dan head SHA, spec, hasil tes, AGENTS.md.
   Minta pemeriksaan seluruh diff base...head untuk kesesuaian, arsitektur,
   duplikasi, kompleksitas, jalur gagal, concurrency, privasi dan tes. Minta
   PASS atau REWORK dengan lokasi dan alasan. Tinjau setiap warning baru.
   Ulangi sesudah setiap perubahan SHA termasuk sinkronisasi main melalui
   merge origin/main. Jangan menyetujui pekerjaan sendiri. Review agen lokal
   tidak menggantikan aturan approval GitHub yang berlaku.
7. Gunakan `python tools/tasks.py <slug> <aksi> <nomor> "bukti"`.
   Aksi verify sesudah tes dan review issue lulus (untuk issue awal gunakan
   review independen per commit; ulangi review seluruh PR sebelum merge).
   retry untuk kegagalan ACTIVE atau membuka kembali VERIFIED; gunakan kode
   penyebab stabil sebagai bukti dan detail di issue. Ulangi dari langkah 3.
   Setelah 5 upaya atau 3 kegagalan sama, BLOCKED. Gunakan block jika prasyarat
   hilang, unblock hanya setelah ada bukti penyebab teratasi. Kerjakan issue
   independen lain. Hentikan batch setelah 20 kali begin, batas owner, semua
   selesai, atau tidak ada pekerjaan siap. Jangan mengulang otomatis sesudah
   berhenti. Simpan checkpoint dan laporkan hambatan.
8. Setelah semua VERIFIED dan review final PASS, simpan hasil asli reviewer
   di evidence/review.md dan ringkasan evidence/review.json di folder fitur:
   `{"pr":1,"branch":"feat/contoh","head":"SHA lengkap","base":"SHA main","authors":["ID sesi penulis"],"reviewer":"ID sesi reviewer","verdict":"PASS","evidence":"review.md"}`.
   Jalankan `python tools/integrate.py merge <slug> <PR>` (gunakan check untuk
   simulasi tanpa merge). Jika pemeriksaan gagal, diagnosis dan kembali ke
   langkah terkait. Jangan bypass pemeriksaan atau proteksi GitHub.
9. Tunggu run Native push pada merge SHA via gh run watch <run-id> --exit-status
   dengan batas 65 menit. Jalankan `python tools/integrate.py main <slug> <PR>`.
   Kembali ke main dan sinkronkan fast-forward. Jika main gagal, prioritaskan
   PR perbaikan terpisah dan catat insiden. Jika lolos tandai DONE di progress.md,
   laporkan SHA, link, cakupan dan risiko. Hanya /rewrite melanjutkan fitur
   berikutnya dalam batas batch yang sama.
