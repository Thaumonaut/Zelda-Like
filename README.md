# Dungeon Test — Bevy + WASM Proof of Concept

A minimal Rust + Bevy game compiled to WebAssembly to run in the browser. Built as the first concrete test of the toolchain for the procedural dungeon project documented in `dungeon-game-design.md`.

## What it does

- A blue square (the player) you can move with **WASD** or **arrow keys**.
- Three light-blue squares (ice blocks) that you can push around. Each carries the *Heavy + Fragile* material flags from §4 of the design doc.
- Three orange squares (fire tiles) on the right side.
- Push an ice block onto a fire tile and it gets consumed — a tiny slice of the **Fire + Ice → Water** reaction from §6 of the design doc. A counter in the top-left tracks reactions triggered.

That's the entire game. It's intentionally minimal — the point is to verify Rust + Bevy + WASM + browser all work together end-to-end, not to implement the design. Future iterations would add: a proper grid, tile-step Sokoban-style pushing, a Water entity spawned by the reaction with persistence/decay, an Ice ability the player casts (instead of pre-placed blocks), pressure plates, sigils, the mission grammar producing rooms, etc.

## Prerequisites

You need a modern Rust toolchain. The easiest way:

```
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Then, one-time setup for WASM builds:

```
rustup target add wasm32-unknown-unknown
cargo install -f wasm-bindgen-cli --version 0.2.89
```

The `wasm-bindgen-cli` version must match the `wasm-bindgen` crate version that Bevy 0.12 pulls in (0.2.89). The build will fail loudly if it doesn't.

## Build and run

```
./build.sh
cd dist && python3 -m http.server 8080
```

Then open <http://localhost:8080> in any modern browser. (WASM modules can't be loaded from `file://` — you need a real HTTP server. Any one works; `python3 -m http.server` is convenient.)

The first build takes a long time (Bevy is a large dependency tree — 5–15 minutes from cold). Subsequent rebuilds are fast (a few seconds for code changes; the dep tree is cached).

## Layout

```
dungeon-test/
├── Cargo.toml         project manifest, pins Bevy 0.12
├── src/main.rs        the entire game (~170 lines)
├── index.html         host page with canvas, loads the WASM bundle
├── build.sh           cargo build + wasm-bindgen → dist/
└── README.md          this file
```

## Upgrading Bevy

This project pins Bevy 0.12 because that's a known-stable reference. To use a newer Bevy:

1. Bump the version in `Cargo.toml`.
2. Adjust the small API differences. Notable ones between 0.12 and 0.14+:
   - `Input<KeyCode>` → `ButtonInput<KeyCode>`
   - `KeyCode::W` → `KeyCode::KeyW` (and similar for arrows)
   - `Color::rgb` → `Color::srgb`
3. Update the `wasm-bindgen-cli` version in `build.sh` to match what the new Bevy version pulls in. (Check `cargo tree -i wasm-bindgen` after a `cargo build`.)

## What this proves (and what it doesn't)

**Proves:** the Rust → WASM → browser pipeline works for this project. Input handling, rendering, ECS systems all function in-browser. This is the baseline you build the full architecture on top of.

**Doesn't prove:** anything about the procgen, grammar, or any of the bigger systems in the design doc. Those are next.

## Note on the design doc

The systems gestured at here — pushable objects, the Fire + Ice reaction, the player as a moving entity, the HUD — are slices of:

- §4 Affordance Vocabulary (push at distance, apply heat)
- §4 Material Properties (Heavy + Fragile flags on ice)
- §6 Reaction Rules Table (Fire + Ice → Water)
- §5 Persistence Classes (ice is Persistent until consumed)

The architecture is intentionally not implemented in this POC. Build it on top of this foundation, one system at a time, with white-box traces validating each addition. See §7.10 of the design doc for the Sunken Temple trace as a model of what a full dungeon should look like.
