# RAN.01 ON FILM — the deep-dive reading, then the fixes

A hand-off prompt, not a tracked file: this is what the next session is
asked to run. It carries its own context on purpose — read it and start
at Step 1. Nothing here re-decides anything already decided; the plan and
its first pass are already in the repository at
**`docs/roadmap/v0.3-0.9.md` §ON FILM, RAN.01 — the reading of the
gameplay recordings, and the fixes they size (opened 2026-12-07)**. Read
that section first: it is the authority. **This file is the one document
allowed to name the recordings by path** — a repo file may name them only
as `$LL_FILMS/…` (docs/provenance.md), so when you move anything from
here into the repo, rewrite those names.

## 0. State at hand-off

- Tip: `bb20aa4 docs[repo][films]: plan the reading of RAN.01's playthrough films`.
  Before it: `1e4a136`, `15fc8b4` (RAN.01's acceptance close-out), `853ea94`
  (its accept recipe), `c194bf1` (its catalog entry). `git status` is empty.
- v0.3's scope is **met and green-tested**; the `v0.3` **tag** and the
  window-verified feel are the user's and are still outstanding. Do not
  tag. Do not "verify the feel" by running the game and pronouncing.
- Everything the RAN.01 work order asked for is done (see the acceptance
  section in `docs/roadmap/v0.3-0.9.md`). This is the next piece of work,
  and it was opened by the user on 2026-12-07: *"prepare plan of deep dive
  analysis of RUN gameplay recoring, after that implement fixes"*.
  The plan is written. **The next session runs Pass B and the fixes.**

## 1. The corpus (measured with `ffprobe`, 2026-12-07 — re-check if suspicious)

Root: `/home/aizy/Projects/LL_RECOMPILE/reference/video/` = `$LL_FILMS`.

| Recording | What it is | Length |
|---|---|---|
| `levels/RAN.01.mkv` | **PRIMARY.** Dedicated capture of the level: 1280×720 h264 **60 fps**. Ends mid-ride — it never reaches the level's end. No `.description`/`.info.json` (nothing in `levels/` has any) | 403.888 s |
| `zax37/RAN.01.mkv` | **SECOND PLAYTHROUGH**, and the only one that ENDS the level. 640×480 h264 **25 fps**. YouTube `HGmAqEa5FpQ`, "Let's play with Zax37: Lew Leon (Leo the Lion) PL — Dwa Tygodnie w Balonie" (the level's own title, "Two Weeks in a Balloon"), 2011-01-26; its `.description` is "8:30 = EPIC! ; D" | 532.061 s |
| `OvbbJTmp79I.mkv` | `OvbbJTmp79I`, "Lew Leon ( Leo the Lion ) - DOS (Playthrough)", 720p60, **no chapter marks**. Corroboration only | 20 389 s |
| `xPiXBmPEdXg.mkv` | the same LP series' first episode, 640×480 | 414.8 s |
| `ladder-DomCTOtx2rg.webm` | ZARIA's world. Ruled out; listed so nobody re-rules-it-out | ~27 s |

The `levels/` folder also holds every other chapter (ZARIA.01/02, ENA.03,
ENA2, LONA.05, SADES.06, KARA.07, KADMAR.07, KADMAR2, TUNGA.11/2.12, the
ENDING, the MENU clips) — future levels' readings will use them the same
way. `zax37/` has the matching LP episodes with `.description` files.

## 2. Pass A — already measured (do not re-measure; extend)

Method used: `ffmpeg -vf "select='gt(scene,0.35)',metadata=print:…"` for
hard cuts, then contact sheets (`-vf fps=1/4,scale=320:-1` + `tile=`) and
1–10 fps windows over the hits. Scratch lives in `/tmp/opencode/ran-film/`
(not tracked; expect it to be gone — the recipes are in the plan section).

Findings on the primary:

- **0–2.5 s is gameplay of the PREVIOUS level** (ZARIA.02: brick cave, the
  lion walking), then black ~3–8.5 s, then the chapter card "RAN / two
  weeks in a balloon" ~8.5–28 s, first RAN gameplay frame ≈**28.5 s**.
  So the card is a level-entry card held ~20 s after a black fade.
- **≈3.5 s after that first frame the player is in the balloon.** At 31.5 s
  he is standing on the ground beside it, at 33 s riding, at 38–44 s beside
  it again: landings and re-boardings within seconds of each other.
- **The level is played in the balloon** from first frame to last; no
  sustained on-foot stretch anywhere in 6:43.
- Hard cuts (scene score 1.0): 51.000, 66.017, 162.500, 172.617, 177.917,
  191.000 s; weaker: 275.85, 282.167. **The event at ~165–185 s**: a red
  geyser at ~165, at 168–172 the balloon lying HORIZONTAL with a white
  smoke puff, the lion falling away from it, black full frames at 170,
  175, 181, a bird crossing a black frame at ~177, and **riding again at
  ≈182 s** — i.e. a gap of ~12–14 s between landing and the next flight.
- The HUD carries a **magenta balloon disc top-left** (over the lion-face
  strip and the green meter) for the whole ride; a red digit "4" sits at
  the lower-left, unchanged at 28.5 s and 34 s (likely lives).
- The primary's last second is still gameplay.

Findings on the second playthrough:

- 0–20 s title/menu, 20–50 s the END of another level (brick cave, then
  orange dunes and a pyramid — not RAN's purple night desert), the "RAN /
  two weeks in a balloon" card at ≈56–57 s, RAN gameplay with the HUD from
  ≈61 s onward — and at ≈61 s he is falling onto the balloon.
- **It ends the level without ever leaving the balloon**: green landscape
  with trees and a waterfall ≈504–511 s, then the level's own film —
  balloon above a cloud sea with a green biplane crossing (≈514–522 s), a
  castle on a hill with a waterfall (≈525–527 s), the lion in the basket
  against a sunset (≈528–529 s) — then the NEXT chapter's card "KARA /
  magiczny zamek" at ≈532 s. (That the next card is KARA's is the game's
  own order; it does NOT settle RAN.01's stage number, still owed to the
  JUNCTION reading.)

## 3. What the records say that this engine has never read (found 2026-12-07 — verify, then fix)

From the `LEW.MOV` text in `LEW.RAN` (HD ANIMACJE) and its cooked mirror
in `assets_cooked/ran-01/manifest.ron`:

```
[A_GO_TO_BALON_R]  BY_X|CHECK_LN  G=400,0 T=90,90   A_GO_BALON(1)=K_GEN3
[A_GO_TO_BALON_L]  BY_X|CHECK_LN  G=400,0 T=90,90   A_GO_BALON1(1)=K_GEN3
[A_LADOW]          …                                A_GO_BALON(1)=K_GEN3   <-- the landing chains BACK into the inflation
[A_GO_BALON]       46 rows × 400 ms  = 18.4 s of inflation
[A_START_LAD1]     F=0,1000 T=1,90  (the descent);  A_START_LAD2(1)=K_GEN3
```

So **the ride is a cycle, not a run**: flight → a popped balloon's
`K_GEN2` → the descent → the set-down → *its own transition back into the
18.4 s inflation* → flight. The film's ~12–14 s gap between the event at
~170 s and the next flight at ~182 s is that inflation; the "two weeks in
a balloon" is the cycle. Two places in the engine say otherwise, and both
are the fix:

- `load_balloon_ride` (`crates/ll_game/src/lion.rs`) accepts a **linear**
  chain only: stand → wear → walks → boarding → flight → landing →
  set-down → back to the stand via `AC_BREAK_NEXT`. `[A_LADOW]`'s own
  `K_GEN3 → A_GO_BALON` edge is read by nothing; `Ride` is a fixed
  phase list and `GettingOff` is terminal.
- `call_balloon` refuses when `ride_used` ("A balloon he reached and
  boarded is spent: the record places it once"), and boarding takes the
  placement out of the world (`take_ride_boarded`). The cycle needs the
  balloon to stay his and the chain to be re-openable — **without** the
  crown, since `[A_LADOW]` opens the next one itself.

Also open, and stated as an open question in the plan (Q1): `LEWRAN.DES`
(`$LL_FILMS`-independent, read with
`cargo run -q -p ll_cook -- cat "$LL_CD/LEO_HDD/ANIMACJE" "LEWRAN.DES" --block RAN.01`
→ `BAL_RAN,dummy,balon.mov,14520,210`) places the mount 14 500 px from
the level's own spawn (`pozycja=40,200`), and the walk is `G=400` capped
at `T=90` → ~36 s. Both films show the player riding ~3.5 s and ~5 s
after their first RAN frame respectively, and both recordings open right
after the END of another level. Do not "fix" the placement from the
films; answer Q1 by measuring where they actually open (§5, Q1) or by
saying in the record that the question is about the game's level-entry
state, not about this engine, and what was measured.

## 4. The questions (Pass B) — status, and how to finish each

The full wording is in `docs/roadmap/v0.3-0.9.md` §ON FILM, RAN.01. Status:

- **Q0 clock calibration — mostly answered, finish it as a stated rule.**
  The engine's physics is time-based (`PHYS_DT` = 120 Hz, `--script`
  durations are seconds), so film seconds and engine seconds are the same
  unit; the 60 fps capture is not a 60 Hz engine. What is still owed is
  the confirmation measurement: pick a period BOTH sides write from one
  record (a geyser/volcano `BY_TIME` cycle, a cloud drifting past a fixed
  feature) and measure it in the primary, then record the agreement —
  and the number — in the section.
- **Q1 where the first ride opens — OPEN.** Use §5's displacement
  measurement, plus the landmarks (the red geysers at ~165 s and ~372 s,
  the rock-and-waterfall at ~166/268/332/402 s) to say how far the
  primary's player travelled and therefore whether he opened at the left
  edge or at the mount. Answer either with a number or with a stated
  "not this engine's question", citing the measurement.
- **Q2 is the ride one-shot — ANSWERED: no, it is a cycle** (§3). Finish
  by implementing it (Step 2) and pinning it.
- **Q3 the ~165–185 s event — OPEN.** Measure at 20 fps: what popped the
  balloon (a `BAL`'s own `A_DEAD` row, a bird's `damage=100`, or nothing
  — i.e. the player's own descent). Then check the engine's behaviour for
  the same situation.
- **Q4 flight length — OPEN, but bounded by the records**: cap `T=90,90`,
  so a flight is at most 90 px/s ⇒ crossing 28 880 px is ~5.5 min of
  flight; the primary is 6:43 of play. Say whether the film's rate matches
  90 px/s (§5) — that is also the Q0 cross-check.
- **Q5 does the level end while riding — ANSWERED at the film level: yes**
  (second playthrough). Engine side: untested. A ride route to the far
  face is owed to `scripts/recipes/ran-01.sh` whatever the code says,
  because it is the route the game's own recordings take.
- **Q6 the ending film vs the bundle — OPEN.** Compare the film's decoded
  frames (the `ran` film the cook reads with `--reference "$LL_CD"`,
  `films: [(name: "ran", role: "level_end")]`) shot by shot against
  514–529 s. A film carried but never matched is exactly what a
  recording is for.
- **Q7 the balloon disc in the HUD — OPEN.** Crop the top-left corner in
  both, see whether it changes on loss/regain; relate it to the belt's
  six named parts (`docs/asset-pipeline.md` §The interface digits are one
  font). This is about what the belt's parts MEAN.
- **Q8 sky traffic vs the 190 loaded animals — OPEN.** Track one cloud and
  one bird across 30 s in both recordings against the `creatures alive:
  190` load line; separate animals from `ANIBACK` backdrop cells.
- **Q9 the card hold — measured (primary: black ~5 s + card ~20 s), answer
  expected to be a dated note**, since playability outranks faithfulness
  here and our hold is a design choice; write theirs down and say why we
  keep ours.

## 5. A ready measurement tool (used for Pass A, use it for Q0/Q1/Q4)

Film displacement by self-correlation of the scrolling picture: the
foreground layer scrolls at 100% (`backdrop drift (authored speed): …
plan1 100%/100%` in every load line), so a horizontal cross-correlation
between frames *is* the player's displacement, in pixels of the capture.

```sh
V=$LL_FILMS/levels/RAN.01.mkv           # 60 fps, so 1 film frame = 1/60 s
ffmpeg -ss T0 -to T1 -i "$V" -vf "crop=800:200:0:420" -frames:v N f_%03d.png
```

then in Python (numpy + PIL, both present): convert to greyscale, take a
vertical band of columns, and find the integer shift maximising correlation
between consecutive frames; `shift × 60 / Δt` is px/s in the capture. To
turn capture px into world px, compare against this engine's own numbers:
the flight's `T=90,90` is the ceiling, and the picture's own scale (the
lion is `BODY_HALF=32` wide in the engine) calibrates the ratio. Beware
the repeating `main_back` tile (3 200 px): keep each correlation interval
short enough that the shift stays unambiguous.

For the engine side always run deterministic: `--seed 0 --mute --assets
$COOKED_BUNDLE --spawn x,y --steps N --script "…"` with `RUST_LOG=info`;
the script verbs are `w a W A i j u d e x t` (`crates/ll_game/src/inputs.rs`)
— `w`/`a` walk, `u`/`d` are the up/down keys the ride steers by, `i` is
nothing-held, and one script unit is one second (120 physics steps).

## 6. The fix work order

Suspects, in the order the evidence ranks them (none decided beyond Q2,
which §3 settles on the records):

1. **The cycle** (`feat[game][lion]`): read `[A_LADOW]`'s own continuation
   edge; let the landing re-open the chain at the balloon; keep the
   balloon in the world instead of consuming it; drop or re-found
   `ride_used`. Write the law in `docs/engine-conventions.md` §The balloon
   ride runs as the chain of states the lion wrote (it currently states the
   one-shot reading — a docs law this change contradicts, so the why goes
   there and a dated `docs/JOURNAL.md` entry with it). The existing
   `ran-01-ride` route's anchor WILL change (it currently ends at "the
   ground answers and he steps out") — that is allowed only as a stated,
   dated change with the reason in the commit body, and `lion::tests::the_ride_runs_the_chain_his_own_states_author`
   must gain the cycle's own pins.
2. **Q3's answer**: whatever pops the balloon in the film vs whatever pops
   it here (the ride's flight latches on any popped balloon's `K_GEN2`).
3. **The ride-to-the-far-face route** added to `scripts/recipes/ran-01.sh`
   (`test[harness][ran-01]`), with its anchor — the route the recordings
   take, and the proof the edge answers while riding.
4. **Q6/Q7/Q8** — probably dated notes, possibly one small fix each.
5. Q9 and Q1: notes.

Grammar for every one of them (AGENTS.md, and the plan section repeats it):
`type[area][part…]: subject`, subject ≤72 chars, first word lowercase
imperative; `refactor` only if behaviour is unchanged; any behaviour
change carries its verification recipe (`--script`/`--shot` commands and
their outcome) in the commit body. **Never hand-edit `assets_cooked/`** —
re-cook with `ll_cook`. No invented CLI flags (`Args` in
`crates/ll_game/src/config.rs` is the truth). A clean cook has no `warn`
lines. A record a change overrides is cited in the code comment and in the
docs, never quietly dropped. The size ratchet moves only with
`./scripts/size.sh record` and the reason in the commit. During the work
run the targeted tests plus `LL_CD=$HOME/Projects/LL_RECOMPILE/LL_CD ./scripts/golden.sh check`
and the touched recipes; the full `cargo test --workspace` at the end.

## 7. Gates, as they stood at `bb20aa4`

```sh
cargo fmt --all -- --check
cargo test -q --workspace                                # 598 passed, 0 failed
cargo test -q -p ll_game --lib -- --test-threads=1       # 455 passed (windowed pins included)
cargo clippy -q --workspace --all-targets                # 0 findings
LL_CD=$HOME/Projects/LL_RECOMPILE/LL_CD ./scripts/golden.sh check   # all anchors byte-identical
LL_CD=$HOME/Projects/LL_RECOMPILE/LL_CD ./scripts/accept.sh check   # all accept recipes checkd
./scripts/refs-check.sh                                  # every citation in 136 files resolves
./scripts/size.sh check                                  # within budget
```

Note: windowed lib tests **skip** under parallel load — a filtered or
parallel "green" can be vacuous; use `--lib -- --test-threads=1` to
exercise them.

## 8. Definition of done

1. Q0–Q9 answered **in** `docs/roadmap/v0.3-0.9.md` §ON FILM, RAN.01,
   under the plan, each with its measured numbers and the records or films
   it leans on; a question that changes nothing says so, with the
   measurement.
2. The cycle fix and any others implemented as separate, green commits with
   their laws in the topic docs and their pins in tests; the changed
   `ran-01-ride` anchor re-recorded with its reason; the new ride-to-the-
   edge route added and green.
3. A dated `docs/JOURNAL.md` entry for the reading and the fixes.
4. Every gate above green at the tip; `git status` empty; **this file
   deleted** when its work is finished, like `RAN-01-SESSION-PROMPT.md`
   was.
5. Left for the user, untouched by this session: playing RAN.01 and the
   map path (finish ZARIA.02 → next arrow → feel RAN.01), the `v0.3` tag
   (`git tag -a v0.3 …`, the user's call after playing), and
   `milestone/v0.3` (cut only when v0.4 / ENA.03 work starts).

Standing rules for this session, as before: every command from the
workspace root exactly as `AGENTS.md` writes it; work step by step, each
step green; no subagents; do not load the `lin`/`win`/`wrt` skills.
