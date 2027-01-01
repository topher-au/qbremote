<div align="center">

# qbremote

**A native desktop client for a remote qBittorrent server.**

[![crates.io](https://img.shields.io/crates/v/qbremote?style=flat-square)](https://crates.io/crates/qbremote)
[![CI](https://img.shields.io/github/actions/workflow/status/topher-au/qbremote/ci.yml?style=flat-square)](https://github.com/topher-au/qbremote/actions/workflows/ci.yml)
[![License: GPL-3.0-or-later](https://img.shields.io/badge/license-GPL--3.0--or--later-blue?style=flat-square)](LICENSE)

</div>

qbremote controls a qBittorrent instance (5.0 or newer) over its Web UI API (`/api/v2`) — it never
touches torrent data on this computer. Written in Rust with a Qt Quick UI, it covers all 133 API
actions with a desktop-style transfer list, filters, properties panel, search, RSS and options.

It is an independent project and is not affiliated with the qBittorrent project.

## ✨ Features

- **Full Web UI API coverage** — every one of the 133 `/api/v2` actions, capability-gated by server version
- **Incremental sync** — `rid`-based updates keep 10k–50k torrent lists fluid without polling the full list
- **Three ways to sign in** — username/password, API key, or HTTP Basic; secrets live in the system keyring, never in the config file
- **Any URL shape** — direct host or reverse-proxy sub-path (`https://host/qbt/` works)
- **Native Qt Quick interface** — built on cxx-qt, with system-theme icons and qBittorrent's own icon set bundled as resources
- **Tested end to end** — the real app is driven headlessly against a mock server (and against real qBittorrent containers in CI-style contract runs)

## 📦 Installation

### Cargo

```sh
cargo install qbremote
```

This compiles the release build (no UI test hooks, LGPL Qt modules only) and puts `qbremote` in
`~/.cargo/bin`. There is no desktop entry or icon with a Cargo install — see
[packaging/](packaging/) for the Flatpak/AppImage builds that include them.

### Prerequisites

`cargo install` compiles from source, so it needs the same toolchain as a source build:

- Rust (stable)
- Qt 6.8+ development packages (`qmake6` on PATH, or set `QMAKE`)
- CMake ≥ 3.24 and a C++ compiler
- On Linux, the `mold`, `lld` or `gold` linker (cxx-qt does not link with GNU `ld.bfd`;
  [.cargo/config.toml](.cargo/config.toml) selects mold for in-repo builds, and `qbt-qt`'s build
  script selects one for `cargo install` builds too)

## 🚀 Usage

Run `qbremote`, press *File → Connect*, and enter the server URL plus either
username/password, an API key, or HTTP Basic credentials.

### Try it without a server

`tools/mock_qbt.py` is a small stand-in for the Web UI API with live-changing torrents:

```sh
python3 tools/mock_qbt.py --port 18080 --api-key test-key
```

Then connect to `http://127.0.0.1:18080/` with API key `test-key`.

## 🛠 Building from source

```sh
git clone https://github.com/topher-au/qbremote
cd qbremote
cargo run -p qbremote --features test-hooks   # development build (includes the UI test hooks)
cargo build --release -p qbremote             # release build: LGPL Qt modules only
```

## ✅ Testing

```sh
cargo test --workspace                      # unit, wiremock and proptest tests
cargo test -p qbremote --features test-hooks --test selftest    # headless UI self-test
cargo clippy --workspace --all-targets -- -D warnings
cargo xtask endpoints --check               # docs/endpoints.toml matches the client's endpoint table
cargo xtask coverage                        # every endpoint has a typed method and a UI path
tools/check-qt-modules.sh target/release/qbremote              # release links only LGPL Qt modules
```

The UI self-test (`crates/qbremote/tests/selftest.rs`) runs the real application on Qt's `offscreen`
platform against the mock server, with Qt's `QAbstractItemModelTester` attached to every model in fatal
mode. Live contract tests against the official container image run with
`cargo xtask contract --server 5.1.4-2` (needs Docker); `cargo xtask record` saves real responses as fixtures.

See [docs/PLAN.md](docs/PLAN.md) for the design, [docs/api-inventory.md](docs/api-inventory.md) for the API
reference, and [docs/STATUS.md](docs/STATUS.md) for what is done, what deviates from the plan, and what has
not been verified yet.

## 🗂 Project layout

| Path | Contents |
|---|---|
| `crates/qbt-api` | Async API client: transport, auth, typed models, one method per action, capability gating |
| `crates/qbt-sync` | `rid`-based incremental state, filters, counts, sorted view diffs (no Qt) |
| `crates/qbt-core` | Sessions, pollers, command dispatch, profiles, secrets, formatting (no Qt) |
| `crates/qbt-qt` | The only crate using cxx-qt: item models, `AppController`, and the QML module (`qml/`) |
| `crates/qbremote` | The binary |
| `xtask` | Endpoint manifest, coverage gate, fixture recorder, contract runner, i18n |
| `tools/` | Mock server, Qt module licence gate |
| `packaging/`, `i18n/` | Flatpak/AppImage/Windows/macOS scaffolds; translation catalogue |

## 📄 Licensing

Qt is used under the LGPLv3 as shared libraries and only LGPL modules are linked in release builds
(`tools/check-qt-modules.sh`). The bundled icons are taken unmodified from the qBittorrent source tree
under GPL-3.0-or-later (see [`crates/qbt-qt/icons/NOTICE`](crates/qbt-qt/icons/NOTICE)); no qBittorrent
artwork beyond those icons, and no `.ui` files, are used. This project's own code is licensed under
**GPL-3.0-or-later** (see [LICENSE](LICENSE)).