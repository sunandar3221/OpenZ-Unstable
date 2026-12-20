# Changelog — OpenZ-Unstable

Catatan perjalanan perubahan **OpenZ-Unstable** dari awal dibuat sampai kondisi terbaru, ditulis dengan bahasa sederhana agar mudah dipahami.

> **Pengingat:** Versi ini adalah **eksperimen pribadi** (`sunandar3221`), bukan untuk pemakaian harian. Untuk penggunaan normal, **wajib pakai versi OpenZ Standar**.

---

## 2026-12-20

### Tahap 5 — Optimasi UI agar Lebih Halus & Responsif (`1e4a1b6` – `730850e`)
- Mengatasi bug tampilan yang terasa agak lag dan kurang responsif saat digulir (scroll) maupun ditarik (pull-to-refresh).
- Memindahkan pembacaan posisi scroll ke dalam komponen scrollbar (`ListFastScrollbar` dan `GridFastScrollbar`) supaya layar utama tidak ikut digambar ulang setiap kali layar digeser sedikit.
- Membungkus animasi bar info penyimpanan saat pull-to-refresh dengan `derivedStateOf` agar gestur tarikan lebih ringan.
- Menyimpan hasil perhitungan teks ukuran, tanggal, ekstensi file, dan permintaan gambar thumbnail supaya tidak dihitung ulang terus-menerus.
- Mengurangi beban pembaruan daftar folder di belakang layar (batch count folder diperbesar, dan tidak lagi mengecek enkripsi file `.rar`/`.r00`).
- Memperbaiki import `derivedStateOf` yang terlewat di `OpenZApp.kt` (`730850e`).

### Tahap 4 — Pemisahan Package Name & Peringatan Keras (`58dffd1`)
- Mengubah package name aplikasi dari `org.openz` menjadi **`org.openz.unstable`** (varian debug: `org.openz.unstable.debug`).
- Mengubah nama aplikasi di layar utama menjadi **`OpenZ Unstable`** (di semua bahasa: EN, ID, ES, JA, KO) supaya bisa dipasang berdampingan dengan OpenZ Standar tanpa saling menimpa.
- Menambahkan peringatan keras di [README.md](README.md) bahwa versi Unstable dilarang keras untuk pemakaian umum dan wajib memakai versi Standar.

### Tahap 3 — Pindah ke Engine 100% Pure-Rust ala OpenZ-KISS (`a65aaa1`)
- Memperbaiki error crash saat membuka arsip (`UnsatisfiedLinkError: _ZTISt12length_error` dan `NoClassDefFoundError: RustArchiveEngine`).
- Penyebabnya adalah library `unrar` yang membawa kode C++ dan bermasalah di Android.
- Menghapus `unrar` dan file `build.rs` shim kosong, lalu menggantinya dengan pendekatan **100% pure-Rust** seperti di `OpenZ-KISS`:
  - Tetap mendukung penuh **ZIP, 7Z, TAR, TAR.GZ, TAR.BZ2, TAR.XZ, GZ, BZ2, XZ**, dan enkripsi **AES-256**.
  - Menambahkan `panic = "abort"` agar library native lebih kecil dan bersih.
  - Deteksi header magic `RAR5` tetap dipertahankan dalam pure-Rust (buka/ekstrak RAR tidak didukung oleh engine pure-Rust).
- Menambahkan pengecekan otomatis `readelf` di GitHub Actions untuk memastikan keempat arsitektur Android (`arm64-v8a`, `armeabi-v7a`, `x86_64`, `x86`) tidak membawa ketergantungan C++ (`libc++`/`libstdc++`) ataupun simbol `_Z*` yang hilang.

### Tahap 2 — Eksperimen #1: Migrasi Engine Arsip ke Rust (`ad4e533` – `845a3d5`)
- Mulai memindahkan mesin pengolah arsip dari Kotlin ke **native Rust** lewat JNI (`libopenz_engine.so`), sementara tampilan UI tetap memakai Kotlin/Jetpack Compose (`ad4e533`).
- Menyiapkan build dan kompilasi otomatis di **GitHub Actions** untuk 4 arsitektur Android (`arm64-v8a`, `armeabi-v7a`, `x86_64`, `x86`).
- Serangkaian perbaikan awal agar build Android berjalan lancar:
  - Perbaikan instalasi `cargo-ndk` di workflow (`3a4a6c8`).
  - Penyesuaian API `sevenz-rust2` dan lifetime `zip::FileOptions` (`2ef6a7a`).
  - Penyesuaian direktori kerja `cargo ndk`, `--platform 26`, dan `ANDROID_NDK_ROOT` (`c830b89`, `e9309cb`).
  - Shim `libpthread.a` sementara untuk linker Android NDK (`8aa5be8`, kemudian dihapus di Tahap 3).
  - Menambahkan konstruktor `String` pada exception password agar bisa dilempar dari Rust/JNI (`845a3d5`).

### Tahap 1 — Awal Lahirnya OpenZ-Unstable (`10384ea` – `e7a5586`)
- Commit pertama (`10384ea`): lahirnya repositori **OpenZ-Unstable** sebagai laboratorium eksperimen pribadi `sunandar3221`.
- Menambahkan penjelasan tujuan dan peringatan awal di [INTRODUCTION.md](INTRODUCTION.md) (`8ceb83d`).
- Memperbarui lisensi proyek **GPL-3.0** di [LICENSE](LICENSE) (`52f8846`).
- Membuat file awal [README.md](README.md) (`e7a5586`).
