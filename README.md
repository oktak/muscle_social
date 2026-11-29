# Muscle & Tendon Explorer

Mobile-first 3D website for exploring every muscle and tendon of the human body, with
English / Traditional Chinese reading material, social-media posts grouped by myth-busting
tabs, member accounts and comments.

The full build plan lives in [`IMPLEMENTATION.md`](./IMPLEMENTATION.md).

## Status

Phase 0 and 1 (viewer) are done and running; Phase 2 (backend core) is done and tested:

- [x] Vite + React + TypeScript frontend with Tailwind CSS v4 + daisyUI 5
- [x] 3D body (467 meshes) with click-to-select, symmetric highlight, camera focus
- [x] Bilingual reading panel (EN / 繁體中文) with search
- [x] Mobile bottom sheet (peek / half / full) + desktop left fixed menu
- [x] Rust Actix-Web API with SQLite (Postgres-ready), migrations, CORS, `/api/health`
- [x] Backend core: `AppError` JSON errors, CJK word counter, 12 passing `cargo test` checks
- [ ] Accounts, comments, social-post submission (Phase 3–5)

## Requirements

- [Node.js 24](https://nodejs.org) — `nvm use` picks the version from `frontend/.nvmrc`
- [Rust](https://www.rust-lang.org/tools/install) (stable)

## Run it

Two terminals.

**1. API (Rust, port 8081)**

```bash
cd backend
cp .env.example .env      # edit DATABASE_URL if you want Postgres
cargo run
```

Check it: <http://localhost:8081/api/health> → `{"status":"ok","db":"sqlite",...}`

**2. Frontend (Vite, port 5173)**

```bash
cd frontend
npm install
npm run dev
```

Open <http://localhost:5173>.

Port 8081 is used locally because 8080 is taken by another project. The Rust code still defaults
to 8080 when `PORT` is unset (handy on Render); keep `backend/.env` and
`frontend/vite.config.ts` on the same port when you move it.

### Why there is no CORS problem locally

The browser only ever talks to `localhost:5173`. Vite forwards `/api/*` to the Rust server
(`frontend/vite.config.ts` → `server.proxy`), so requests are same-origin and the session
cookie is first-party. The API still allows `http://localhost:5173` explicitly
(`FRONTEND_ORIGINS` in `backend/.env`) for the rare case you call `localhost:8081` directly.
See `IMPLEMENTATION.md` §7 for the production variants.

## Layout

```
shared/muscles.json    all reading content, English + Traditional Chinese (one source of truth)
frontend/              Vite + React + TS + Tailwind v4 + daisyUI 5
  public/anatomy.glb   3D body, 467 meshes (BodyParts3D + Z-Anatomy, CC BY-SA)
  public/mesh_mapping.json  per-mesh metadata (mesh name, is tendon, FMA/BP ids)
backend/               Rust Actix-Web 4 + sqlx (SQLite now, Postgres later)
  migrations/0001_init.sql   users, sessions, social_posts, comments, comment_usage
```

## Editing content

Add or edit an entry in `shared/muscles.json`. The `meshes` array holds lowercase substrings
that are matched against the GLB mesh names (underscores are normalised, left/right are
treated as one muscle). Both sides hot-reload; no database migration is needed.

## Attributions

Model data © The Database Center for Life Science (CC BY-SA 2.1 JP) and Z-Anatomy
(CC BY-SA 4.0). Code references: [BodyExplorer](https://github.com/JohanBellander/BodyExplorer)
and [muscle-3d-site](https://github.com/25qi/muscle-3d-site) (MIT). UI: daisyUI + Tailwind
(MIT). Full list and licences are in the app at `/attributions`.
