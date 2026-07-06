# AGENTS.md

Panduan ini untuk AI coding agent (Claude Code, dll) yang bekerja di repository **ClipForge**. Baca file ini sebelum membuat perubahan apapun.

---

## Tentang Project

ClipForge adalah desktop app (Tauri + React) yang mengubah video YouTube/lokal panjang menjadi klip pendek (9:16) siap upload ke TikTok/Reels/Shorts — dengan AI highlight detection, smart reframe (face tracking), dan auto-caption.

Referensi lengkap requirement ada di:

- `docs/PRD.md` — Product Requirements Document
- `docs/TASK_BREAKDOWN.md` — breakdown task per milestone

**Selalu cek dua file di atas dulu** sebelum mengerjakan fitur baru, untuk memastikan implementasi sesuai scope dan tidak menyimpang dari arsitektur yang disepakati.

---

## Struktur Project

```
clipforge/
├── src/                      # Frontend (React + TypeScript)
│   ├── components/           # UI components (shadcn/ui based)
│   ├── pages/                # Halaman utama (Dashboard, ProjectView, dll)
│   ├── stores/                # Zustand stores
│   ├── lib/                   # Utility & Tauri IPC wrapper functions
│   └── types/                 # Shared TypeScript types
├── src-tauri/                 # Backend (Rust)
│   ├── src/
│   │   ├── commands/          # Tauri command handlers (satu file per domain)
│   │   ├── sidecar/            # Wrapper untuk spawn ffmpeg/yt-dlp/whisper.cpp
│   │   ├── ai/                  # Provider abstraction (OpenAI, Anthropic, Gemini)
│   │   ├── state/               # Job queue & persistence (SQLite)
│   │   └── main.rs
│   ├── Cargo.toml
│   └── tauri.conf.json
├── docs/
│   ├── PRD.md
│   └── TASK_BREAKDOWN.md
└── AGENTS.md                  # File ini
```

---

## Setup & Build

```bash
# Install dependencies
npm install

# Development mode (hot reload frontend + backend)
npm run tauri dev

# Build production (installer per platform)
npm run tauri build

# Rust-only check (lebih cepat dari full build)
cd src-tauri && cargo check

# Frontend type check
npm run typecheck

# Lint
npm run lint          # ESLint (frontend)
cd src-tauri && cargo clippy   # Rust lint
```

**Selalu jalankan `cargo check` dan `npm run typecheck` sebelum menganggap task selesai.**

---

## Testing

```bash
# Rust unit test
cd src-tauri && cargo test

# Frontend test (Vitest)
npm run test
```

- Setiap command handler baru di `src-tauri/src/commands/` wajib punya unit test minimal untuk happy path + 1 error case.
- Untuk fungsi yang spawn subprocess (ffmpeg/yt-dlp), mock subprocess call di test — jangan jalankan binary asli di CI.

---

## Konvensi Kode

### Rust (backend)

- Command handler dikelompokkan per domain: `commands/download.rs`, `commands/ai.rs`, `commands/render.rs`, dll — jangan taruh semua di satu file besar.
- Semua command handler return `Result<T, String>` — error message harus human-readable, akan ditampilkan langsung ke user via toast.
- Jangan panggil `.unwrap()` di production code path — gunakan `?` atau `.map_err()`.
- Progress update ke frontend selalu lewat event emitter (`app_handle.emit(...)`), jangan polling dari frontend.
- Provider AI (OpenAI/Anthropic/Gemini) wajib mengimplementasikan trait yang sama di `ai/provider.rs` — jangan hardcode logic spesifik provider di command handler.

### React/TypeScript (frontend)

- Komponen UI baru: cek dulu apakah shadcn/ui sudah punya primitive-nya sebelum bikin dari nol.
- State global lewat Zustand store (`stores/`), state lokal komponen pakai `useState` biasa.
- Semua pemanggilan Tauri command dibungkus di `lib/api/` (jangan panggil `invoke()` langsung dari komponen) — biar gampang di-mock saat testing dan konsisten error handling-nya.
- Styling pakai Tailwind utility classes — hindari custom CSS file kecuali benar-benar diperlukan.

### Umum

- Bahasa komentar kode: Inggris (untuk konsistensi jika project open-source).
- Commit message: format `<scope>: <description>` (contoh: `download: add cookies support for age-restricted videos`).
- Jangan commit API key, `.env`, atau file kredensial apapun — cek `.gitignore` sebelum commit.

---

## Keamanan (Penting)

- API key **wajib** disimpan lewat `keyring` crate (OS credential manager), **tidak boleh** plaintext di config file atau di-log ke console/file log.
- Sebelum menambahkan logging baru, pastikan tidak ada API key/token yang ikut ter-log.
- Sidecar binary (ffmpeg, yt-dlp, whisper.cpp) hanya boleh dipanggil dengan argumen yang sudah di-sanitize — jangan concat string mentah dari user input ke shell command (command injection risk).

---

## Sidecar Binary

ClipForge bergantung pada 3 binary eksternal yang di-bundle:

- **ffmpeg** — video processing & rendering
- **yt-dlp** — download video/subtitle
- **whisper.cpp** — transkripsi lokal

Saat menambah fitur yang melibatkan sidecar:

1. Cek dulu apakah wrapper-nya sudah ada di `src-tauri/src/sidecar/`
2. Jangan spawn binary langsung dari command handler — selalu lewat wrapper, supaya error handling & path resolution konsisten lintas OS
3. Test di minimal 2 platform (kalau bisa) sebelum PR, karena path binary dan flag CLI bisa beda perilaku antar OS

---

## Yang Harus Dihindari

- Jangan reimplementasi logic FFmpeg/face-tracking/whisper di JS — ini melanggar keputusan arsitektur di PRD (lihat bagian 4.2).
- Jangan tambahkan dependency Python — project ini sengaja lepas dari Python runtime dibanding versi originalnya.
- Jangan skip checkpoint/state persistence saat menambah tahap baru ke pipeline — semua tahap harus resumable (lihat FR-8 di PRD).
- Jangan hardcode API endpoint/model version provider AI — taruh di config yang bisa diganti tanpa rebuild.

---

## Kalau Ragu

Kalau requirement tidak jelas atau ada konflik dengan PRD, prioritaskan:

1. Konsistensi dengan arsitektur yang sudah ada di codebase
2. Keamanan (terutama soal API key & subprocess)
3. Baru optimisasi/fitur tambahan

Tanyakan ke user/maintainer daripada menebak scope yang tidak tercakup di PRD atau task breakdown.
