# Membaca desain Voidwave

[Voidwave-Apple.figcraft](docs/design/Voidwave-Apple.figcraft) adalah satu-satunya
acuan desain antarmuka Voidwave. Buka berkas di FigCraft untuk memeriksa
tata letak, teks antarmuka, aset, komponen, gaya, keadaan, dan interaksi.

## Menemukan tampilan

| Yang dicari | Halaman di FigCraft | Cara memeriksa |
| --- | --- | --- |
| Layar dan alur | `01   /   Mobile + Desktop` | Mulai dari alur `Mobile` atau `Desktop`. Ikuti tautan prototipe hingga keadaan yang diuji, termasuk menu dan overlay. |
| Variasi ukuran dan keadaan | `02   /   Lebar adaptif` | Periksa dimensi frame dan contoh seperti teks besar, hasil kosong, atau koneksi terputus. |
| Komponen dan gaya | `03   /   Komponen` | Dari instance di layar, buka komponen utama. Periksa varian, properti, gaya, variabel, dan penyesuaian pada instance. |

Untuk Pustaka, mulai dari `Pustaka · Mobile` atau `Pustaka · Desktop`.
Di Desktop, frame `5412` membuka Pustaka. Pilih **Lagu di Perangkat**
untuk membuka frame `2189` yang memuat file audio lokal.

## Memeriksa beberapa keadaan dalam satu frame

Jalankan prototipe atau periksa mode variabel berikut di FigCraft:

- `Pemutaran`: gunakan Putar dan Jeda pada layar yang sama.
- `Lagu di pemutar mini`: gunakan Sebelumnya dan Berikutnya di Mobile.
- `Kategori pencarian`: di Cari, pilih Semua, Lagu, Album, Playlist, Artis,
  atau Pengguna. Periksa hasil di Mobile, Desktop, dan Desktop dengan
  antrean terbuka. Kueri tetap sama saat berpindah kategori.
- `Hasil suasana`: pilih suasana di Beranda lalu periksa kueri dan hasil di Cari.
- `Menu koleksi`: buka **•••** dari Album dan Playlist di Mobile. Periksa
  tindakan yang muncul sesuai halaman pembuka.

Catat mode dan jalur interaksi bersama ID frame saat membuat bukti.

## Memeriksa perubahan

Ikuti [pemeriksaan UI](WORKFLOW.md#acuan-ui) saat merencanakan, menguji,
atau meninjau perubahan. PNG, tangkapan aplikasi, dan hasil tes visual hanya
mendokumentasikan revisi tertentu. Jika petunjuk ini tertinggal, ikuti
berkas FigCraft dan perbarui petunjuknya.
