# Bar on the Left or Right: Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** The bar can stand upright at the left or right of the screen, in the order of the Windows 10 taskbar.

**Architecture:** `Edge` gets two values and small helpers for its axis. An upright bar has its own layout function and its own compact drawing (`views/side.rs`); the code for a lying bar stays as it is. Everything else that assumes a lying bar (strip, animation, input) asks `Edge` which axis to use.

**Tech Stack:** Rust, `windows` 0.62.2, Windows Composition. No new dependency.

**Spec:** `docs/superpowers/specs/2026-12-29-vertical-bar-design.md`

## Global Constraints

- The bar at the bottom or top must look and behave exactly as before; its existing tests pass unchanged except for changed signatures.
- Default stays `Edge::Bottom`.
- Order from the top: Apps (with Start), widgets in the order of `bar.order`, Pill, Tray, Status, ShowDesktop. The islands stand together in the middle of the height, like the row of the lying bar; ShowDesktop goes to the bottom corner by the rule of the lying bar.
- Interface texts go through `tr` and exist in all 15 translated files of `crates/core/src/lang`.
- `unsafe` stays where it is allowed; nothing new runs while idle.
- Try things only with `--try` and a separate `SMOOTH_HOME`.
- Commit only if the user has asked for commits.

## Review Focus

- A short screen (1366×768 at 1.3) with many apps: nothing overlaps or leaves the screen (Task 2).
- A 12-hour clock and `100%` in a bar 40 units wide: nothing is cut (Task 3).
- Another monitor right beside the bar: only a pointer on the bar's own screen calls it (Task 5).
- Changing the edge while the settings are open: strip and islands move, settings stay open (Task 6).
- A toast while the bar is hidden: the pill comes out alone from the side, in the middle of the height (Task 4).

---

### Task 1: The edge and the reserved strip

**Files:** Modify `crates/core/src/config.rs`, `crates/platform/src/taskbar.rs`, `crates/shell/src/overlay.rs` (`reserve`, `check_strip`, `area`, `nest`).

**Produces:**
- `choice!(Edge { Bottom, Top, Left, Right })`
- `Edge::upright(self) -> bool` (Left, Right); `Edge::far(self) -> bool` (Bottom, Right)
- `Edge::inward(self) -> (f32, f32)`: Bottom `(0,-1)`, Top `(0,1)`, Left `(1,0)`, Right `(-1,0)`
- `Bar::floats(&self) -> bool`: `floating_panels || edge.upright()`
- `strip_rect(m, edge: Edge, thick: i32) -> RECT`, `strip_uncovered(work, m, edge: Edge, thick: i32) -> bool`, `Strip::set(&self, m, edge: Edge, thick: i32)` with `ABE_LEFT`/`ABE_RIGHT`

- [ ] **Step 1: Failing tests.** In `config.rs`, `the_bar_can_stand_at_a_side`: `[bar]\nedge = "left"` parses to `Edge::Left` and survives a round trip; `Bar { edge: Right, floating_panels: false }.floats()`; `edge = "middle"` falls back to `Bottom`. In `taskbar.rs`, `strips_at_the_sides`, monitor x=-1920 y=120 w=1920 h=1200, 60 thick: Left is `(-1920,120,-1860,1320)`, Right is `(-60,120,0,1320)`; uncovered for the full work area, covered for `(-1860,120,0,1320)` (Left) and `(-1920,120,-60,1320)` (Right).
- [ ] **Step 2:** `cargo test -p smooth-core config` and `cargo test -p smooth-platform taskbar`: they do not compile yet.
- [ ] **Step 3:** Implement. `area` and `nest` return the matching part at the left or right. Adapt the callers and the existing strip test to the new signatures.
- [ ] **Step 4:** Run both again: PASS.

### Task 2: Where the islands and panels go

**Files:** Modify `crates/core/src/layout.rs`, `crates/shell/src/layout.rs`.

**Consumes:** `Edge` helpers. **Produces:**
- `islands`, `popover`, `above`, `at` keep their signatures and handle upright edges

- [ ] **Step 1: Failing tests.** In `shell/layout.rs`:
  - `an_upright_bar_has_the_order_of_windows`: for Left and Right, all islands, 1920×1080: kinds in the order of Global Constraints; without ShowDesktop the space above and below is equal; ShowDesktop ends at `h - MARGIN`.
  - `an_upright_bar_fits`: 1920×1080, 1366×768, 1050×590 with 30 tasks: no overlaps, all inside, Apps, Pill and Status are present.
  - `popovers_clear_an_upright_bar`: sizes as in the test for both edges; at least 10 units from every resting island, inside the margins.
  - `menus_and_tips_open_inwards`: `above` and `at` stay clear of the bar for points at the top, middle and bottom.
- [ ] **Step 2:** `cargo test -p smooth-core layout`, `cargo test -p smooth-shell layout`: FAIL.
- [ ] **Step 3:** Implement with the existing `row` along the height. Reuse the rule that drops the widgets furthest from the pill until `min(4, n)` apps fit; `ctx.apps` comes from the height. An island's thickness and the line it sits on are those of the lying bar. `grown` is ignored when upright. A wide pill (`Pill::Toast | Shot | Code`) keeps to the edge and grows inwards. A popover is centred on `from.cy()` and clamped.
- [ ] **Step 4:** Run again: PASS. Sizes of upright islands come from Task 3; do both before judging.

### Task 3: The compact look

**Files:** Create `crates/shell/src/views/side.rs`; modify `views/mod.rs`, `views/bar.rs` (dispatch, `pub(super)` helpers), `render.rs`.

**Produces:** `side::size(st: &State, sh: &Shared, ctx: Ctx, i: Island) -> (f32, f32)`, `side::draw(ui: &mut Ui, i: Island)`, called by `bar::size`/`bar::draw` when `edge.upright()`; `side::wide(p: &Pill) -> bool`. `render` accepts `edge=left|right|top`.

Content, 40 wide (pill 46), stacked and centred:

| Island | Shows |
|---|---|
| Apps | mark, then icons in slots of `SLOT`; the dot is an upright stroke at the screen edge; "more" last |
| Tray | pinned icons in slots of 32, then `+n` |
| Status | weather sign and degrees · microphone, camera, network, sound, battery and its percentage · time, short weekday, day of the month |
| Memory, Cpu, Disk | gauge and percentage (`Free`: free bytes) |
| Network | ↓ and ↑, each with its rate below |
| Ai | rings; percentages below them unless `Detail::Rings` |
| Github | sign and today's number |
| ScreenTime | up to 3 icons and the span |
| Wallpaper | round picture |
| ShowDesktop | its icon |
| Pill | Idle: dot; Media: cover and wave; Timer: ring and countdown; Agents: icon and count; Volume: sign, upright level, percentage; Next: calendar and minutes |
| Pill, wide | Toast, Shot, Code: the drawing of the lying bar, unchanged |

- [ ] **Step 1: Failing tests** in `side.rs`: `everything_is_slim` (each island, 24 h and 12 h, 100% battery and load, languages en, de, ru, ja: width is 40, or 46 for the pill, and every measured text fits); `the_same_buttons` (Start, each app with `drag`, Weather, Quick, Home exist upright too); `news_is_wide` (Toast, Shot, Code are wider than 46).
- [ ] **Step 2:** `cargo test -p smooth-shell side`: FAIL.
- [ ] **Step 3:** Implement with a `Stack` like `Flow` that goes down. A text too wide is measured and set smaller, not below 9.5; a 12-hour clock breaks at the space.
- [ ] **Step 4:** Tests PASS. Render `bar` with `edge=left` and `edge=right`, dark, light, and `de`; look at each picture. Render `bar` without `edge` before and after the change: identical files.

### Task 4: Movement

**Files:** Modify `compose/src/parts.rs`, `compose/src/play.rs`, `compose/src/glass.rs`, `shell/src/surface.rs`, `shell/src/overlay.rs`.

**Produces:** `Lens::attach(&self, v, reach, max, upright: bool)`; `hop(v, by: (f32, f32), time)`, `dip(v, by: (f32, f32), on)`, where `by` has one component that is not 0; `Glass::lift(&self, by: (f32, f32), on)`; `Page::carry(&self, key, along: f32, upright: bool, k: f32)`; `Overlay::along(&self, st, x, y) -> f32`.

- [ ] **Step 1:** Change these to use the axis; directions come from `edge.inward()`. Pictures grow, hop and stand on the side towards the screen edge.
- [ ] **Step 2:** `Overlay`: `carry` measures distances along the bar and moves it out sideways; `touched`, `lift`, `magnify`, `lens_to`, `to_the_edge`, the thread in `mask`, the anchors of new surfaces and `pop_in` follow the edge. The glow is 150×620 when upright. A pill that is out alone, and an island that is held, move along y. `grows_from` and the popover test use `bar.floats()`.
- [ ] **Step 3: Tests** in `overlay.rs`: extend `floating_panels_leave_their_islands_in_place` with both upright edges; put the thread's rectangle in `thread(edge, w, h, strip) -> (i32, i32, i32, i32, i32)` and test it for all four edges.
- [ ] **Step 4:** `cargo test -p smooth-compose` and `cargo test -p smooth-shell`: PASS.

### Task 5: The pointer

**Files:** Modify `shell/src/app.rs` (`depth`, `along`, `open`), `shell/src/acts.rs:59`, `shell/src/input.rs` (`at_the_edge`, `moved`, `point`, `drag_app`, `drag_island`).

**Consumes:** `Bar::floats`, `Overlay::along`. **Produces:** `depth_from(edge: Edge, m: (i32, i32, i32, i32), at: (i32, i32)) -> i32`; `core::layout::reorder<K: Copy + PartialEq>(order: &[K], who: K, before: Option<K>) -> Vec<K>`.

- [ ] **Step 1: Failing tests.** `depth_from` for all four edges on a monitor at (1920, 0), 1920×1080: Left at x=1920 gives 0, Right at x=3839 gives 1. `reorder`: moving before another, and to the end.
- [ ] **Step 2:** Implement. The screen check with `monitor_at` stays. Upright, only widgets can be dragged, and only among themselves, since the rest has fixed places; dropped last, a widget goes after the last widget in `bar.order`.
- [ ] **Step 3:** `cargo test -p smooth-core layout`, `cargo test -p smooth-shell`: PASS.

### Task 6: Settings, languages, documentation

**Files:** Modify `views/settings.rs`, the 15 files in `core/src/lang`, `docs/DESIGN.md`, `CLAUDE.md`.

- [ ] **Step 1:** Four choices for "Place on the screen": Bottom, Top, Left, Right. Add `Left` and `Right` to every language, with the words Windows uses for places (vi: `Bên trái`, `Bên phải`). Replace "Maximised windows end above it" by "Maximised windows leave room for it" in the source and as key in every language; correct those translations that say "above".
- [ ] **Step 2:** `cargo test -p smooth-core i18n`, `cargo test -p smooth-shell everything_has_a_translation`: PASS. `--render settings-bar` in en, de, ru, vi: no "does not fit" that was not there before.
- [ ] **Step 3:** Describe the upright bar in `DESIGN.md` (One screen, Hiding) and `side.rs` in `CLAUDE.md`.
- [ ] **Step 4:** `cargo fmt --all --check`, `cargo clippy --workspace --all-targets`, `cargo test --workspace`: clean.
- [ ] **Step 5:** `SMOOTH_HOME=<scratch> SMOOTH_TEST=1 target/fast/smooth.exe --try` with `edge = "left"`, then `"right"`: take a screenshot of each, check that the processor time stands still when idle, and end it with `--quit` and the same `SMOOTH_HOME`.
