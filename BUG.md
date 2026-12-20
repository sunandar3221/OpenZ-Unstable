# Daftar Bug & Cara Memperbaikinya (Non-Rust)

Dokumen ini merangkum seluruh bug **non-Rust** yang ditemukan dan diperbaiki di `OpenZ-Unstable` (UI, SAF, task management, dan cache) lengkap dengan penyebab dan langkah perbaikannya agar mudah diterapkan ke versi **OpenZ Stable**.

---

## Bug #1 — UI Lag & Kurang Responsif saat Scroll dan Pull-to-Refresh

- **File terkait:**
  - `app/src/main/java/org/openz/ui/FastScrollbar.kt`
  - `app/src/main/java/org/openz/ui/OpenZApp.kt`
  - `app/src/main/java/org/openz/ui/FileIcons.kt`
  - `app/src/main/java/org/openz/ui/BrowserViewModel.kt`
  - `app/src/main/java/org/openz/core/archive/ArchiveService.kt`

- **Penyebab:**
  1. `OpenZApp.kt` membaca `listState.layoutInfo`, `firstVisibleItemIndex`, `firstVisibleItemScrollOffset`, dan `isScrollInProgress` (serta `gridState`) langsung di dalam body composable utama. Akibatnya seluruh layar ikut di-recompose di setiap piksel scroll.
  2. `FastScrollbar` me-restart `LaunchedEffect` setiap piksel scroll dan mengalokasikan list baru lewat `.map { it.size }.average()`.
  3. Kondisi `pullState.distanceFraction > 0.15f` dibaca langsung di `OpenZApp()` tanpa `derivedStateOf`.
  4. `EntryRow` / `EntryGridItem` membuat 3 closure baru per item, menghitung `FileOps.shortDate(...)` dan `leftMeta(...)` tanpa `remember`.
  5. `FileIcons.kt` membangun ulang `ImageRequest.Builder` dan `setOf("xapk", "apks", "apkm")` di setiap recomposition.
  6. `BrowserUiState.selection` selalu memfilter seluruh `entries` walau `selected` kosong, dan `LazyVerticalGrid` belum memiliki `contentType = { it.kind }`.
  7. `BrowserViewModel` terlalu sering memanggil `_ui.update` saat menghitung `missingDirCounts` (setiap 25 folder) dan `probeArchives` (setiap 10 arsip).

- **Cara Fix:**
  1. Buat wrapper `ListFastScrollbar(listState, entries, hasParent)` dan `GridFastScrollbar(gridState, entries, hasParent)` di `FastScrollbar.kt` yang membungkus pembacaan scroll state dengan `derivedStateOf` dan menghitung rata-rata tinggi item dengan loop biasa (tanpa `.map { }.average()`).
  2. Key `LaunchedEffect` untuk auto-hide scrollbar hanya pada `(isDragging, isScrollInProgress)`.
  3. Bungkus kondisi tampil `StorageInfoStrip` dengan `derivedStateOf`:
     ```kotlin
     val showStorageStrip by remember(inMultiSelect, searching, state.inArchive, userRefreshing) {
         derivedStateOf {
             !inMultiSelect && !searching && !state.inArchive &&
                 (pullState.distanceFraction > 0.15f || userRefreshing)
         }
     }
     ```
  4. Tambahkan `contentType = { it.kind }` pada `gridItems(...)` di `LazyVerticalGrid`.
  5. Ubah `EntryRow` / `EntryGridItem` agar menerima `(FsEntry) -> Unit` langsung, dan memoize `metaText` & `dateText` dengan `remember(...)`.
  6. Di `FileIcons.kt`, pindahkan `SPLIT_APK_EXTS = setOf("xapk", "apks", "apkm")` ke top-level dan bungkus `ext` serta `ImageRequest` dengan `remember(...)`.
  7. Di `BrowserViewModel.kt`, cek `if (selected.isEmpty()) emptyList()` di `BrowserUiState.selection`, serta perbesar batch flush `missingDirCounts` (25 → 60) dan `probeArchives` (10 → 25).

---

## Bug #2 — Install APK & Buka/Ekstrak Arsip Besar di Folder SAF Minta Shizuku

- **File terkait:**
  - `app/src/main/java/org/openz/core/fs/SafStore.kt`
  - `app/src/main/java/org/openz/ui/BrowserViewModel.kt`
  - `app/src/main/java/org/openz/ui/OpenZApp.kt`

- **Penyebab:**
  Di dalam folder SAF, `entry.path` berupa URI `content://...`, bukan path filesystem. Method `installPackage`, `openArchive`, `openWithChooser`, `extractEntryHere`, dan `extractEntryToSubfolder` sebelumnya memanggil `entry.toFile()` → `canRead()` selalu `false` → jatuh ke `ShizukuShell.localCopy` → muncul pesan *"Cannot read ... — grant Shizuku access"*. Selain itu `SafStore.copyToCache` memakai buffer kecil (default 8 KB) tanpa progress maupun cancel.

- **Cara Fix:**
  1. Tingkatkan `SafStore.copyToCache(...)` agar memakai buffer **128 KB** (`FileOps.DEFAULT_BUFFER`), mendukung callback `onBytes: ((Long) -> Unit)? = null`, dan `cancelled: AtomicBoolean? = null`. Jika dibatalkan atau gagal, hapus file sementara dan return `null`.
  2. Tambahkan helper di `BrowserViewModel.kt`:
     ```kotlin
     private fun isSafEntry(entry: FsEntry): Boolean = entry.path.startsWith("content://")
     ```
     serta `copySafEntryToCache(entry: FsEntry, task: Task): File?` yang melaporkan persentase progres saat `entry.size > 0`.
  3. Di `installPackage(entry)`: jika `isSafEntry(entry)`, copy dulu ke cache lewat `copySafEntryToCache`:
     - `.apk` → share lewat `FileProvider` dan buka Package Installer.
     - `.xapk`/`.apks`/`.apkm` → jalankan `installSplitBundle(cached)`.
  4. Di `openArchive(entry)` dan `click(entry)`: tangani file SAF lewat `copySafEntryToCache` (tanpa Shizuku).
  5. Di `OpenZApp.kt`, ganti `vm.openWithChooser(entry.toFile())` menjadi `vm.openWithEntry(entry)` yang menyalin file SAF ke cache terlebih dahulu.
  6. Di `extractEntryHere(entry)` dan `extractEntryToSubfolder(entry)`: jika SAF, ekstrak ke folder sementara `cacheDir/saf-extract/...` lalu salin balik hasilnya ke folder SAF tujuan memakai `SafStore.copyLocalToSaf(...)`.

---

## Bug #3 — Error `"Another operation is running"` saat Membuka Arsip di Folder SAF

- **File terkait:**
  - `app/src/main/java/org/openz/ui/BrowserViewModel.kt`

- **Penyebab:**
  `click(entry)` dan `openArchive(entry)` pada jalur SAF memanggil `startTask { ... }` untuk menyalin file SAF ke cache, lalu di dalamnya memanggil `openArchiveInternal(...)` / `dispatchFile(...)` yang kembali memanggil `startTask(...)` saat `currentTask != null`.

- **Cara Fix:**
  Pindahkan isi `openArchiveInternal(...)` ke fungsi suspend:
  ```kotlin
  private suspend fun openArchiveInTask(
      task: Task,
      displayName: String,
      file: File,
      format: ArchiveFormat,
      password: String?,
      sourceDir: File?
  )
  ```
  - `openArchiveInternal(...)` cukup membungkus `openArchiveInTask(...)` di dalam `startTask`.
  - Di jalur SAF pada `openArchive(entry)` dan `click(entry)`, panggil `openArchiveInTask(...)` langsung di dalam `startTask` yang sudah aktif (tidak ada nested `startTask`).

---

## Bug #4 — Top Bar di Folder SAF Tidak Menampilkan Nama Folder Aktif

- **File terkait:**
  - `app/src/main/java/org/openz/ui/OpenZApp.kt` (`BrowserTopBar`)

- **Penyebab:**
  `BrowserTopBar` hanya mengecek `if (state.inArchive) ... else ...` dan belum mengecek `state.inSaf`, sehingga tetap menampilkan path folder lokal lama (`state.dir`).

- **Cara Fix:**
  Ubah `title` dan `subtitle` menjadi `when`:
  ```kotlin
  val title = when {
      state.inArchive -> state.archive?.name ?: "Archive"
      state.inSaf -> state.safStack.lastOrNull()?.first ?: "SAF"
      else -> dirFile.name.ifEmpty { "/" }
  }
  val subtitle = when {
      state.inArchive -> state.archive?.innerPath?.ifEmpty { "/" } ?: "/"
      state.inSaf -> {
          val parentPath = state.safStack.dropLast(1).joinToString("/") { it.first }
          if (parentPath.isEmpty()) "SAF" else "SAF/$parentPath"
      }
      else -> dirFile.parentFile?.absolutePath ?: "/"
  }
  ```

---

## Bug #5 — Subfolder di dalam Folder SAF Tidak Menampilkan Jumlah Item

- **File terkait:**
  - `app/src/main/java/org/openz/core/fs/SafStore.kt`
  - `app/src/main/java/org/openz/ui/BrowserViewModel.kt`

- **Penyebab:**
  `SafStore.list(...)` membiarkan `childCount = -1`, dan `BrowserViewModel.load()` untuk cabang `state.inSaf` tidak pernah menghitung jumlah item subfolder di background.

- **Cara Fix:**
  1. Tambahkan `SafStore.countChildren(context, dirUri, showHidden): Int` yang hanya melakukan query satu kolom (`Document.COLUMN_DISPLAY_NAME`). Kembalikan `-1` jika provider melempar error.
  2. Di `BrowserViewModel.load()` cabang `state.inSaf`, setelah daftar tampil, jalankan coroutine `Dispatchers.IO` untuk mengisi `childCount` subfolder secara batch (tiap 20 folder) dengan guard:
     `if (!current.inSaf || current.safStack.lastOrNull()?.second != currentUri.toString()) current`

---

## Bug #6 — Cache Menumpuk Setelah Buka/Install APK atau Ekstrak + Fitur Auto-Clean Cache

- **File terkait:**
  - `app/src/main/java/org/openz/core/fs/CacheCleaner.kt`
  - `app/src/main/java/org/openz/data/Settings.kt`
  - `app/src/main/java/org/openz/ui/BrowserViewModel.kt`
  - `app/src/main/java/org/openz/MainActivity.kt`
  - `app/src/main/java/org/openz/ui/SettingsScreen.kt`
  - `app/src/main/java/org/openz/ui/OpenZApp.kt`
  - `app/src/main/java/org/openz/ui/i18n/AppStrings.kt`

- **Penyebab:**
  1. `CacheCleaner.EPHEMERAL_DIRS` belum mencakup `"saf-extract"` dan `"archcopy"`.
  2. File cache hasil salinan SAF, APK yang diekstrak dari arsip (`opened/`), dan folder ekstraksi sementara tidak dihapus setelah proses selesai atau setelah pengguna kembali dari Package Installer.

- **Cara Fix:**
  1. Tambahkan `"saf-extract"` dan `"archcopy"` ke `CacheCleaner.EPHEMERAL_DIRS`.
  2. Tambahkan `CacheCleaner.pruneOpenedAndTemp(context, keepPaths)` yang menghapus semua file sementara di `EPHEMERAL_DIRS` kecuali file yang path-nya ada di `keepPaths` (dan melewati file `import` berumur < 60 detik), serta memangkas `image_cache`.
  3. Di `BrowserViewModel.kt`:
     - Tambahkan `pendingCleanupFiles` untuk menandai file cache yang diserahkan ke aplikasi luar/Package Installer (`openArchiveEntry`, SAF `.apk` di `installPackage`, SAF `openWithEntry`, dan cabang `else` di `click` SAF).
     - Hapus file `cached` langsung di blok `finally` pada `extractSafArchive` dan SAF split-APK (`installSplitBundle`).
     - Tambahkan `activeCachePaths()` untuk melindungi file arsip, teks, dan preview yang sedang aktif dibuka.
     - Tambahkan `onAppResumed()` dan panggil dari `MainActivity.onResume()` serta saat `closeArchive()`.
  4. Tambahkan setting `val autoCleanCache: Boolean = true` di `Settings.kt`, toggle di `SettingsScreen.kt` (tepat di atas tombol *Clear cache*), dan terjemahan `autoCleanCacheTitle` / `autoCleanCacheSub` di `AppStrings.kt`.
  5. Hubungkan `onAutoCleanCache = vm::setAutoCleanCache` di `OpenZApp.kt`, dan gate `CacheCleaner.pruneOnStartup(context)` pada `if (_ui.value.settings.autoCleanCache)`.
