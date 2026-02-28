# Clip – Linux Clipboard Manager (Rust)

A production-grade clipboard manager for Linux built in Rust.  
Designed as a background daemon with a GTK-based popup UI, similar to Windows clipboard history (Win + V), but optimized for Linux architecture.

---

# Overview

Clip is composed of two major components:

- `clipboardd` → Background daemon (clipboard listener + storage)
- `clip-ui` → GTK popup interface

The daemon captures clipboard changes, stores entries persistently, and exposes them via IPC to the UI.

---

# Architecture

```

clipboardd (daemon)
├── X11 / Wayland listener
├── SQLite storage
├── In-memory cache
└── Unix socket IPC server

clip-ui (frontend)
├── Global hotkey handler
├── GTK popup window
├── Search + Pin logic
└── Paste injection

```

---

# Features

## MVP

- Background clipboard daemon
- Capture text and images
- Persistent storage (SQLite)
- Deduplication
- Store last 100 entries (configurable)
- Global hotkey (Super + Shift + V)
- Minimal popup UI
- Pin important items
- Clear history
- Works across reboots

---

# Planned Advanced Features

- Wayland portal integration
- AES-encrypted storage
- Regex-based sensitive content filtering
- Auto-delete after configurable duration
- CLI access
- Plugin system
- Cloud sync (future)
- Cross-platform expansion

---

# Clipboard Model (Linux)

Linux clipboard differs from Windows:

- X11 uses selections (`PRIMARY`, `CLIPBOARD`)
- Wayland restricts background clipboard access

Clip targets:
- X11 first (event-based detection using XFixes)
- Wayland via `xdg-desktop-portal` (future)

---

# Technology Stack

| Component | Technology |
|-----------|------------|
| Language | Rust (stable) |
| UI | GTK4 (`gtk-rs`) |
| Clipboard (X11) | `x11rb` + XFixes |
| Clipboard (Wayland) | `smithay-clipboard` (future) |
| Storage | SQLite (`rusqlite`) |
| IPC | Unix Domain Socket |
| Async Runtime | Tokio |
| Global Hotkey | `global-hotkey` crate |

---

# Directory Structure

```

clip/
├── clipboardd/
│   ├── main.rs
│   ├── listener.rs
│   ├── storage.rs
│   ├── ipc.rs
│   └── models.rs
│
├── clip-ui/
│   ├── main.rs
│   ├── ui.rs
│   ├── hotkey.rs
│   └── client.rs
│
└── shared/
└── protocol.rs

````

---

# Database Schema

```sql
CREATE TABLE clipboard (
    id INTEGER PRIMARY KEY,
    content_type TEXT NOT NULL,
    content TEXT,
    file_path TEXT,
    is_pinned INTEGER DEFAULT 0,
    created_at INTEGER
);
````

## Storage Strategy

* Text → Stored directly in SQLite
* HTML → Stored as text
* Images → Stored as files in:

```
~/.local/share/clip/images/
```

Only metadata + file path stored in database.

---

# Clipboard Listener Flow (X11)

Event-driven via XFixes.

Pseudo-flow:

```rust
loop {
    wait_for_selection_change_event();
    let content = read_clipboard();

    if !is_duplicate(content) {
        save_to_db(content);
        update_cache(content);
    }
}
```

Polling is avoided for performance reasons.

---

# UI Behavior

* Triggered by: `Super + Shift + V`
* Popup appears near cursor
* Arrow keys to navigate
* Enter to paste
* ESC to close
* Pin/unpin entries
* Search field at top

---

# Security Considerations

Clipboard may contain:

* Passwords
* API keys
* Tokens
* Private messages

Security controls:

* Optional auto-delete timer
* Regex-based filtering
* Encrypted storage option (future)
* Application blacklist

---

# Performance Targets

* < 30MB RAM usage
* < 2% idle CPU
* O(1) recent lookup
* No UI thread blocking

Use:

* Async I/O
* In-memory ring buffer cache
* Background write batching

---

# Systemd Integration

Create:

```
~/.config/systemd/user/clipboardd.service
```

Example:

```ini
[Unit]
Description=Clip Clipboard Daemon

[Service]
ExecStart=/usr/local/bin/clipboardd
Restart=always

[Install]
WantedBy=default.target
```

Enable:

```
systemctl --user enable clipboardd
systemctl --user start clipboardd
```

---

# Build Instructions

## Requirements

* Rust (stable)
* GTK4 development libraries
* SQLite
* X11 development headers

Install Rust:

```
curl https://sh.rustup.rs -sSf | sh
```

Build daemon:

```
cd clipboardd
cargo build --release
```

Build UI:

```
cd clip-ui
cargo build --release
```

---

# CLI Extension (Future)

Example CLI commands:

```
clip list
clip pin 4
clip clear
clip search "token"
```

---

# Competitive Positioning

Existing Linux clipboard managers:

* CopyQ
* GPaste
* Clipman
* Parcellite

Clip differentiates by:

* Modern Rust architecture
* Lower memory footprint
* Clean GTK4 UI
* Security-focused design
* Modular daemon + UI separation

---

# Roadmap

## Phase 1

* X11 support
* SQLite storage
* GTK popup
* Global hotkey

## Phase 2

* Search
* Pin
* Image preview
* Config system

## Phase 3

* Wayland support
* Encryption
* Plugin architecture
* Packaging (AppImage / .deb)

---

# License

MIT (recommended)

---

# Author

Boominathan Alagirisamy

```

---
