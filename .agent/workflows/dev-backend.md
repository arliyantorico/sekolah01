---
description: Run backend development server with hot reload
---

# Development Backend Agent

This workflow runs the Rust backend in development mode.

## Steps

// turbo-all

1. Set environment variables and run backend

```bash
cd c:\Users\wavet\code\sekolah01
$env:DATABASE_URL="postgres://postgres:password@localhost:5432/sekolah01"
$env:RUST_LOG="debug"
cargo watch -x 'run --bin backend'
```

## Alternative: Without cargo-watch

```bash
cd c:\Users\wavet\code\sekolah01
cargo run --bin backend
```
