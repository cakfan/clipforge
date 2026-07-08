# ClipForge

ClipForge is a desktop app that transforms long YouTube/local videos into short 9:16 clips ready for TikTok, Reels, and Shorts — with AI highlight detection, smart reframe (face tracking), and auto-caption.

Built with **Tauri v2** (Rust) + **React** (TypeScript) + **Tailwind CSS v4**.

## Prerequisites

- **Node.js** >= 22
- **Rust** >= 1.77 (install via [rustup](https://rustup.rs/))
- **Tauri CLI:** `npm install -g @tauri-apps/cli`

### Sidecar Binaries

ClipForge bundles three external binaries. Place them in `src-tauri/binaries/` following the naming convention `<name>-<target-triple><ext>`:

| Binary | Purpose | Source |
|--------|---------|--------|
| ffmpeg | Video processing & rendering | [ffmpeg.org](https://ffmpeg.org/) |
| yt-dlp | YouTube/local video download | [github.com/yt-dlp/yt-dlp](https://github.com/yt-dlp/yt-dlp) |
| whisper.cpp | Local speech transcription | [github.com/ggerganov/whisper.cpp](https://github.com/ggerganov/whisper.cpp) |

**Windows example:** `ffmpeg-x86_64-pc-windows-msvc.exe`

## Development

```bash
# Install dependencies
npm install

# Start dev mode (hot reload frontend + backend)
npm run tauri dev

# Type check
npm run typecheck

# Frontend lint
npm run lint

# Rust check (faster than full build)
cd src-tauri && cargo check

# Rust tests
cd src-tauri && cargo test
```

## Build

```bash
# Build production installer (platform-specific)
npm run tauri build
```

Output installers are generated in `src-tauri/target/release/bundle/`.

### Hardware Acceleration

ClipForge automatically detects and uses GPU encoders when available:
- **Windows:** NVIDIA NVENC, Intel QSV, AMD AMF
- **macOS:** VideoToolbox
- **Linux:** VAAPI, NVIDIA NVENC

Falls back to CPU (libx264) if no compatible GPU is found.

## Usage

1. **Create a project** — paste a YouTube URL or select a local video file
2. **Download & analyze** — ClipForge downloads the video or uses your local file
3. **Transcribe** — automatic speech-to-text via OpenAI Whisper API or whisper.cpp
4. **Detect highlights** — AI finds the most interesting moments
5. **Select clips** — review and pick which clips to render
6. **Render** — automatically crops to 9:16 with face tracking and burns in captions

## Architecture

```
clipforge/
├── src/                    # Frontend (React + TypeScript)
│   ├── components/         # UI components
│   ├── pages/              # Dashboard, ProjectView, ClipReview, RenderOutput
│   ├── stores/             # Zustand state management
│   ├── lib/api/            # Tauri IPC wrappers
│   └── types/              # Shared TypeScript types
├── src-tauri/              # Backend (Rust)
│   ├── src/
│   │   ├── commands/       # Tauri command handlers
│   │   ├── sidecar/        # FFmpeg/yt-dlp/whisper.cpp wrappers
│   │   ├── ai/             # AI provider abstraction (OpenAI)
│   │   └── state/          # Project persistence, queue, credentials
│   ├── binaries/           # Sidecar executables
│   └── Cargo.toml
└── docs/
    ├── PRD.md              # Product Requirements Document
    └── TASK_BREAKDOWN.md   # Implementation plan
```

## Security

- API keys are stored in the OS credential manager (Windows Credential Manager, macOS Keychain, Linux Secret Service) via the `keyring` crate
- No API keys are written to log files or disk
- Sidecar binaries are spawned with sanitized arguments (no shell injection)

## License

MIT
