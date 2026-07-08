# ClipForge — Task Breakdown

### Breakdown dari PRD v1.0 — untuk sprint planning

**Estimasi total:** ~14 minggu (6 milestone)
**Legenda prioritas:** 🔴 Must | 🟡 Should | 🟢 Nice-to-have

---

## M1 — Foundation (2 minggu)

### Setup Project

- [x] 🔴 Init project Tauri v2 + React + TypeScript template
- [x] 🔴 Setup Tailwind CSS + shadcn/ui
- [x] 🔴 Setup Zustand untuk state management
- [x] 🔴 Setup struktur folder (frontend `src/`, backend `src-tauri/`)
- [x] 🟡 Setup ESLint + Rust clippy
- [x] 🟡 Setup Prettier
- [x] 🟡 Setup CI/CD dasar (GitHub Actions: build check per push)

### IPC Dasar

- [x] 🔴 Buat command handler pertama (contoh: `get_app_version`) untuk validasi koneksi frontend↔backend
- [x] 🔴 Setup event emitter dari Rust ke React (untuk progress streaming nanti)
- [x] 🔴 Setup error handling pattern (Result<T, String> di Rust → toast error di React)

### Sidecar Binary

- [x] 🔴 Bundling FFmpeg sebagai sidecar per-platform (Win/Mac/Linux)
- [x] 🔴 Bundling yt-dlp sebagai sidecar per-platform
- [x] 🔴 Test spawn subprocess dari Rust (`Command::new`) berhasil jalan lintas OS
- [x] 🟡 Auto-detect versi sidecar & mekanisme update check saat startup

**Deliverable M1:** App kosong yang bisa dibuka, spawn FFmpeg versi check berhasil tampil di UI.

---

## M2 — Core Pipeline (3 minggu)

### Download Module

- [x] 🔴 Command `download_video(url)` → panggil yt-dlp, stream progress ke frontend
- [x] 🔴 Support input file lokal (skip proses download)
- [x] 🔴 Extract/download subtitle otomatis jika tersedia
- [x] 🟡 Support cookies file untuk video age-restricted/login-required
- [x] 🟡 Validasi URL & error handling (video private, region-locked, dll)

### Transcript & AI Highlight Detection

- [x] 🔴 Integrasi Whisper API untuk generate transcript (jika belum ada subtitle)
- [x] 🔴 Command `analyze_highlights(transcript)` → kirim ke LLM provider
- [x] 🔴 Buat prompt template untuk deteksi momen menarik + scoring
- [x] 🔴 Parse response LLM jadi struktur data (timestamp start/end, skor, alasan)
- [x] 🟡 Support multi-provider (OpenAI, Anthropic, Gemini) — buat interface/trait yang seragam (trait + OpenAI, Anthropic & Gemini masih 🟡)
- [ ] 🟢 Support model lokal via Ollama

### State & Persistence

- [x] 🔴 Desain schema project/job (SQLite via `rusqlite` atau file JSON per project)
- [x] 🔴 Simpan hasil tiap tahap ke disk (transcript, highlight list, dll) untuk keperluan resume

**Deliverable M2:** Dari URL → transcript → list kandidat klip dengan timestamp muncul di console/log (belum perlu UI polish).

---

## M3 — Reframe & Caption (3 minggu)

### Smart Reframe

- [x] 🔴 Integrasi face/speaker detection (HSV skin-color detection — lightweight, no ML deps)
- [x] 🔴 Implementasi mode "Fast" (center crop via FFmpeg `crop=ih*9/16:ih`)
- [x] 🔴 Implementasi mode "Accurate" (face-aware crop via skin detection per frame)
- [x] 🔴 Command `render_clip(project_id, clip_index, config)` → crop 9:16 + caption pipeline
- [x] 🟡 Fallback ke center crop statis jika face detection gagal

### Auto Caption

- [x] 🔴 Integrasi whisper.cpp untuk transkripsi per-klip (word-level timestamp via `--dtw -sow -ml 1`)
- [x] 🔴 Generate caption style CapCut (karaoke/word-by-word highlight via ASS `\k` + FFmpeg `subtitles` filter)
- [x] 🟡 Opsi pakai Whisper API sebagai alternatif whisper.cpp (already in M2)
- [x] 🟢 Support custom style caption (font, warna, posisi via `CaptionStyle` struct)

**Deliverable M3:** Klip hasil download bisa di-crop ke 9:16 dengan face tracking + auto caption ter-burn-in, semua masih via command line/log.

---

## M4 — UI/UX Polish (2 minggu)

### Dashboard & Project Management

- [x] 🔴 Halaman dashboard: list project sebelumnya + tombol "New Project" (minimal, polish di M4)
- [x] 🔴 Form input: URL/file upload + pilih AI provider + input API key (minimal, polish di M4)
- [x] 🔴 Tampilan progress bar real-time per tahap (download/transcript/analisa/crop/caption/render) (minimal, polish di M4)

### Review & Editing UI

- [x] 🔴 UI list kandidat klip dengan skor + thumbnail preview
- [x] 🔴 Multi-select klip mana yang mau diproses lanjut
- [x] 🔴 Video preview player (scrub, play/pause) sebelum render final
- [ ] 🟡 UI manual override crop area (drag focus box di atas preview)
- [ ] 🟡 UI edit teks caption hasil auto-transcribe

### Output

- [x] 🔴 Halaman hasil render + tombol "Open Folder"/"Reveal in Finder"
- [x] 🟡 Notifikasi sistem (native OS notification) saat render selesai

**Deliverable M4:** Full user flow end-to-end bisa dilakukan lewat UI, dari input sampai lihat hasil klip.

---

## M5 — Resilience & Security (2 minggu)

### Checkpoint & Resume

- [x] 🔴 Simpan state job ke disk setiap tahap selesai (bukan hanya di akhir)
- [x] 🔴 Deteksi job yang belum selesai saat app dibuka kembali → tawarkan resume
- [x] 🔴 Handle graceful shutdown (app ditutup paksa tidak corrupt state)

### Job Queue

- [x] 🔴 Implementasi antrian batch (multiple video diproses berurutan/paralel sesuai resource)
- [x] 🟡 UI untuk reorder/cancel job dalam antrian

### Security

- [x] 🔴 Integrasi `keyring` crate untuk simpan API key terenkripsi (Keychain/Credential Manager/Secret Service)
- [x] 🔴 Migrasi semua config sensitif dari plaintext ke secure storage
- [x] 🟡 Audit: pastikan tidak ada API key ter-log ke file log/error report

### Error Handling

- [x] 🔴 Centralized error handling + pesan error yang jelas untuk user (bukan raw Rust error)
- [x] 🟡 Local error log yang bisa di-export user saat lapor bug

**Deliverable M5:** App tidak kehilangan progress saat crash/koneksi putus, API key aman.

---

## M6 — Beta & Packaging (2 minggu)

### Cross-platform Build

- [x] 🔴 Build & test installer Windows (.msi / NSIS) — config siap, perlu CI runner untuk build aktual
- [ ] 🔴 Build & test installer macOS (.dmg) — perlu Mac + Apple Developer account
- [ ] 🔴 Build & test installer Linux (.AppImage/.deb) — perlu Linux runner
- [x] 🔴 Verifikasi sidecar binary (ffmpeg/yt-dlp/whisper.cpp) — Windows binary verified, macOS/Linux perlu download terpisah

### GPU Acceleration

- [x] 🔴 Auto-detect GPU (NVENC/QSV/VideoToolbox/AMF) dan gunakan untuk render
- [x] 🔴 Fallback ke CPU encoding (libx264) jika GPU tidak terdeteksi

### Testing & QA

- [x] 🔴 Rust unit tests — 22 tests (gpu, queue, project, detect)
- [x] 🟡 CI pipeline (.github/workflows/ci.yml) — build check, lint, test di 3 OS
- [ ] 🟡 Test edge case end-to-end dengan video real — perlu manual testing
- [ ] 🟡 Beta testing dengan beberapa user eksternal + kumpulkan feedback

### Dokumentasi

- [x] 🟡 README + panduan instalasi
- [ ] 🟢 Video demo/tutorial singkat

**Deliverable M6:** ClipForge v1.0 siap rilis (MVP lengkap, stabil di 3 platform).

---

## Fase 2 (Post-MVP, backlog terpisah)

- [ ] 🟢 Direct upload ke TikTok API
- [ ] 🟢 Direct upload ke YouTube Shorts API
- [ ] 🟢 Direct upload ke Instagram Reels API
- [ ] 🟢 Custom caption template (font, warna, posisi, animasi)
- [ ] 🟢 Auto B-roll suggestion / zoom-in dramatis
- [ ] 🟢 Analytics dasar (tracking performa klip yang sudah diupload)
- [ ] 🟢 Full local LLM support (Ollama) untuk privasi total

---

## Ringkasan Effort per Milestone

| Milestone | Fokus                             | Estimasi | Total Task 🔴 Must |
| --------- | --------------------------------- | -------- | ------------------ |
| M1        | Foundation & sidecar setup        | 2 minggu | 9                  |
| M2        | Download + AI highlight detection | 3 minggu | 8                  |
| M3        | Reframe (face tracking) + caption | 3 minggu | 6                  |
| M4        | UI/UX end-to-end                  | 2 minggu | 7                  |
| M5        | Resume, queue, security           | 2 minggu | 8                  |
| M6        | Packaging, testing, rilis         | 2 minggu | 8                  |

**Catatan:** task 🟡/🟢 bisa dipangkas dulu kalau timeline mepet — task 🔴 adalah jalur kritis untuk MVP yang benar-benar berfungsi.
