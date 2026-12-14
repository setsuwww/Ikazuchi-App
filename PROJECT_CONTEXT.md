# Ikazuchi Desktop --- Project Context

> Dokumen pegangan proyek untuk melanjutkan pekerjaan lintas chat.
> **Aturan utama:** jadikan repository sebagai sumber kebenaran untuk
> kondisi file terkini. Jangan menganggap usulan kode atau struktur yang
> belum dikonfirmasi sudah diterapkan.

## 1. Identitas Proyek

-   **Nama:** Ikazuchi Desktop
-   **Jenis:** aplikasi desktop untuk membaca, mengoptimalkan, dan
    mengelola file source code secara lokal.
-   **Platform:** Tauri 2.
-   **Frontend:** Vue 3, Vite, Tailwind CSS 4, `lucide-vue-next`.
-   **Backend:** Rust.
-   **Lingkungan pengembangan yang diketahui:** macOS.
-   **Path proyek yang pernah digunakan:**
    `/Users/pengkoralakatir/Project/ikazuchi-desktop`.
-   **Menjalankan aplikasi:** `npm run tauri dev`.

## 2. Prinsip Pengembangan

1.  Utamakan penyelesaian fitur dan kestabilan aplikasi, bukan abstraksi
    atau arsitektur berlebihan.
2.  Jangan membuat halaman, folder, service, composable, atau komponen
    baru jika file yang ada masih bisa menangani tanggung jawab
    tersebut.
3.  Jangan mengganti nama, memindahkan, atau menghapus file tanpa
    memeriksa seluruh import, route, dan pemakaiannya.
4.  Pertahankan UI yang sudah ada. Preferensi desain: bersih,
    profesional, ringan, border halus, warna netral dengan aksen violet
    secukupnya.
5.  Hindari gradient berlebihan, glow, shadow berat, hover-scale, dan
    sudut terlalu membulat.
6.  Berikan instruksi dengan path file yang tepat dan perubahan yang
    konkret.
7.  Jangan mengklaim kode sudah diuji jika belum menjalankan perintah
    pengujian.
8.  Jangan meminta user mengirim ulang file yang sudah tersedia dalam
    konteks. Jika konteks tidak cukup, minta hanya artefak yang
    benar-benar diperlukan.
9.  Sebelum menambah file, jelaskan fungsi dan alasan file tersebut
    belum bisa ditangani oleh file yang ada.
10. Catat keputusan arsitektur dan status pekerjaan di dokumen ini
    setiap kali ada tahap penting yang selesai.

## 3. Modul Minify & Optimizer --- Keputusan Arsitektur

**Minify dan Optimizer adalah satu fitur/modul, bukan dua halaman
terpisah.**

-   Nama tampilan: **Minify & Optimizer**.
-   Halaman utama yang dipertahankan: `src/views/OptimizerPage.vue`.
-   Route utama: `/optimizer`.
-   Route `/minify` dan halaman `MinifyPage.vue` merupakan duplikasi
    dari pemisahan yang pernah diusulkan sebelumnya; keduanya harus
    dihapus setelah integrasi selesai dan referensinya sudah diperiksa.
-   Fitur single-file lama wajib dipertahankan.
-   Fitur batch yang sudah dibuat harus diintegrasikan ke halaman
    Optimizer lama.
-   Jangan membuat halaman Minify kedua.

### Perilaku yang diharapkan

-   Memilih satu file: queue berisi satu file dan proses optimasi
    berjalan.
-   Memilih beberapa file: semua file masuk ke queue dan diproses
    sebagai batch.
-   Memilih folder: folder dipindai secara rekursif, lalu file yang
    didukung masuk ke queue.
-   Pengaturan ukuran maksimum dan output tersedia di halaman yang sama.
-   Tampilkan progress, hasil sukses/gagal/dibatalkan, ringkasan, serta
    daftar hasil.
-   Pertahankan preview dan perbandingan ukuran dari fitur single-file
    lama.
-   Mode output batch yang sudah dirancang: `directory`,
    `preserve_structure`, dan `overwrite_source` (pastikan nilai
    serialisasi aktual di Rust/JS sebelum mengubah kontrak).
-   Overwrite source harus meminta konfirmasi eksplisit.

### Komponen lama Optimizer yang diketahui

`OptimizerPage.vue` yang pernah dikirim user menggunakan:

-   `PageHeader.vue`
-   `FilePickerCard.vue`
-   `NoticeAlert.vue`
-   `ResultMetric.vue`
-   `SizeComparison.vue`
-   `OutputPreview.vue`
-   `EnginePanel.vue`
-   `ProcessingPanel.vue`
-   `TipCard.vue`

Fitur lama memiliki state dan alur untuk memilih satu file, memanggil
`getSettings()`, menjalankan `optimizeLocalFile()`, menampilkan hasil,
dan reset.

### Komponen batch yang diketahui pernah dibuat

Di `src/components/minify/`:

-   `MinifyHeader.vue`
-   `FileSourceSelector.vue`
-   `FileQueue.vue`
-   `MinifySettings.vue`
-   `OutputSettings.vue`
-   `ProcessingProgress.vue`
-   `MinifySummary.vue`
-   `FileResultList.vue`

Komponen-komponen tersebut perlu dikonsolidasikan ke
`src/components/optimizer/` bila memang masih digunakan. Hindari
duplikasi fungsi, khususnya antara `FilePickerCard.vue` dan
`FileSourceSelector.vue`, serta antara `ProcessingPanel.vue` dan
`ProcessingProgress.vue`.

### Service dan konfigurasi batch yang diketahui

Pernah dibuat di `src/lib/minify/`:

-   `constants.js`
-   `formatter.js`
-   `service.js`

`service.js` menggunakan event listener Tauri, wrapper
`scanLocalFolder`, `startBatchOptimization`, dan
`cancelBatchOptimization`. Listener memfilter event berdasarkan
`batchId` dan dibersihkan dengan `unlisten()`.

Rencana konsolidasi: pindahkan tanggung jawab yang masih diperlukan ke
`src/lib/optimizer/`. Ini rencana integrasi, bukan bukti bahwa
pemindahan sudah dilakukan.

### Wrapper Tauri yang pernah dikirim

`src/lib/tauri/commands.js` berisi wrapper untuk:

-   `getAppInfo()`
-   `optimizeLocalFile(path, maxSizeMb)`
-   `scanLocalFolder(path)`
-   `startBatchOptimization(options)`
-   `cancelBatchOptimization(batchId)`

Pertahankan kontrak command yang benar-benar terdaftar di Rust. Jangan
mengubah nama argumen atau bentuk payload hanya berdasarkan asumsi.

### Hal yang perlu diperhatikan saat integrasi

-   `FileSourceSelector.vue` mengirim `{ paths, sourceRoot }`.
-   Jika user memilih beberapa folder secara terpisah, satu `sourceRoot`
    saja tidak cukup untuk mewakili semua root. Tentukan perilaku yang
    aman untuk `preserve_structure`; jangan diam-diam menganggap seluruh
    file berasal dari root terakhir.
-   Bentuk payload event progress harus dicocokkan dengan implementasi
    Rust aktual sebelum menyesuaikan komponen progress.
-   Hasil batch Rust yang pernah tercatat memiliki field camelCase
    setelah serialisasi: `totalFiles`, `succeeded`, `failed`,
    `cancelled`, `results`. Setiap hasil file mencakup `sourcePath`,
    `outputPath`, `status`, `format`, `originalSize`, `optimizedSize`,
    `savedBytes`, `savedPercentage`, dan `error`. Verifikasi dengan
    struct aktual bila ada perubahan.
-   Warning `dead_code` pada wrapper helper pernah muncul; bukan
    kegagalan build. Jangan menghapus fungsi sebelum memeriksa
    pemakaiannya.

## 4. Backend Rust --- Status yang Pernah Dicapai

Struktur backend yang pernah dilaporkan:

``` text
src-tauri/src/
├── commands/
│   ├── mod.rs
│   ├── files.rs
│   ├── optimizer.rs
│   └── system.rs
├── engine/
│   ├── mod.rs
│   ├── batch_optimizer.rs
│   ├── error.rs
│   ├── file_reader.rs
│   ├── file_writer.rs
│   ├── folder_scanner.rs
│   ├── optimizer/
│   │   ├── mod.rs
│   │   ├── html.rs
│   │   ├── css.rs
│   │   ├── javascript.rs
│   │   ├── json.rs
│   │   ├── vue.rs
│   │   ├── astro.rs
│   │   ├── svelte.rs
│   │   └── result.rs
│   └── validation.rs
├── lib.rs
└── main.rs
```

Kemampuan format yang pernah dilaporkan: HTML, CSS, JavaScript, JSON,
Vue, Astro, dan Svelte. Dukungan TypeScript pernah ditampilkan pada UI
pemilih file, tetapi status implementasi optimizernya perlu
diverifikasi; jangan menjanjikan dukungan sebelum memeriksa backend.

Command Tauri yang pernah dilaporkan terdaftar:

-   `get_app_info`
-   `read_local_text_file`
-   `write_local_text_file`
-   `optimize_local_file`
-   `scan_local_folder`
-   `start_batch_optimization`
-   `cancel_batch_optimization`

Status pengujian yang pernah dilaporkan: **52 test lulus, 0 gagal**
setelah perbaikan test path macOS (`canonicalize`). Ini adalah hasil
historis; jalankan ulang test untuk memastikan kondisi repository saat
ini.

## 5. Router

Router yang pernah dikirim user menggunakan `createRouter` dan
`createWebHashHistory`.

Route Optimizer:

``` js
{
  path: "/optimizer",
  name: "optimizer",
  component: () => import("../views/OptimizerPage.vue"),
  meta: { title: "Optimizer" },
}
```

Route Minify duplikat yang pernah ada:

``` js
{
  path: "/minify",
  name: "minify",
  component: () => import("../views/MinifyPage.vue"),
  meta: { title: "Minify" },
}
```

Target: pertahankan `/optimizer`, ubah judul menjadi
`Minify & Optimizer` bila sesuai dengan konvensi UI, dan hapus `/minify`
setelah semua navigasi dan referensinya diperiksa.

## 6. Rencana Integrasi Minify & Optimizer

Kerjakan berurutan:

1.  Periksa kondisi aktual `OptimizerPage.vue`, komponen Optimizer,
    komponen Minify, service, constants, command Rust, dan router.
2.  Gabungkan UI batch ke `OptimizerPage.vue` tanpa menghilangkan alur
    single-file.
3.  Konsolidasikan komponen yang benar-benar dipakai ke
    `components/optimizer/`.
4.  Konsolidasikan service/config yang diperlukan ke `lib/optimizer/`.
5.  Pastikan pemilihan satu file, banyak file, dan folder bekerja.
6.  Cocokkan event progress dan cancellation dengan payload Rust aktual.
7.  Pastikan semua mode output bekerja dan aman.
8.  Jalankan `cargo fmt`, `cargo check`, test Rust, dan
    pemeriksaan/build frontend yang tersedia.
9.  Cari seluruh referensi `MinifyPage`, `/minify`, `components/minify`,
    dan `lib/minify`.
10. Hapus hanya file duplikat/tidak terpakai setelah verifikasi.
11. Perbarui dokumen ini dengan hasil aktual dan langkah berikutnya.

## 7. Cara Melanjutkan di Chat Baru

Mulai dengan membaca `PROJECT_CONTEXT.md` dan repository saat ini.

Instruksi untuk asisten:

-   Jangan meminta user mengulang seluruh riwayat atau mengirim ulang
    semua file.
-   Gunakan dokumen ini sebagai konteks awal, lalu verifikasi file
    aktual yang relevan.
-   Fokus pada satu tahap pekerjaan sampai selesai.
-   Jangan memperluas scope tanpa alasan teknis yang jelas.
-   Jangan membuat halaman Minify kedua.
-   Jangan menghapus fitur lama.
-   Berikan perubahan konkret, path lengkap, dan perintah verifikasi.
-   Setelah tahap selesai, tulis ringkasan perubahan, hasil test yang
    benar-benar dijalankan, file yang dihapus/dipindahkan, dan next step
    untuk memperbarui dokumen ini.

## 8. Catatan Status

Dokumen ini disusun dari konteks percakapan dan kode yang pernah
dibagikan. **Struktur folder lengkap dan status seluruh file belum
diverifikasi terhadap repository pada saat dokumen dibuat.** Gunakan
`git status`, tree/listing proyek, dan pencarian referensi sebelum
melakukan pemindahan atau penghapusan.

### Pekerjaan yang sedang dituju

**Konsolidasi Minify & Optimizer menjadi satu halaman
`OptimizerPage.vue`, mempertahankan fitur single-file dan batch, lalu
membersihkan duplikasi dengan aman.**
