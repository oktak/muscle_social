# IMPLEMENTATION.md — Muscle & Tendon 3D Social Site

Mobile-first website showing every part of the human muscular system (muscles + tendons) in 3D,
with bilingual (English / Traditional Chinese) descriptions, related social-media posts grouped by
tabs, a member system with comments, and a submission UI for new post links.

---

## Progress

- [x] Phase 0 — repo skeleton, assets, first 5 muscle entries
- [x] Phase 1 — 3D viewer, search, EN/中 toggle, mobile bottom sheet
- [x] Phase 2 — migrations, CORS, error handling, tests, proxy health check
- [x] Phase 3 — auth: register / login / logout / `/me`, 14-day `sid` cookie, first user admin
- [x] Phase 4 — comments + 280-word daily meter on all 467 parts
- [x] Phase 5 — social posts: submit → pending → admin approve → viewer tabs
- [x] Phase 6 — DeepSeek auto-detect + `/add-post` polish
- [x] Phase 7 — profile, admin page, attributions, empty/error states
- [x] Phase 8 — deploy prep: Pages Functions proxy, `_redirects`/`_headers`/`_routes.json`, env templates, LICENSE, README deploy steps
- [ ] Phase 8 — live deploy to Pages + Render + Supabase (manual, needs live accounts/credentials)

Current position: Phase 8 deploy prep is complete and re-verified locally (31 Rust tests pass; frontend `nvm use` → `typecheck`/`lint`/`build` pass). Review fixes: proxy `try/catch` → JSON 502 on upstream failure, `_routes.json` to keep static assets off Functions quota, JSON parse guard in `api/client.ts`, shared `RateLimiter` across Actix workers, `realip_remote_addr()` for client IP behind Cloudflare, README Supabase **direct** (port 5432) connection advice for startup migrations. Actual Cloudflare Pages + Render + Supabase deploy was not executed (needs live accounts/credentials/URLs); commit the untracked deploy files before connecting Pages git integration.

---

## 0. Locked decisions

| Topic | Choice |
|---|---|
| Frontend | Vite + React 19 + TypeScript, Tailwind CSS v4 + daisyUI 5 (**deliberate exception** to the "no npm" class rule — chosen because the 3D reference repo is React) |
| 3D | `react-three-fiber` + `@react-three/drei`, `anatomy.glb` (467 meshes, meshopt, 6.88 MB) |
| Language | English + **Traditional Chinese**, toggle persisted in `localStorage` |
| Content scope | 60–80 curated muscles/tendons; all 467 meshes stay clickable (uncurated ones show a basic "not yet written" panel) |
| Accounts | Custom auth in Rust: email + password, argon2id, session cookie (no third-party service) |
| Post adding | Any member submits → saved `pending` → admin approves → shows publicly |
| Comment limit | **280 words per user per day**, server-enforced (word-counting rule in §6.4) |
| DB | SQLite locally, Supabase PostgreSQL in production, same SQL via `sqlx` |
| Deploy | Cloudflare Pages (frontend) + render.com (Rust API) + Supabase (DB) |
| AI (optional) | DeepSeek `deepseek-flash` for auto-detect |

---

## 1. Repository layout

```
muscle_social/
├── IMPLEMENTATION.md
├── PLAN.md
├── README.md                    # how to run both sides
├── shared/
│   └── muscles.json             # single source of truth: all content EN/ZH
├── frontend/                    # Vite + React + TS
│   ├── package.json
│   ├── vite.config.ts           # alias @shared -> ../shared, dev proxy /api -> :8081
│   ├── index.html
│   ├── public/
│   │   ├── anatomy.glb          # downloaded asset (6.88 MB)
│   │   ├── mesh_mapping.json    # mesh metadata from BodyExplorer
│   │   ├── _redirects           # SPA fallback for Cloudflare Pages
│   │   ├── _headers             # caching rules for the GLB
│   │   └── _routes.json         # invoke Functions only for /api/*
│   ├── functions/               # Cloudflare Pages Functions (production API proxy)
│   │   └── api/[[path]].js
│   └── src/
│       ├── main.tsx  App.tsx  router.tsx
│       ├── i18n/                # en.ts, zh-TW.ts, LangContext
│       ├── three/               # AnatomyModel, useAnatomyScene, highlight logic
│       ├── data/                # muscleNameZh.ts (adapted, MIT), symmetry.ts
│       ├── api/                 # fetch wrapper (credentials: 'include')
│       ├── components/          # Sidebar, MuscleInfo, SocialTabs, CommentList, LangToggle,
│       │                        # SearchBox, BottomSheet, TopBar, PostCard, WordMeter
│       └── pages/               # Viewer, AddPost, Login, Register, Profile, Admin, Attributions
└── backend/                     # Rust + Actix-Web 4
    ├── Cargo.toml
    ├── migrations/              # sqlx migrations (SQLite + Postgres compatible)
    └── src/
        ├── main.rs  config.rs  db.rs  error.rs
        ├── auth/                # password hash, session create/verify, middleware
        ├── routes/              # health, auth, posts, comments, admin, ai
        └── words.rs             # the 280-word counter (unit tested)
```

---

## 2. Content model — `shared/muscles.json`

One file, imported by the frontend (bundled) and read by the backend (`include_str!`) for AI
detection. Editing content never requires a DB migration.

```jsonc
{
  "slug": "latissimus-dorsi",
  "kind": "muscle",                    // "muscle" | "tendon"
  "region": "back",                    // head_neck | chest | back | shoulder | arm |
                                       // forearm | abdomen | hip | leg | foot ...
  "meshes": ["latissimus dorsi"],      // substrings matching GLB mesh names (left/right both match)
  "name": { "en": "Latissimus dorsi", "zh": "背闊肌" },
  "summary": { "en": "...", "zh": "..." },          // 1-2 sentences, sidebar top
  "description": { "en": "...", "zh": "..." },      // anatomy, origin/insertion, action
  "training": { "en": "...", "zh": "..." },         // effective method + what causes wrong posture
  "care": { "en": "...", "zh": "..." }              // stretch / pain relief note
}
```

Authoring: all 60–80 entries are drafted in the repo, then reviewed for Chinese accuracy.
Copying the matching logic of `muscleNameZh.ts` from `25qi/muscle-3d-site` (MIT) gives free ZH
names for all 467 meshes as a display fallback.

---

## 3. 3D pipeline

1. Download assets (both verified reachable):
   - `https://raw.githubusercontent.com/25qi/muscle-3d-site/main/public/anatomy.glb`
     → `frontend/public/anatomy.glb` (meshopt-compressed, 6.88 MB, 467 separate meshes)
   - `https://raw.githubusercontent.com/JohanBellander/BodyExplorer/main/public/mesh_mapping.json`
     → `frontend/public/mesh_mapping.json` (fields: `name`, `originalName`, `isTendon`, `fmaId`,
     `bpId`, `source`)
2. `useGLTF('/anatomy.glb')` (drei wires MeshoptDecoder automatically), one `mesh` per part,
   wrapped in `Suspense` with a daisyUI progress bar / loading spinner.
3. Click detection: record `pointerdown`; on `pointerup`, if movement < 5 px → treat as click →
   R3F `onClick` raycast picks the mesh (this guard stops rotate-drags from selecting on touch).
4. Highlight: on selection, set the picked mesh **and its symmetric twin** (`symmetryKey()` strips
   `left`/`right`) to an emissive accent colour; restore previous material on deselect.
   Optional opacity slider (`muscleOpacity`) to see deeper muscles.
5. Camera: front view by default, `OrbitControls` with damping, `enablePan` off on touch,
   double-tap to reset. Camera flies to the selected muscle's bounding sphere when a search
   result is chosen.
6. Mobile perf: clamp `dpr` to `[1, 1.75]`, no post-processing, dispose geometries/materials on
   unmount, show a "WebGL not supported" alert on failure.

---

## 4. Frontend layout (mobile first)

### Mobile (< `lg`)
- Top bar: menu button · logo · EN/中 toggle · account icon.
- 3D canvas fills the rest of the viewport, loading bar on start.
- **Bottom sheet**, 3 snap states (peek → half → full) tapped via the handle:
  - peek: muscle name + summary
  - half/full: full description, then **tabs** (Myth buster / Misinformation / Effective
    training), then comments + word-usage meter.
- Menu button opens a daisyUI `drawer` with: search list, social links (Threads / Instagram /
  Facebook / X / website), Add-a-post, Attributions, Login/Logout.

### Desktop (`lg`+)
- Left fixed sidebar (380 px, independently scrollable), three stacked sections:
  A) search + muscle info + language toggle · B) social tabs · C) comments.
- Right: 3D canvas fills the remaining space.

### Routes (`react-router-dom`)

| Route | Page |
|---|---|
| `/` | Viewer (layout above) |
| `/login`, `/register` | email + password forms |
| `/add-post` | URL form: muscle (pre-filled from current selection, searchable), tab, category, note, **Auto-detect** button |
| `/me` | profile: my comments, delete own comments, remaining words today, logout |
| `/admin` | pending post queue (approve / reject), visible only to `role=admin` |
| `/attributions` | Part 5 credits + licence text + medical disclaimer |

### daisyUI components used
`drawer`, `tabs`, `collapse`, `card`, `btn`, `input`/`textarea`, `badge`, `join`, `modal`,
`avatar`, `menu`, `tooltip`, `progress`, `table`, `alert`, `loading`.

### Two taxonomies (both appear in the spec)
- Sidebar **tabs** = editorial angle: `myth` · `misinfo` · `effective`.
- Add-post **category** = content type: `training` · `stretch` · `pain_relief` · `healing`,
  shown as a badge and usable as a filter.

---

## 5. Backend (Rust / Actix-Web 4)

**Crates**: `actix-web`, `actix-cors`, `sqlx` (`runtime-tokio-rustls`, `sqlite`, `postgres`,
`chrono`, `migrate`), `argon2`, `serde`, `serde_json`, `tokio`, `tracing` +
`tracing-subscriber`, `dotenvy`, `reqwest` (rustls — for DeepSeek + Open Graph fetch), `uuid`
(v4 stored as TEXT), `thiserror`.

`sqlx` with **runtime queries** (no compile-time `query!` macro) so the build never needs a live
database, and one codebase runs SQLite and Postgres. Migrations run at startup with
`sqlx::migrate!()`.

### Schema (portable SQL — TEXT timestamps, TEXT uuid ids)

```sql
users(id PK, email UNIQUE NOT NULL, password_hash NOT NULL, display_name NOT NULL,
      role DEFAULT 'member', created_at NOT NULL)
sessions(token PK, user_id FK, created_at, expires_at)          -- expires in 14 days
social_posts(id PK, url, platform, title, muscle_slug, tab, category, note, lang,
             submitted_by FK, status DEFAULT 'pending', created_at, reviewed_by, reviewed_at)
comments(id PK, muscle_slug, user_id FK, body, word_count, created_at)
comment_usage(user_id, day, words, PRIMARY KEY(user_id, day))   -- day = YYYY-MM-DD, Asia/Hong_Kong
-- indexes: social_posts(muscle_slug, status, tab), comments(muscle_slug, created_at),
--          sessions(expires_at)
```

### Endpoints

| Method | Path | Who | Notes |
|---|---|---|---|
| GET | `/api/health` | public | `{status, db, version}` — Render health check |
| POST | `/api/auth/register` | public | email + password + display_name → creates session, sets cookie |
| POST | `/api/auth/login` | public | → sets cookie |
| POST | `/api/auth/logout` | member | deletes session row, clears cookie |
| GET | `/api/auth/me` | member | profile + today's usage |
| GET | `/api/posts?muscle=&tab=` | public | approved only; all moderation states use `/api/admin/posts` |
| POST | `/api/posts` | member | url, muscle_slug, tab, category, note → `pending` |
| GET | `/api/admin/posts?status=pending` | admin | queue |
| POST | `/api/admin/posts/{id}/review` | admin | `{action: approve\|reject}` |
| POST | `/api/ai/detect` | member | `{url, text?}` → `{muscle_slug, tab, category, title, confidence}` |
| GET | `/api/comments?muscle=` | public | newest first |
| GET | `/api/comments/mine` | member | own comments, newest first |
| POST | `/api/comments` | member | enforces daily word budget |
| DELETE | `/api/comments/{id}` | owner/admin | returns updated usage |
| GET | `/api/usage` | member | `{day, used, limit, remaining}` |

### Auth flow
`argon2id` hash (default params) → 32-byte random session token (hex) stored in `sessions` →
`Set-Cookie: sid=…; HttpOnly; Path=/; SameSite=Lax; Secure`. Middleware `require_session` /
`require_admin` resolve the user into request data. Basic in-memory rate limits:
10/min per IP on login+register, 10/hour per user on `/api/ai/detect`. Post submits are
DB-counted at 20/day per user and return `429` + `{error, remaining}`.

The first registered user is promoted to `role=admin` (documented in the README).

### 6.4 Word counting rule (server authoritative, mirrored in a TS helper for the live counter)

```
count_words(s) = sum over s.split_whitespace():
   token contains CJK (U+3400–U+9FFF, U+F900–U+FAFF) → number of CJK chars in it
   otherwise → 1
```
Examples: `great deadlift tip` = 3, `背闊肌訓練重點` = 7.
`POST /api/comments` rejects with `429` + `{error, remaining}` when the comment is longer than
today's remaining budget; the UI shows a daisyUI `progress` meter of `used/280`. Deleting a
comment removes it from the list but does not refund the words used that day.

### Auto-detect
Backend fetches `og:title` / `og:description` / `og:image` (graceful fallback when blocked), then calls
DeepSeek `deepseek-chat` (JSON object mode) with a prompt listing curated muscle slugs (EN + ZH),
the 3 tabs and the 4 categories. If `DEEPSEEK_API_KEY` is unset the endpoint returns `503` and
the UI hides the button — manual selection always works. `/api/health` reports `"ai": true/false`.

---

## 7. CORS and how each environment talks to the API

Three environments, three answers. Getting this wrong is the classic `Failed to fetch` /
`403` cookie bug.

### 7.1 Development (localhost) — Vite dev proxy  ✅ primary approach
`npm run dev` serves the frontend on `http://localhost:5173`; the Rust API runs on
`http://localhost:8081`. They are **different origins**, which triggers CORS. Avoid it entirely
by letting Vite forward the calls:

```ts
// frontend/vite.config.ts
server: {
  proxy: {
    '/api': { target: 'http://localhost:8081', changeOrigin: true }
  }
}
```

The browser only ever sees same-origin `/api/...` requests → **no CORS preflight, no
SameSite cookie problem**, and the session cookie is first-party.

### 7.2 Development fallback / direct calls — explicit CORS allow-list
Needed if you ever call `http://localhost:8081` directly (e.g. testing with curl, Postman, or a
second frontend dev server):

```rust
// backend/src/cors.rs — origins come from FRONTEND_ORIGINS (comma-separated)
let mut cors = Cors::default();
for origin in origins { cors = cors.allowed_origin(origin); }
cors.allowed_methods(["GET", "POST", "DELETE", "OPTIONS"])
    .allowed_headers([header::CONTENT_TYPE, header::COOKIE])
    .supports_credentials()                      // required for cookies
    .max_age(3600)
```

Rules to remember:
- Never use `allowed_origin("*")` together with `supports_credentials()` — browsers reject it.
- The backend must answer `OPTIONS` preflight (Actix does this automatically once `Cors` is
  registered as middleware **before** the app data / routes).
- `FRONTEND_ORIGINS` env var holds the allowed origins, comma-separated (include
  `https://<project>.pages.dev`); on Render it must be set for the direct-CORS fallback.

### 7.3 Production (Cloudflare Pages → render.com) — Pages Functions proxy
Different *sites* (`*.pages.dev` vs `onrender.com`), so a plain fetch would need
`SameSite=None` cookies + credentialed CORS. Instead, a tiny passthrough keeps everything
same-origin:

```
frontend/functions/api/[[path]].js
  → fetch(`${API_ORIGIN}/api/...`, { method, headers, body })   // API_ORIGIN = Pages env var
  → stream the response back, copying Set-Cookie headers; JSON 502 on upstream failure
```

The browser calls `/api/...` on its own domain → `SameSite=Lax`, no CORS at all, and the Render
URL stays hidden. `public/_routes.json` limits Functions to `/api/*` so static files stay on the
free Pages request quota. The same file works for the dev preview (`wrangler pages dev`) if ever needed.

**Fallback (documented alternative):** skip the proxy and use §7.2 CORS with
`allowed_origin("https://<project>.pages.dev")`, plus session cookies
`SameSite=None; Secure` so the browser sends them cross-site.

### 7.4 Quick matrix

| Environment | Frontend origin | API origin | Mechanism | Cookie |
|---|---|---|---|---|
| Dev | `localhost:5173` | `localhost:8081` | **Vite proxy `/api`** (CORS allow-list as fallback) | `SameSite=Lax` |
| Production | `xxx.pages.dev` | `onrender.com` | **Pages Functions proxy** (CORS allow-list as fallback) | `SameSite=Lax` behind the proxy / `SameSite=None; Secure` for direct CORS |

---

## 8. Deployment

**Environment variables (backend)**: `DATABASE_URL`, `SESSION_SECRET` (unused by auth today;
sessions are opaque random tokens), `FRONTEND_ORIGINS` (comma-separated),
`PORT` (Render sets this), `COOKIE_SECURE` (`false` locally, `true` on https),
`DEEPSEEK_API_KEY` (optional), `DEEPSEEK_API_URL`/`DEEPSEEK_MODEL` (optional overrides), `RUST_LOG`.
**Environment variables (Pages)**: `API_ORIGIN` (e.g. `https://muscle-api.onrender.com`).
`VITE_API_BASE` in `frontend/.env.example` is unused — `api/client.ts` always calls `/api` through the proxy.

**Cloudflare Pages**: root `frontend/`, build command `npm run build`, output `dist`,
`public/_redirects` = `/*  /index.html  200` (SPA fallback), git-integration deploy on push.
`public/_headers` gives long-cache to `/anatomy.glb` and no-cache to `index.html`;
`public/_routes.json` invokes Functions only for `/api/*`.

**render.com**: Web Service, root `backend/`, build `cargo build --release --locked`,
start `./target/release/muscle-api`, health check `/api/health`. Note: the free instance sleeps
(~50 s cold start); keep the sqlx pool `max_connections` ≤ 5.

**Supabase**: create project → copy the **direct** connection string (port 5432, not the pooled
6543 string) into `DATABASE_URL` (`…?sslmode=require`) → migrations run automatically on boot
and need a session-level advisory lock that a transaction pooler can break. SQLite stays for local dev —
same code, driver chosen by the URL scheme (`sqlite:` vs `postgres:`). If SQLite is ever wanted
in production it requires a Render paid plan + persistent disk, otherwise data is wiped on
redeploy.

**AI cost** (checked at api-docs.deepseek.com): `deepseek-flash` ≈ $0.15/M input, $0.60/M
output (off-peak). One detection ≈ 1,800 in + 100 out ≈ **$0.0003** → ~3,000 auto-detects per
US$1 (~HK$7.8 / ¥2.2 per 3,000 calls).

---

## 9. Build phases (each ends with a check you can see)

| # | Phase | Done when |
|---|---|---|
| 0 | Repo skeleton, git init, download assets, write first 5 muscle entries | `npm run dev` shows the 3D body; `cargo run` answers `/api/health`; Vite proxy reaches the API |
| 1 | 3D viewer: click, symmetric highlight, search, sidebar info, EN/中 toggle, mobile bottom sheet | Click a muscle on a phone and read it in both languages |
| 2 | Backend core: sqlx migrations, CORS/proxy config, error handling | `cargo test` passes; health check reachable through the Vite proxy |
| 3 | Auth: register / login / logout / me, session cookie, admin seed | Register, log out, log back in; first user is admin |
| 4 | Comments + 280-word daily meter | Post comments until the meter hits 0; next day resets |
| 5 | Social posts: submit → pending → admin approve → tabs on the viewer | A Threads link appears under "Misinformation" after approval |
| 6 | Auto-detect (DeepSeek) + `/add-post` polish (og:image thumbnails) | Paste a URL, confirm the suggestion |
| 7 | Profile, admin page, attributions page, empty/error states | All routes reachable, mobile + desktop checked |
| 8 | Deploy prep: Pages Functions + `_redirects`/`_headers`/`_routes.json`, env templates, README, licence text | Checks pass locally; commit files then run the manual Pages/Render/Supabase deploy |

**Testing**: `cargo test` (31 Rust tests now) for word counting (EN/ZH/mixed), auth, moderation
and both budgets; `tsc --noEmit` + `npm run lint` + `npm run build` for the frontend; manual
browser check after every phase; save with git before each big phase.

---

## 10. Attributions (own page `/attributions` + footer link)

| Asset / code | Source | Licence |
|---|---|---|
| Anatomy meshes | BodyParts3D, © Database Center for Life Science — https://dbarchive.biosciencedbc.jp/en/bodyparts3d/download.html | CC BY-SA 2.1 JP |
| Anatomy meshes | Z-Anatomy (Gauthier Kervyn) — https://github.com/Z-Anatomy/Models-of-human-anatomy | CC BY-SA 4.0 |
| `anatomy.glb`, picking code, ZH names | https://github.com/25qi/muscle-3d-site (UI reference: https://vector-3d-muscle.pages.dev/) | MIT (code) / CC BY-SA (assets) |
| `mesh_mapping.json`, viewer patterns | https://github.com/JohanBellander/BodyExplorer (demo: https://johanbellander.github.io/BodyExplorer/) | MIT (code) / CC BY-SA (assets) |
| UI kit | daisyUI + Tailwind CSS — https://daisyui.com/llms.txt | MIT |
| 3D runtime | three.js, @react-three/fiber, @react-three/drei | MIT |
| AI | DeepSeek API | usage billed per token |

CC BY-SA is share-alike: the attribution page states the source, links the licences, and notes
that colours/highlights are modified — required for this use.

**Medical disclaimer**: shown on `/attributions` and in the footer — educational content, not
medical advice.

---

## 11. Known limitations (decided on purpose)

1. **No embedded Threads/Instagram/X players** — those platforms need their own JS/API keys.
   Posts are link-cards (platform icon + fetched title/thumbnail) opening in a new tab.
2. **No email verification in v1** — sending mail needs an external provider/account, which the
   project rules avoid. Email format is validated; add-on later if wanted.
3. **Comments are unmoderated but deletable** (author or admin); deleting does not refund the
   day's words. Add an admin "hide" flag later if spam appears.
4. **Chinese content needs human review** — drafted in-repo, corrected by the owner; the JSON
   file makes editing a plain-text job.
5. **Cloudflare Pages free + Render free**: the API sleeps after idle, first click may take
   ~50 s (documented in the README).
6. **Dev CORS**: never call `http://localhost:8081` from the browser directly without either the
   Vite proxy or the explicit allow-list in §7.2 — see §7 for the full matrix.
7. **Auto-detect needs a key**: set `DEEPSEEK_API_KEY` in `backend/.env` to show the button.
   Without it the button stays hidden and manual selection still works for all 467 parts.
