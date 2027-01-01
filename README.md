# Muscle & Tendon Explorer

Mobile-first 3D website for exploring every muscle and tendon of the human body, with
English / Traditional Chinese reading material, social-media posts grouped by myth-busting
tabs, member accounts and comments.

The full build plan lives in [`IMPLEMENTATION.md`](./IMPLEMENTATION.md).

## Status

Phases 0–8 are done and tested locally:

- [x] Vite + React + TypeScript frontend with Tailwind CSS v4 + daisyUI 5
- [x] 3D body (467 meshes) with click-to-select, symmetric highlight, camera focus
- [x] Bilingual reading panel (EN / 繁體中文) with search
- [x] Mobile bottom sheet (peek / half / full) + desktop left fixed menu
- [x] Rust Actix-Web API with SQLite (Postgres-ready), migrations, CORS, `/api/health`
- [x] Backend core: `AppError` JSON errors, CJK word counter, CORS and migration tests
- [x] Accounts: register / login / logout / `/me`, 14-day session cookie, first user is admin
- [x] Comments under all 467 parts: public list, 280-word daily meter, delete own comment
- [x] Social posts: member submit → pending → admin approve/reject → viewer tabs under all parts
- [x] DeepSeek auto-detect in `/add-post` (optional, needs `DEEPSEEK_API_KEY`)
- [x] Profile shows/deletes your comments; attributions + disclaimer footer; admin refresh
- [x] Deploy prep: Cloudflare Pages proxy (`functions/api/[[path]].js`), SPA `_redirects`/`_headers`, env templates, MIT licence

> Note: a real production deploy (Cloudflare Pages + Render + Supabase) needs live accounts/URLs and is not executed from this repo.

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

### Accounts

The first account you register becomes the admin; later accounts are members. Login is remembered
by an `HttpOnly` cookie named `sid` for 14 days. Keep `COOKIE_SECURE=false` for local http and set
`COOKIE_SECURE=true` on the live https site.

### Comments

Anyone can read comments. You need an account to post, and each account gets 280 words per day
(Hong Kong time). Chinese counts one character as one word. The live meter shows your remaining
words before you send. Deleting your comment removes it but does not give the words back.

### Social posts

Log in and open **Add a post**. Pick any of the 467 parts, choose a tab and content type, paste a
link, and submit. It starts as `pending`, so nobody else sees it yet. The first account is the
admin; open **Admin** to approve or reject it. Approved links appear under the part's tabs, and
rejected links stay hidden. Each member can submit 20 posts per day (Hong Kong time).

If `DEEPSEEK_API_KEY` is set in `backend/.env`, the form shows **Auto-detect**. It fetches the page
title/description and suggests part, tab, category, and title; you can edit before submitting.
You can also set `DEEPSEEK_API_URL` and `DEEPSEEK_MODEL` in `backend/.env` to change the endpoint/model.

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
  public/mesh_mapping.json  per-mesh metadata; also powers the /add-post part picker
  public/_redirects    SPA fallback for Cloudflare Pages
  public/_headers      cache rules (long-cache model/assets, no-cache index.html)
  public/_worker.js          Cloudflare Worker: /api/* -> Render, else static assets
  wrangler.jsonc             Worker entrypoint + assets.run_worker_first for /api
backend/               Rust Actix-Web 4 + sqlx (SQLite now, Postgres later)
  src/routes/            health, auth, comments, posts, admin, ai
  migrations/0001_init.sql   users, sessions, social_posts, comments, comment_usage
LICENSE                MIT (code); third-party asset licences listed in /attributions
```

## Deploy (Phase 8)

Deploy is manual (needs your accounts). Files in this repo are prepared for it:

1. **Supabase (Postgres)**: create a project → copy the **direct** connection string (port 5432,
   not the PgBouncer pooler on 6543) and set `DATABASE_URL=postgres://...?...sslmode=require`
   on the backend. Startup migrations need a session-level advisory lock, which the pooler can
   break. Migrations run on boot.
2. **Render (backend)**: Web Service, root `backend/`, build `cargo build --release --locked`,
   start `./target/release/muscle-api`, health check `/api/health`. Env vars:
   `DATABASE_URL`, `SESSION_SECRET` (long random), `FRONTEND_ORIGINS=https://<project>.workers.dev`,
   `COOKIE_SECURE=true`, `PORT` (Render sets), optional `DEEPSEEK_API_KEY`. Free tier sleeps (~50s cold start);
   pool is capped at 5 connections.
3. **Cloudflare Workers (frontend)**: root `frontend/`, build `npm run build`, `wrangler.jsonc`
   points `main` at `public/_worker.js` and `assets.directory` at `dist`. Env var:
   `API_ORIGIN=https://<your>.onrender.com`. `run_worker_first` makes `/api/*` hit the Worker
   before static assets, so POST is not rejected with `405`. The proxy makes `/api/*` same-origin
   so the `sid` cookie stays `SameSite=Lax`.

Local stays the same: Vite proxies `/api` to `localhost:8081`, SQLite via `backend/.env`.

## Editing content

Add or edit an entry in `shared/muscles.json`. The `meshes` array holds lowercase substrings
that are matched against the GLB mesh names (underscores are normalised, left/right are
treated as one muscle). Both sides hot-reload; no database migration is needed.

## Attributions

Model data © The Database Center for Life Science (CC BY-SA 2.1 JP) and Z-Anatomy
(CC BY-SA 4.0). Code references: [BodyExplorer](https://github.com/JohanBellander/BodyExplorer)
and [muscle-3d-site](https://github.com/25qi/muscle-3d-site) (MIT). UI: daisyUI + Tailwind
(MIT). Full list and licences are in the app at `/attributions`.
