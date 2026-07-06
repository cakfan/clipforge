# Product Requirements Document

## ClipForge — Tauri + React Edition

**Versi:** 1.0
**Tanggal:** Juli 2026
**Status:** Draft
**Referensi:** Recreate & improve dari [jipraks/yt-short-clipper](https://github.com/jipraks/yt-short-clipper) (Python/CustomTkinter)

---

## 1. Latar Belakang & Tujuan

### 1.1 Masalah

Content creator butuh waktu lama untuk mengubah video panjang (podcast, interview, vlog) menjadi klip pendek yang siap upload ke TikTok/Reels/Shorts — mulai dari cari momen menarik, crop ke 9:16, tambah caption, sampai upload.

### 1.2 Solusi

**ClipForge** — desktop app native, ringan, dan cepat yang mengotomasi seluruh pipeline: download → analisa AI → cropping cerdas → captioning → upload, dibangun dengan **Tauri (Rust) + React** untuk performa lebih baik, installer lebih kecil, dan resource usage lebih rendah dibanding versi Python/Electron.

### 1.3 Tujuan Proyek

| Tujuan               | Metrik Sukses                                       |
| -------------------- | --------------------------------------------------- |
| Installer ringan     | < 20 MB (vs ~100MB+ versi PyInstaller)              |
| Startup cepat        | < 2 detik cold start                                |
| Proses lebih stabil  | Resume otomatis jika proses gagal di tengah jalan   |
| UX lebih modern      | Real-time preview sebelum final render              |
| Cross-platform penuh | Windows, macOS, **Linux** (belum ada di versi asli) |

### 1.4 Non-Goals (di luar scope v1)

- Mobile app (iOS/Android)
- Cloud rendering / SaaS mode
- Auto-editing kompleks (B-roll, transition animation)

---

## 2. Target Pengguna

| Persona                          | Kebutuhan Utama                                                    |
| -------------------------------- | ------------------------------------------------------------------ |
| Podcaster/YouTuber solo          | Cepat hasilkan banyak klip dari 1 episode panjang                  |
| Editor konten (freelance/agency) | Batch processing banyak video, kontrol manual di tiap klip         |
| Content creator pemula           | UI simpel, minim konfigurasi, hasil "cukup baik" tanpa edit manual |

---

## 3. Ruang Lingkup Fitur

### 3.1 MVP (Fase 1)

**F1 — Input & Download**

- Input via URL YouTube atau file lokal (mp4/mov/mkv)
- Download via `yt-dlp` (sidecar binary), termasuk subtitle bila tersedia
- Dukungan cookies untuk video yang butuh login/age-restricted

**F2 — AI Highlight Detection**

- Transcript diproses oleh LLM (pilihan provider: OpenAI, Anthropic, Gemini, atau model lokal via Ollama)
- Output: daftar timestamp candidate clip + skor relevansi + alasan singkat (biar user bisa filter)
- User bisa approve/reject/edit timestamp sebelum lanjut ke rendering

**F3 — Smart Reframe (16:9 → 9:16)**

- Face/speaker tracking otomatis (via `mediapipe-rs` atau binding WASM)
- Mode "Fast" (crop tengah + tracking ringan) dan "Accurate" (full face tracking per frame)
- Manual override: user bisa drag focus area kalau AI salah tracking

**F4 — Auto Caption**

- Transkripsi via `whisper.cpp` (lokal, default) **atau** Whisper API (opsional, untuk akurasi lebih tinggi)
- Style caption CapCut-style (karaoke/word-by-word highlight)
- Editable: user bisa perbaiki teks caption yang salah sebelum render final

**F5 — Render & Export**

- Render via FFmpeg (sidecar), GPU acceleration (NVENC/QSV/VideoToolbox/AMF, auto-detect)
- Preview real-time (scrub timeline) sebelum render final
- Export ke folder lokal, format siap upload (1080x1920, H.264)

**F6 — Job Queue & Resume**

- Progress per-tahap (download → analisa → crop → caption → render) ditampilkan real-time
- Auto-checkpoint: kalau app crash/koneksi putus, proses bisa dilanjut dari tahap terakhir, bukan dari awal
- Batch queue: bisa antrekan beberapa video sekaligus

**F7 — Konfigurasi & API Key**

- API key disimpan terenkripsi via OS credential manager (Keychain/Credential Manager/Secret Service), **bukan** plaintext config.json
- Pilihan provider AI & model per tahap (highlight detection vs captioning bisa beda provider)

### 3.2 Fase 2 (Post-MVP)

- Direct upload ke TikTok/YouTube Shorts/Instagram (via API resmi masing-masing platform)
- Template caption custom (font, warna, posisi, animasi)
- Auto B-roll suggestion / zoom-in dramatis di momen penting
- Analytics dasar: tracking performa klip yang sudah diupload (feedback loop ke AI selection)
- Local LLM support penuh (Ollama) untuk privasi total, tanpa API call keluar

---

## 4. Arsitektur Teknis

```
┌─────────────────────────────────────────────┐
│           ClipForge (Tauri Application)      │
│                                               │
│  ┌─────────────────────────────────────┐    │
│  │   Frontend (React + TypeScript)      │    │
│  │   - Tailwind CSS + shadcn/ui         │    │
│  │   - Zustand (state management)       │    │
│  │   - Video preview (HTML5 <video>)    │    │
│  └───────────────┬───────────────────────┘    │
│                  │ Tauri IPC (invoke/emit)     │
│  ┌───────────────▼───────────────────────┐    │
│  │   Backend (Rust)                      │    │
│  │   - Command handlers                  │    │
│  │   - Job queue & state persistence     │    │
│  │   - Progress event emitter            │    │
│  │   - Credential manager (keyring crate)│    │
│  └───────────────┬───────────────────────┘    │
│                  │ spawn subprocess            │
│  ┌───────────────▼───────────────────────┐    │
│  │   Sidecar Binaries                    │    │
│  │   - ffmpeg (video processing + GPU)   │    │
│  │   - yt-dlp (download)                 │    │
│  │   - whisper.cpp (local transcription) │    │
│  └────────────────────────────────────────┘   │
└─────────────────────────────────────────────┘
              │ HTTPS
              ▼
   ┌─────────────────────────┐
   │  External AI Providers   │
   │  OpenAI / Anthropic /    │
   │  Gemini / Whisper API    │
   └──────────────────────────┘
```

### 4.1 Tech Stack

| Layer              | Teknologi                   | Alasan                                                 |
| ------------------ | --------------------------- | ------------------------------------------------------ |
| Shell              | Tauri v2                    | Ringan, native performance, Rust backend aman          |
| Frontend           | React 18 + TypeScript       | Ekosistem matang, tim mudah onboarding                 |
| Styling            | Tailwind CSS + shadcn/ui    | Konsisten, cepat develop UI modern                     |
| State              | Zustand                     | Simpel dibanding Redux, cocok untuk app skala menengah |
| Backend logic      | Rust                        | Orkestrasi proses berat, aman, performant              |
| Video processing   | FFmpeg (sidecar)            | Standar industri, sudah dipakai versi asli             |
| Download           | yt-dlp (sidecar)            | Sama seperti versi asli, maintained aktif              |
| Face tracking      | mediapipe-rs / WASM binding | Hindari dependency Python                              |
| Transkripsi lokal  | whisper.cpp                 | Native, jauh lebih ringan dari Python+torch            |
| Credential storage | `keyring` crate (Rust)      | Enkripsi native OS, bukan plaintext                    |
| Packaging          | Tauri bundler               | Installer kecil per-platform (.msi/.dmg/.AppImage)     |

### 4.2 Kenapa Bukan Reimplementasi Full-JS?

Face tracking (MediaPipe) dan Whisper jauh lebih matang di native/C++ ecosystem. Pendekatan sidecar binary (spawn dari Rust) lebih stabil dan performant daripada porting logic ke JS/WASM sepenuhnya, terutama untuk video panjang.

---

## 5. Functional Requirements (Detail)

| ID    | Requirement                                                                 | Prioritas |
| ----- | --------------------------------------------------------------------------- | --------- |
| FR-1  | User dapat memasukkan URL YouTube atau upload file lokal                    | Must      |
| FR-2  | App menampilkan progress bar per-tahap secara real-time                     | Must      |
| FR-3  | User dapat memilih AI provider & memasukkan API key per provider            | Must      |
| FR-4  | App menghasilkan minimal 3-5 kandidat klip per video dengan skor relevansi  | Must      |
| FR-5  | User dapat preview klip sebelum render final (scrub, play/pause)            | Must      |
| FR-6  | User dapat edit posisi crop/focus area secara manual                        | Should    |
| FR-7  | User dapat edit teks caption hasil auto-transcribe                          | Should    |
| FR-8  | Jika proses gagal, app resume dari checkpoint terakhir, bukan restart total | Must      |
| FR-9  | User dapat mengantrekan multiple video dalam satu batch                     | Should    |
| FR-10 | API key tersimpan terenkripsi, tidak dalam plaintext                        | Must      |
| FR-11 | App mendeteksi GPU yang tersedia dan otomatis pakai hardware encoding       | Should    |
| FR-12 | App berjalan di Windows, macOS, dan Linux                                   | Must      |

---

## 6. Non-Functional Requirements

| Kategori      | Requirement                                                                                             |
| ------------- | ------------------------------------------------------------------------------------------------------- |
| Performance   | Render 1 klip 60 detik (1080x1920) < 30 detik dengan GPU acceleration                                   |
| Reliability   | Job queue tidak boleh hilang progress jika app ditutup paksa (persist ke disk)                          |
| Security      | Tidak ada API key/token tersimpan dalam bentuk plaintext di manapun                                     |
| Usability     | User baru bisa hasilkan klip pertama dalam < 5 menit tanpa baca dokumentasi                             |
| Portability   | Sidecar binary (ffmpeg, yt-dlp, whisper.cpp) di-bundle otomatis per OS, user tidak perlu install manual |
| Observability | Log error tersimpan lokal untuk debugging, dengan opsi export saat lapor bug                            |

---

## 7. User Flow (MVP)

```
1. User buka app → Dashboard kosong / daftar project sebelumnya
2. Klik "New Project" → Input URL/file + pilih AI provider
3. App download & transcribe video → progress bar
4. AI tampilkan daftar candidate clips dengan skor + preview thumbnail
5. User pilih klip mana yang mau diproses (bisa multi-select)
6. Untuk tiap klip: preview crop area (bisa adjust manual) + preview caption
7. User klik "Render" → progress render per klip
8. Klip selesai → muncul di folder output + tombol "Open Folder" / "Reveal in Finder"
```

---

## 8. Milestone & Timeline (Estimasi)

| Fase                   | Scope                                                            | Estimasi       |
| ---------------------- | ---------------------------------------------------------------- | -------------- |
| M1 — Foundation        | Setup Tauri+React, IPC dasar, sidecar FFmpeg/yt-dlp jalan        | 2 minggu       |
| M2 — Core Pipeline     | Download → transcript → AI highlight detection (tanpa UI polish) | 3 minggu       |
| M3 — Reframe & Caption | Face tracking + whisper.cpp integration                          | 3 minggu       |
| M4 — UI/UX Polish      | Preview player, manual override, job queue UI                    | 2 minggu       |
| M5 — Resilience        | Checkpoint/resume, credential encryption, error handling         | 2 minggu       |
| M6 — Beta & Packaging  | Cross-platform build, testing, bug fixing                        | 2 minggu       |
| **Total MVP**          |                                                                  | **~14 minggu** |

---

## 9. Risiko & Mitigasi

| Risiko                                       | Dampak                           | Mitigasi                                                                                               |
| -------------------------------------------- | -------------------------------- | ------------------------------------------------------------------------------------------------------ |
| MediaPipe binding Rust/WASM kurang matang    | Face tracking kurang akurat      | Sediakan fallback "Fast mode" (crop tengah) + evaluasi opsi Python sidecar khusus jika kualitas kurang |
| yt-dlp sering butuh update (YouTube berubah) | Download gagal                   | Auto-update sidecar binary via check versi saat startup                                                |
| Biaya API AI provider                        | User enggan pakai fitur AI       | Sediakan opsi model lokal (Ollama) sebagai alternatif gratis                                           |
| Ukuran bundle whisper.cpp model besar        | Installer jadi berat             | Model di-download on-demand saat pertama pakai, bukan di-bundle                                        |
| Cross-platform GPU encoding tidak konsisten  | Render lambat di beberapa device | Fallback otomatis ke CPU encoding (libx264) jika GPU tidak terdeteksi                                  |

---

## 10. Open Questions

- Apakah fitur direct-upload ke platform (TikTok/YT/IG) masuk MVP atau ditunda ke Fase 2? _(saat ini diasumsikan Fase 2)_
- Model bisnis: gratis/open-source penuh, atau ada tier premium (misal batch limit)?
- Apakah perlu sinkronisasi project antar device (cloud sync), atau cukup local-only?

---

_Dokumen ini adalah draft awal — perlu direview dan divalidasi lebih lanjut sebelum masuk fase development._
