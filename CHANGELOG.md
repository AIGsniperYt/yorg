# Developer Changelog

---

## 2026-08-13

### Update 1.1 — smart follow camera + velocity in the buffer (`src/lib.rs`, `js/main.js`, `assets/`)
- **Player buffer is now 5 floats** — `[x, y, size, vx, vy]`. `step_player` stores real **measured** velocity (displacement / `dt`), so it is exactly 0 the moment input stops — the camera counts on that.
- **`player_f32_count()` export** — JS builds its `Float32Array` from Rust's own count instead of a hardcoded magic number.
- **Camera is pure presentation** — a `PIXI.Container` world translated by the camera. Time-corrected lerp (`1 - exp(-k·dt)`) on a target of `player + velocity × 0.35s`; lookahead collapses on stop, so the camera glides to rest *on* the player — no overshoot.
- **Sprite** — `assets/player.png` (32×32 pixel art from equilibrium), `nearest` filter to stay crisp at 96px, size owned by Rust (`SIZE 48`).

### Update 1.2 — world vs screen separation (`js/main.js`)
- **Spawn is world-relative** — `init_player(0, 0)`; the player data never knows a screen exists, the camera owns centering.
- **Camera = the world point at screen centre** — world translated by `screenCentre - cam`, not `-cam`; fixed the player rendering at screen top-left.
- Cam starts at `(0,0)`, so frame 1 already has the player dead-centre with no jump.

### Update 1.6 — generation: cell-grid placement (`src/lib.rs`)
- **Cell-grid approach** — the chunk is a 3×2 grid; each of the 6 objects owns one cell and jitters only inside it, biased toward a per-chunk clump centre with themed kinds (forest / rocky / mixed chunks). **Overlap is impossible by construction.**
- **The issue we face** — that guarantee has a visible cost: spacing reads as an obvious grid, which feels flat next to pure-random's organic-but-overlapping scatter. **Poisson-disc sampling** is the named upgrade path: organic spread *with* a minimum-distance guarantee and no grid look.

### Update 1.5 — sliding rectangle collision (`src/lib.rs`, `js/main.js`)
- **Push-out resolve, not reject** — `step_player` moves first, then un-overlaps along each object's contact normal (rect-vs-circle via the closest-point clamp trick). 3 resolve passes settle corners; sliding emerges naturally — the freeze+undo jam is gone.
- **Rectangle hitbox matches the slender sprite** — `HITBOX_W`/`HITBOX_H` (0.60 / 0.88 × `size`, tunable constants) make horizontal vs vertical approaches feel identical, and you hug objects instead of bouncing off an invisible bubble.
- **Flowers stay passable** (kind 2 skipped); velocity stays honest so camera lookahead still glides right.

### Update 1.4 — infinite generated world (`src/lib.rs`, `js/main.js`)
- **Chunks + deterministic derivation** — the world is a pure function of chunk coords: `generate_chunk(cx, cy)` hash-derives 6 objects/chunk from `SEED`; `sync_world(px, py)` refills the visible 3×3 ring around the player. Walk anywhere, come back — same world, no storage.
- **Scratch buffer idiom** — `static SCRATCH: Mutex<[f32; MAX_FLOATS]>` overwritten every frame: zero allocations, zero copies, infinite world for the price of one fixed buffer. JS views it via `get_scratch_ptr()` + `scratch_f32_count()`.
- **JS chunk cache** — sprites pooled per chunk in a `Map`, culled when they leave the ring; memory bounded to ~54 Graphics.
- **Lessons** — ring width is `(2R+1)²` not `(2R)²` (buffer overflow → wasm `unreachable` panic); `array[array.length]` is *append*, not *fetch* (per-frame sprite leak that killed the browser — hotfixed with a per-frame slot counter).
- Hand-placed `OBJECTS` retired.

### Update 1.3 — world objects: hand-placed scenery (`src/lib.rs`, `js/main.js`)
- **Objects are data, just like the player** — flat f32 buffer, stride 4 (`[x, y, size, kind]`), zero-copy bridge via `get_objects_ptr()`. Rust owns *what* exists and *where*; `kind` is just a number (0=tree, 1=rock, 2=flower) and JS maps number → art.
- **`object_count()` / `object_f32_count()`** — JS sizes its view and loop from Rust's own numbers; no magic constants on the JS side.
- **Presentation** — JS builds one `PIXI.Graphics` coloured-shape stub per object (green/grey/pink), positions from the buffer every frame; player renders on top.
- **Cleanup** — answered "what does stride mean?" / "why tell JS the count?" in comments; removed the unused `OBJ_*` experiment constants.

## 2026-08-13

### Update 1 — the player lives in Rust (`src/lib.rs`, `js/main.js`, `index.html`, `Cargo.toml`)
- **All player state lives on the bare-metal side** — `PLAYER: Mutex<[f32; 3]>` holds `[x, y, size]`; `init_player()` spawns, `step_player(dt, ax, ay)` integrates movement at `SPEED 240 px/s`. Rust is the powerhouse; JS is presentation only.
- **Zero-copy bridge** — JS builds a one-time `Float32Array` over `get_memory().buffer` at `get_player_ptr()`; the render loop reads position directly every frame with no allocations and no boundary crossings. PixiJS 8.19.0 (pinned jsdelivr CDN) is the presentation layer.
- **`memory` name collision (lesson learned)** — the wasm binary already exports its linear memory under the name `memory`, so a JS-facing export with that name makes wasm-bindgen fail with `duplicate export name`. The bridge export is `get_memory()`. `wasm-bindgen 0.2.127` also does not re-export `memory` on `--target web`; the explicit bridge fn is required.
- **Unit contract** — `SPEED` is bare Rust with no sprite abstraction; the unit lives in the comment (`240.0 // px/s`).
- **Asset** — `assets/player.png` (32×32 RGBA, borrowed from equilibrium) replaces the placeholder `PIXI.Graphics` circle; rendered as `PIXI.Sprite`, anchor-centred, scaled from the Rust `size` field.
- **Validation** — verified headless in chromium (SwiftShader): wasm init, Pixi canvas, ticker running, zero console errors.

### Scaffold — standing up the hybrid pipeline (`Cargo.toml`, `src/lib.rs`, `index.html`, `js/main.js`)
- `wasm-pack build --target web --out-dir pkg` pipeline works end-to-end; `src/` for the Rust engine, `js/` for presentation, `pkg/` gitignored.
- `Cargo.lock` untracked — pending decision (recommend committing for a cdylib crate).

### Docs — architecture README (`README.md`)
- Rewrote the architecture doc with clean markdown: backticked code spans, proper fenced blocks, no math-renderer-dependent syntax.