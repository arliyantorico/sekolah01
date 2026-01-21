---
description: Build all agents and services for the School Management System
---

# Build All Agents

This workflow builds all components of the School Management System.

## Prerequisites

- Rust toolchain installed (rustup)
- Node.js 20+ installed
- Flutter SDK installed
- PostgreSQL running

## Steps

// turbo-all

1. Build Rust workspace (backend + dioxus)

```bash
cd c:\Users\wavet\code\sekolah01
cargo build --workspace
```

2. Install frontend-astro dependencies

```bash
cd c:\Users\wavet\code\sekolah01\frontend-astro
npm install
```

3. Build frontend-astro

```bash
cd c:\Users\wavet\code\sekolah01\frontend-astro
npm run build
```

4. Get Flutter dependencies

```bash
cd c:\Users\wavet\code\sekolah01\mobile
flutter pub get
```

5. Build Flutter app (debug)

```bash
cd c:\Users\wavet\code\sekolah01\mobile
flutter build apk --debug
```
