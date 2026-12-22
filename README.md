# App Mull Kalkulator

Aplikasi kalkulator desktop yang dibuat dengan Rust dan `gpui-kit`. Antarmukanya mendukung perhitungan dasar dan ilmiah, memori, serta riwayat perhitungan.

## Fitur

- Operasi dasar: penjumlahan, pengurangan, perkalian, pembagian, dan pangkat.
- Fungsi ilmiah: akar kuadrat, kuadrat, kebalikan, sinus, kosinus, tangen, logaritma basis 10, logaritma natural, dan faktorial.
- Mode sudut `DEG` dan `RAD`, serta konstanta `π` dan `e`.
- Fungsi memori `MC`, `MR`, `M+`, dan `M−`.
- Riwayat hingga 30 perhitungan; hasil sebelumnya dapat dimuat kembali.
- Tata letak responsif, pilihan tema terang/gelap, dan dukungan input keyboard.
- Penanganan kesalahan seperti pembagian dengan nol dan hasil yang tidak valid.

## Persyaratan

- Rust dan Cargo (toolchain stabil dengan dukungan edition 2024).
- Dependensi sistem yang dibutuhkan oleh `gpui-kit` untuk membangun aplikasi desktop pada sistem operasi Anda.

## Menjalankan aplikasi

Klon repositori, masuk ke direktori proyek, lalu jalankan:

```sh
cargo run
```

Cargo akan mengunduh dependensi yang tercantum di `Cargo.toml` dan membangun aplikasi pada pemakaian pertama.

Untuk membuat build rilis:

```sh
cargo build --release
```

## Kontrol keyboard

Saat jendela kalkulator aktif, input berikut tersedia:

| Tombol | Aksi |
| --- | --- |
| `0`–`9` | Masukkan angka |
| `.` atau `,` | Masukkan pemisah desimal |
| `+`, `-`, `*` atau `x`, `/` | Operasi dasar |
| `^` | Pangkat |
| `%` | Persen |
| `Enter` atau `=` | Hitung |
| `Backspace` | Hapus karakter terakhir |
| `Delete` | Hapus input saat ini (`CE`) |
| `Escape` | Hapus perhitungan aktif (`C`) |

Fungsi ilmiah, memori, riwayat, dan pengaturan tampilan dapat diakses melalui tombol pada antarmuka.

## Menjalankan pengujian

Logika kalkulator memiliki unit test. Jalankan dengan:

```sh
cargo test
```

## Struktur proyek

```text
.
├── src/
│   ├── calculator.rs  # Logika dan unit test kalkulator
│   └── main.rs        # Antarmuka desktop dan pemetaan input
├── Cargo.toml         # Metadata proyek dan dependensi
└── Cargo.lock         # Versi dependensi yang dikunci
```

## Dependensi utama

- [`gpui-kit`](https://crates.io/crates/gpui-kit) untuk komponen UI dan runtime aplikasi.
