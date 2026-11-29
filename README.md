# Tracearch

[![Repo](https://img.shields.io/badge/GitHub-tracearch-8B5CF6)](https://github.com/insomniasdream666/tracearch)
[![Language](https://img.shields.io/badge/Language-Rust-00ADD8)](https://www.rust-lang.org/)
[![Desktop](https://img.shields.io/badge/Desktop-Tauri%202.x-2563EB)](https://tauri.app/)
[![EDA](https://img.shields.io/badge/EDA-KiCad%20native-00B050)](https://www.kicad.org/)

**Tracearch** is a local-first AI PCB EDA desktop application. It gives you a native
GPU-accelerated canvas, an interactive schematic/pcb editor (KiCad native files),
automatic DRC/ERC checking, and an AI copilot that proposes human-reviewable fixes —
all running entirely on your own machine. No cloud required.

---

## What it does

| Feature | Description |
|---|---|
| **Native GPU-accelerated canvas** | Hardware-rendered drawing surface (WebKitGTK + Vulkan/OpenGL) |
| **KiCad native file I/O** | Reads and writes `.kicad_sch` / `.kicad_pcb` |
| **Schematic & PCB editor** | Interactive visual editor with standard library parts |
| **DRC** | Design Rule Check — clearance, width, via, layer, etc. |
| **ERC** | Electrical Rule Check — short, open, unconnected, dangling |
| **AI copilot** | Local-LLM based diagnostic assistant; proposes fix plans, not direct file edits |
| **Offline-first** | Zero network calls; runs fully offline |

## Architecture

```
tracearch/
├── src-tauri/               # Tauri 2.12 + Wry backend
│   ├── src/main.rs          # Application entry
│   └── Cargo.toml
├── crates/tracearch-core/   # CLI + SQLite storage + config
│   ├── src/cli.rs
│   ├── src/storage.rs       # rusqlite (bundled SQLite)
│   ├── src/config.rs
│   ├── src/copilot/         # Copilot strategy
│   └── src/lib.rs
├── crates/tracearch-eda/    # EDA engine (pure Rust)
│   ├── src/board.rs         # Geometric primitives
│   ├── src/drc.rs           # Design Rule Check
│   ├── src/erc.rs           # Electrical Rule Check
│   ├── src/kicad.rs         # KiCad file parser
│   ├── src/netlist.rs       # Netlist generator
│   └── src/lib.rs
└── web/                     # Vue 3 + Vite + Pinia SPA
    ├── index.html
    ├── main.js
    ├── App.vue
    └── vite.config.js
```

- **Rust Tauri 2.12** (Wry backend, GTK/WebKitGTK on Linux)
- **Vue 3** (Composition API) + **Pinia** (state) + **Vite 5** (build)
- **SQLite** (bundled rusqlite) for local persistence
- **Local LLM** (Ollama default) for the AI copilot

## Dependencies

### Linux (Debian/Ubuntu)

```bash
# System libraries required by the Tauri Wry backend
sudo apt install -y libgtk-4-1 libwebkit2gtk-4.1-0 libappindicator3-1 \
    libgcc-s1 libstdc++6

# Rust toolchain (required to build from source)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

> The `.deb` package (`deb_dist/tracearch_0.1.0-1_amd64.deb`) installs the prebuilt
> binary to `/usr/bin/tracearch`, so you don't need Rust to install.

### Arch Linux

```bash
sudo pacman -S gtk4 webkit2gtk-4.1 tauri-driver
```

### macOS

```bash
brew install gtk4 webkit2gtk@4.1
```

## Install

### Option A — Install the prebuilt `.deb` package (fastest)

```bash
# 1. Download / copy the .deb to your target machine
ls -la deb_dist/tracearch_0.1.0-1_amd64.deb

# 2. Install with dpkg
sudo dpkg -i deb_dist/tracearch_0.1.0-1_amd64.deb

# 3. Verify the install
which tracearch
tracearch --version
```

> The package registers the binary at `/usr/bin/tracearch` and frontend assets at
> `/usr/share/tracearch/`. The control file lists system library dependencies so
> `dpkg` will prompt you to install any missing ones.

### Option B — Build from source

```bash
# 1. Clone the repository
git clone https://github.com/insomniasdream666/tracearch.git
cd tracearch

# 2. Install Rust (if you don't have it)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"

# 3. Install system dependencies
sudo apt install -y libgtk-4-1 libwebkit2gtk-4.1-0 libappindicator3-1 \
    libgcc-s1 libstdc++6

# 4. Build in release mode
cargo build -p app --release

# 5. Run the app
./target/release/app
```

## Development

### Frontend

```bash
cd web
npm install
npm run dev      # Dev server
npm run build    # Production build -> ../dist/
```

### Backend (Tauri)

```bash
cargo build -p app --release
cargo run -p app --release
cargo test
```

### CLI (tracearch-core)

```bash
cargo run -p tracearch-core -- init .
cargo run -p tracearch-core -- new "My Design"
cargo run -p tracearch-core -- verify <design-id> --rules all
```

## Data files

| File / directory | Purpose |
|---|---|
| `$XDG_DATA_HOME/tracearch/tracearch.db` | SQLite database (designs, DRC/ERC runs, copilot logs) |
| `$XDG_CONFIG_HOME/tracearch/config.toml` | User configuration |
| `tracearch://designs` (in-app) | Open the designs folder |

## Troubleshooting

| Issue | Fix |
|---|---|
| `tracearch: command not found` | Add `~/.cargo/bin` to `PATH`, or use the `.deb` instead of building from source |
| `libgtk-4.so.1` not found | `sudo apt install libgtk-4-1` |
| `libwebkit2gtk-4.1.so.0` not found | `sudo apt install libwebkit2gtk-4.1-0` |
| `rustc: command not found` after `rustup` | `source "$HOME/.cargo/env"` |
| App window appears blank | Ensure a display is available (X11/Wayland). No GUI in containers. |

## License

See [LICENSE](LICENSE) (or `""` in `Cargo.toml` / `package.json` if none specified).

## Repository

[github.com/insomniasdream666/tracearch](https://github.com/insomniasdream666/tracearch)

