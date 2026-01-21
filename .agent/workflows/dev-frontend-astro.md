---
description: Run Astro + SolidJS frontend development server
---

# Astro + SolidJS Frontend Agent

This workflow runs the Astro frontend with SolidJS integration.

## Prerequisites

- Node.js 20+ installed
- npm or pnpm installed

## Steps

// turbo-all

1. Install dependencies

```bash
cd c:\Users\wavet\code\sekolah01\frontend-astro
npm install
```

2. Run development server

```bash
cd c:\Users\wavet\code\sekolah01\frontend-astro
npm run dev
```

## Build for Production

3. Build static site

```bash
cd c:\Users\wavet\code\sekolah01\frontend-astro
npm run build
```

4. Preview production build

```bash
cd c:\Users\wavet\code\sekolah01\frontend-astro
npm run preview
```

## Notes

- Development server runs on http://localhost:4321
- SolidJS islands for interactive components
- TypeScript types auto-generated from Rust via specta
