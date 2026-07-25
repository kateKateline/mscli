# mscli

`mscli` adalah pemutar musik berbasis Command Line Interface (CLI) yang ditujukan untuk memutar lagu dan menampilkan antarmuka terminal sederhana. Proyek ini masih dalam tahap pengembangan dan belum selesai, sehingga sebagian fitur belum tersedia dan beberapa fungsi dapat berubah.

## Preview saat dijalankan

![Preview mscli](assets/preview.png)

Gambar di atas merupakan tampilan prototipe saat `mscli` dijalankan di terminal.

## Fitur utama

- Pemutaran audio dari berkas musik
- Antarmuka terminal berbasis TUI
- Dukungan komponen UI terpisah untuk status, playlist, player, dan footer

## Prasyarat

Sebelum menginstal atau membangun `mscli`, pastikan sistem Anda memenuhi prasyarat berikut:

1. Rust dan Cargo terpasang.
   - Disarankan menggunakan Rust versi terbaru yang kompatibel dengan edisi `2024`.
   - Untuk instalasi, kunjungi https://www.rust-lang.org/tools/install.
2. Dependensi sistem audio.
   - `rodio` memerlukan backend audio yang sesuai di sistem Anda.
   - Pada Linux, biasanya diperlukan `alsa` atau `pulseaudio` yang terpasang.
3. Terminal yang mendukung ANSI escape code dan ukuran terminal yang memadai.

## Instalasi

1. Kloning repositori:

```bash
git clone https://github.com/kateKateline/mscli.git
cd mscli
```

2. Bangun proyek dengan Cargo:

```bash
cargo build --release
```

3. Jalankan aplikasi:

```bash
cargo run --release
```

## Penggunaan

Karena proyek ini masih dalam tahap pengembangan, operasi utama saat ini lebih fokus pada antarmuka dasar dan pemutaran musik di terminal. Perintah atau kontrol spesifik dapat berubah seiring pengembangan.

Jika aplikasi berhasil dijalankan, gunakan tombol dan perintah yang tersedia di dalam antarmuka untuk memilih lagu dan mengendalikan pemutaran.

## Struktur proyek

- `Cargo.toml` - konfigurasi paket Rust dan dependensi
- `src/main.rs` - titik masuk aplikasi
- `src/app.rs` - logika aplikasi utama dan pengelolaan state
- `src/event.rs` - definisi event dan penanganan input
- `src/music.rs` - model musik dan logika audio
- `src/tui.rs` - integrasi antarmuka terminal
- `src/ui/` - komponen antarmuka pengguna
- `src/components/` - komponen UI reusable seperti tombol, progress bar, dan album cover

## Status proyek

`mscli` saat ini merupakan prototipe awal. Fitur dasar pemutaran musik dan antarmuka terminal sudah mulai dibangun, tetapi aplikasi belum mencapai kondisi final.

Beberapa hal yang masih perlu diselesaikan antara lain:

- dukungan format audio tambahan
- manajemen playlist yang lebih lengkap
- pemutaran yang lebih stabil
- dokumentasi perintah dan kontrol aplikasi

## Kontribusi

Kontribusi diterima dengan baik. Jika Anda ingin membantu pengembangan, silakan ajukan pull request atau laporkan isu pada repositori.
