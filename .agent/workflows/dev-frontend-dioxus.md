---
description: Run Dioxus frontend development server
---

# Dioxus Frontend Agent

This workflow runs the Rust Dioxus frontend in development mode.

## Prerequisites

- Rust toolchain installed
- dioxus-cli installed (`cargo install dioxus-cli`)
- Trunk installed (`cargo install trunk`)

## Steps

// turbo-all

1. Install Dioxus CLI (if not installed)

```bash
cargo install dioxus-cli
```

2. Run Dioxus development server

```bash
cd c:\Users\wavet\code\sekolah01\frontend-dioxus
dx serve --hot-reload
```

## Build for Production

3. Build optimized WASM bundle

```bash
cd c:\Users\wavet\code\sekolah01\frontend-dioxus
dx build --release
```

## Notes

- Development server runs on http://localhost:8080
- Hot reload enabled by default
- Uses WebAssembly for browser execution
