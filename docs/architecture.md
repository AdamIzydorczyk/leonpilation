---
type: explanation
---

# Architecture — the shape of the system

This page explains why leonpilation is shaped the way it is: four crates, what is
allowed to cross the boundaries between them, how `ll_game`'s modules group,
and how a run actually flows — process start through the boot chain, the
title card, the menu, and the level switch. It is explanation, not a task
guide: the commands to run live in the README quickstart and in
`testing-and-harness.md`; the engine laws (fixed step, letterbox, audio)
live in `engine-conventions.md` and the topic docs.

Two records frame the history without belonging here: `docs/roadmap/`
says
what each version owes the game, and the deep refactor's own record is
its commit chain in the git log (the plan phases P0–P8, 2026-11-30 →
2026-12-01; the plan file deleted itself as its last task, and was
recovered as the archived copy `docs/archive/REFACTOR-PLAN.md`). This page records
what is **true of the current tree**, and names plainly where the target
layout is still a plan.

## Four crates, and what crosses their boundaries

The workspace is a modular monolith: one program with clear internal
boundaries, not a distributed system. The crates are compile-time
libraries — the only things that run are the two binaries built from them,
`ll-cook` (from `ll_cook`) and `ll-game` (from `ll_game`). So the
container-style reading of the diagram below is deliberate but must be
qualified: what genuinely crosses a boundary at **runtime** are two data
formats and one API — the cooked bundle (`manifest.ron` + PNGs, the `.IS`
films riding it byte-for-byte) and, only as the documented fallback when
a bundle is missing, the raw tree's files; and the renderer port. The
crate arrows for
`ll_format` are build-time dependencies.

```mermaid
flowchart LR
    DATA["data - the read-only original game tree"]
    subgraph ws ["the leonpilation workspace"]
        LLF["ll_format - parsers for the legacy formats"]
        COOK["ll_cook - offline conversion, the ll-cook binary"]
        RENDER["ll_render - wgpu renderer, no game knowledge"]
        GAME["ll_game - the engine binary: the game's flow and world"]
    end
    LAWS["config/bake_laws.ron - per-level bake laws as data"]
    BUNDLE["assets_cooked - level bundles, manifest.ron, PNGs"]
    DATA -->|"every legacy file, read as bytes"| LLF
    LLF -->|"bounds-checked records and codecs"| COOK
    LLF -->|"the IS codec again, at runtime, for films and boot screens"| GAME
    LAWS -->|"read by the cook, never Rust tables"| COOK
    COOK -->|"bakes: PNGs and a versioned manifest.ron per level"| BUNDLE
    BUNDLE -->|"loaded at launch; format_version must match"| GAME
    RENDER -->|"the renderer port: Renderer, Camera, Sprite, WindowBinding"| GAME
```

What each side owns, and why the split is drawn there:

- **`ll_format`** — hand-written, bounds-checked parsers for the legacy
  containers and codecs (LLRS, PCX, PCM, SEQ, PAL, PLT, MOV, DES, MOD,
  MNU, IS), with `thiserror` diagnostics. Pure functions over already-loaded bytes:
  no filesystem, no GPU. It is the pinned record of the original's byte
  grammar, which is why it is used twice: by the cook offline, and by
  `ll_game` at runtime — for the `.IS` codec (boot screens and level films
  decode with the same reader the tests pin byte-exactly), and for the
  raw-container fallbacks that answer only when a cooked bundle is missing
  (§Input trees reference in `docs/asset-pipeline.md`).
- **`ll_cook`** — the offline pipeline and the `ll-cook` CLI: dumps legacy
  data and bakes one level into a bundle of PNGs plus a RON manifest.
  Legacy palettes are baked into RGBA at cook time, so the runtime never
  handles a palette. Its per-level bake laws are data
  (`config/bake_laws.ron`), not Rust tables — that is what lets a
  new level bake with no code edit. Its fallback convention carries the
  accept harness: every degraded fallback logs at `warn`, so a clean cook
  is exactly a cook with no warn lines.
- **`ll_render`** — the wgpu 30 renderer: an orthographic camera, one
  instanced-quad pipeline, texture-batched sprites with two draw modes,
  offscreen render targets with pixel readback, a window-surface lifecycle
  generic over any window provider, and the letterbox law
  (`aspect_fit` → a `DrawRect` a pass runs inside). It knows nothing about
  lions or levels; `ll_game` owns winit and hands it a surface. This is
  the renderer port: `Renderer`, `Camera`, `Sprite`/`SpriteMode`, `TexId`,
  `Lens`, `WindowBinding` are the only way the game touches a GPU.
- **`ll_game`** — the game: winit event loop, bundle loading, the lion and
  everything the level answers to, the flow between screens, the HUD.

The other real boundary is the **manifest contract**. The schema lives in
`ll_format::manifest` (`crates/ll_format/src/manifest.rs`, re-exported as
`ll_cook::manifest` for cooker callers) and is consumed by `ll_game` through
`crates/ll_game/src/assets.rs`, which refuses a bundle whose
`format_version` differs from the engine's `FORMAT_VERSION`
("re-cook the assets"). Keeping the schema in `ll_format` lets `ll_game`
depend only on `ll_format` and `ll_render` at runtime (`ll_cook` is a
dev-dependency used only by integration tests). The discipline that keeps
this painless: additions to the schema bump the version and carry
`#[serde(default)]`; `assets_cooked/` is never hand-edited, only regenerated.

## Inside ll_game: the module families as they are

The deep refactor (P1–P3, the archived plan at
`docs/archive/REFACTOR-PLAN.md`) spelled these families as
**directories** (`app/`, `state/`, `level/`, …). That spelling was
retired as the target on 2026-12-01: the target **is** the flat
module files the tree holds, declared from the engine's library root,
`lib.rs`; the binary root `main.rs` is a launcher that calls
`ll_game::run()`. The families below are groupings inside that flat
set, not directories to create, and keeping the file spelling stable
while the engine root was split (2026-12-01) was that decision's whole
point — nobody moves these files twice. The diagram draws the families as
groupings and the files as they are.

```mermaid
flowchart TD
    subgraph runframe ["Run frame & headless CLI"]
        MAIN["lib.rs + step.rs — frame & physics loop"]
        HEADLESS["headless.rs — pure-CPU --headless runner"]
    end
    subgraph launch ["Launch and input as data"]
        CONFIG["config.rs"]
        KEYMAP["keymap.rs"]
        INPUTS["inputs.rs"]
        TUNABLES["tunables.rs + tunables/registry.rs"]
    end
    subgraph leveldata ["Level data, roles & catalog"]
        LEVELS["levels.rs + level/mod.rs"]
        ASSETS["assets.rs"]
        LEVEL_BUILD["level_build.rs"]
    end
    subgraph screens ["Flow screens"]
        FLOW["flow.rs"]
        LEVEL_SCREENS["level_screens.rs"]
        MENU["menu/ — root menu.rs"]
        PICTURE["screens.rs"]
        ANSWERS["answers.rs"]
        MEMORY["map_memory.rs"]
        FILMS["films.rs"]
    end
    subgraph clocks ["Row clocks and playback"]
        ROWS["rows.rs"]
        PLAYBACK["playback.rs"]
    end
    subgraph world ["World simulation"]
        LION["lion.rs + lion/{step,swim,fire,deflate}.rs + lion/ride/{step,queries}.rs"]
        TERRAIN["terrain.rs"]
        CREATURES["creatures.rs + creatures/{step,fight,flock}.rs"]
        GADGETS["gadgets.rs + gadgets/{surfaces,overlays}.rs"]
        ITEMS["items.rs"]
        POWERUPS["powerups.rs"]
        COMBAT["combat.rs + combat/{pickups,hazards}.rs"]
        ENTITIES["entities.rs"]
        THROWN["thrown.rs"]
        MECHANICS["mechanics.rs"]
        SOUND["sound.rs"]
    end
    subgraph picture ["Picture and camera"]
        PRESENT["present.rs + present/{hud,planes,sprites}.rs"]
        VIEW["view.rs"]
        FOLLOW["follow.rs"]
    end
    MAIN -->|"frame and on_key dispatch on RunState"| screens
    MAIN -->|"World::load builds a level"| leveldata
    HEADLESS -->|"World::load_headless (CPU-only)"| leveldata
    MAIN -->|"the fixed step drives it; keys arrive through it"| world
    HEADLESS -->|"drives the same 120 Hz step loop"| world
    MAIN -->|"each frame assembles and presents through"| picture
    MAIN -.-> CONFIG
    MAIN -.-> KEYMAP
    MAIN -.-> INPUTS
    TUNABLES -->|"the one properties order, resolved at each level's load"| world
    MENU -->|"the list is the catalog"| LEVELS
    FILMS -->|"frames decoded by ll_format::is"| MAIN
    ROWS -->|"every row clock the world runs on"| world
    PLAYBACK -->|"the shared animator"| world
```

The seams that matter, as the code states them:

- `lib.rs`, the engine's root, holds the window side and the frame
  loop.
  `App` owns the window, the renderer, the shared textures, the
  `KeyMap`, and the resolved `config::Launch`; it outlives every level.
  `Game` holds the run: the held keys and
  one-shot latches, the physics accumulator, the parsed `--script`, and the
  `RunState` — that table, with `Game` itself, `MenuFrame` and `TitleShow`,
  is `state.rs`: the run's state as data, owning no clock.
  `frame()` dispatches on the state; `physics_tick` runs the
  fixed 120 Hz step; the picture advances by steps counted off the
  simulation, never by wall clock (that frame-rate law is stated once, in
  `engine-conventions.md`). The step is fed from one of two clocks, and the
  choice is the run's bound, not a mode: a played run and a `--frames` run
  are fed the wall clock with `MAX_STEPS_PER_FRAME` as its catch-up bound,
  and a run whose end is counted in steps is fed `MEASUREMENT_STEPS_PER_FRAME`
  ticks per frame so it costs the machine's time (`ends_on_a_step_count`;
  the law, the verification and the door are §The rules in
  `testing-and-harness.md`).
  What the scheduler calls lives in the simulation modules — the
  lion's steps at `lion.rs`'s side, the throw at `thrown.rs`, the
  machines at `gadgets.rs`, the pushes at `combat.rs`, the supplies
  and water at `mechanics.rs` (the 2026-12-01 engine-root split). The
  balloon ride's own part — the chain the records author
  (`BalloonRide`, `load_balloon_ride`), the runtime phases (`Ride`),
  the arena its own bird writes (`Arena`), the ride's measured
  numbers, the machinery that runs the phases at the clock
  (`step_ride` and its walk/board/fly/wait/land/mooring parts, in
  the one order the chain states), and the ride's answers to the
  rest of the game (`call_balloon`, `ride_drive`, the signals taken
  up) — are named in `lion/ride.rs`, the
  same file-and-directory convention as `menu/` and `world/`;
  `lion.rs` re-exports the model names, so the `lion::` path, every
  caller and every citation are unchanged by the splits (every field
  the machinery touches stays owned by `Lion` — the part is the ride
  seen whole, which is what makes it clean; 2026-12-12, in three
  measured steps, every anchor byte-identical at each). A spent
  life's deflation — the let-down's picture, its clock, and the sky
  it pays back (`start_deflating`, `step_deflation`,
  `the_sky_is_paid_back`) — is a named part beside it in
  `lion/deflate.rs`, the same convention. The
   fight's tick answers per family in named parts too — `step_fight`
   is a nine-line answer, one `answer_the_*` part per family (his
   blow, the animals' rows, their blows, balloons, question boxes,
   crowns, the endings), and the order asked IS the law, the branches
   verbatim as the 2026-12-02 argument split left them (2026-12-06,
    the function measured 291 NLOC / CCN 77 before this). The root
   keeps the scheduler itself (`physics_tick`, `tick_input`,
   `step_bodies`, `step_machines`, `lose_a_life`) because the loop's
   order IS its law. What that scheduler calls beyond the simulation
   modules — the gamepad's ear (`gamepad.rs`), the audio edges, the
   death cue and the radio (`audio_edges.rs`), the plate the level's
   bird waits on (`bird_plate.rs`, re-exported through the root),
   what the step does to boulders, supplies, falls and the mount
   (`machinery.rs`), and the picture half of a played frame with the
   run's end (`present()`, `check_run_end`, beside the frame
   assembly) — stands in named parts beside it, the same convention
   as `lion/ride.rs` and `world/level_records.rs`; the 1 000-code-line
   law (measured 2026-12-15, paid 2026-12-16, dated JOURNAL entries)
   is what moved them, and the root now stands under the law. The
   short tier of free helpers that were never assigned an owner — the
   draw-order and decor laws
   (`draw_order`, `is_backdrop`, `is_decor`), the pickup-sound
   reading, the picture-box readers (`frame_box`, `object_picture_box`,
   `attached_pictures`, `lion_strike_box`), `pickup_sound`,
   `take_presses`, `opens_with_the_frame`, `PRY_PUSH_ROW` — stays at
   the root; the animals' step parts and the record readings
   (`step_animal_throws`, `animal_left_behind`, `lion_stance`,
   `creature_states`, `kind_of`) live with their modules
   (`creatures/step.rs`, `creatures/classify.rs`), reached through
   their `creatures::` re-exports. The root's
  own test module pins exactly those; every other test sits with the
  module it tests (D9).
- `world.rs` owns one level's state — the lion, terrain, camera, creatures,
  gadgets, items, sound, and the properties resolved for that level
  (`tunables::resolve_for`, keyed by the level's slug) — and is the unit that loads and unloads whole
  (`World::load`, `World::boot`). The load is one call in that module,
  answered per family in named parts (`world/level_records.rs`:
  `read_the_lions_rows`, `read_the_levels_animals`,
  `build_the_levels_machinery`, …) and apart from them the rules that
  answer alike at every level (`world/every_level.rs`) — in the order the
  records are asked, which is the law: animals armed before the surface is
  built and caught after it, the water's cargo split last (2026-12-06, the
  load measured 353 NLOC / CCN 42 before this); the record
  readers a load asks
  (`find_timeline`, `world_size`, `death_line`, `split_in_the_water`) are
  `playback`'s and `level_build`'s — the reading of the level's records
  and the one classification pass.
- `config.rs` carries the launch surface — `Args`, the truth of every
  flag (invent no others), its value parsers and the spawn choice — and
  resolves every knob in one order — code default, then the
  `--config` file, then the command line. The game's properties extend
  that one order one layer further — code default, the global file
  `config/game.ron`, the loaded level's section of `config/levels.ron`,
  the `--tune` flags — and the table of names, kinds and exceptions is
  `tunables.rs`, resolved at each level's load; the rows themselves are
  a named part beside it, `tunables/registry.rs`, reached only through
  that module (the same module-directory convention as `lion/ride.rs`). `keymap.rs` is the data table of
  what a key can mean; the gamepad's verbs ride a second table in it
  (`PAD_BINDINGS`, mapped to the same `KeyAction`s — one ask table for
  keyboard, mouse and pad; asked 2026-12-02 for the OPCJE JOYSTICK row
  to mean something), the device itself heard in `gamepad.rs`, the
  pad's ear standing beside the window root with the root's size
  payment (2026-12-16, dated JOURNAL entry), and
  `inputs.rs` feeds the same step input the keyboard
  would for `--script` scenarios.
- `harness.rs` is the measurement path out of the frame loop: the settle
  a scripted scenario ends with, the step a run stops ON (`sim_target`,
  named once so the loop and the exit check cannot answer apart), the
  windowless `--shot` still, and the exit condition (`Game::done`).
- `flow.rs` is the screen CHAIN: `init`, the bringing-up and
  putting-down of each state (`show_menu`, `start_*`/`finish_*`), the
  level switch (`start_level`, `level_chain_on`) and the two
  questions the flow asks before it moves (`plays_films`,
  `ending_level`). The menu's own laws left the chain on 2026-12-03
  — its picture is `screens.rs`, its answering `answers.rs`, the
  map's memory `map_memory.rs` — and each module's head states what
  it owns. The dispatch itself
  (`frame`/`on_key`) stays at the state that owns the window; what
  an `on_key` action DOES is handled by its owner — the lion's
  latches in `lion.rs` (`lion_key`), the picture's switches and the
  zoom ladder in `view.rs` (`view_key`, `set_view`), the tune's
  switch in `sound.rs` (`toggle_music`) — and `keymap.rs` stays the
  table of what a key can MEAN (its handlers moved to their owners on
  2026-12-01). `frame` stays
  with the loop — the fixed step and the presentation order are the
  root's law.
- `menu/` — flat root `menu.rs`, the same convention as everywhere:
  a module is a file and its directory, never a `mod.rs` — is the
  map's MODEL: `entries.rs` what stands and what answering one stands
  to, `laws.rs` where everything the menu draws stands — a copy of the
  records' places, tested against `manifest.screens` —, `art.rs` the
  composed shapes and the letter sheet, `records.rs` the reading of
  the game's own files: the cooked screens bundle first, the raw
  `ANIMACJE` decode only as its fallback. The public path stayed
  `menu::` through that split — no test or citation moved by it.
- `screens.rs` is the menu's PICTURE: every map and screen picture
  read and uploaded once, every frame of the map and of its corner
  screens drawn, and the rectangles those pictures answer with — a
  hit test and a picture can never drift apart.
- `answers.rs` is the menu's ANSWERING: the keys' law (`menu_key`),
  the cursor's walk, the confirmed ask, a click answering exactly the
  ask the pointer holds, and the one value bundle (`option_values`)
  the drawing, the row's ask and `ANULUJ` all read. `map_memory.rs`
  is the map's MEMORY: the progress written at the run's edges and
  read back at a new process's start, and the lives and kept scepters
  a chapter starts on because the chapter before it left them —
  `menu::carry_for` and `menu::kept_for` answer, one `world::Carry`
  carries both into the load — and the memory's shape itself stays
  `menu::Progress`.
- `level_screens.rs` is the LEVEL's own screens — the pause plate, the
  back-to-menu ask, the help board — stood up from that bundle's
  `manifest.screens` with the frame-local placement law, and answered
  by its records' own `key=` lines: the composition (`compose`), the
  one answering table (`asked_by`), and the two state-table arms
  (`opening_key`, `standing_key`) all live there; only the arms'
  dispatch stays in `state_key`, with the window (2026-12-03).
- `levels.rs` is the catalog (which levels exist, which one is the
  default — the file is `config/catalog.ron`, authored beside
  `config/game.ron`, outside the generated tree it indexes; an entry
  IS its slug, and `Catalog::resolve` fills the path from the
  `assets_cooked/<slug>` convention and the display name from the
  bundle's own `manifest.ron`); `assets.rs` loads one bundle into GPU textures behind the
  version gate; `level_build.rs` is the one classification pass that turns
  a manifest into owned entities.
- `rows.rs` is the single home for turning authored row durations into
  seconds or fixed-step ticks and for the two loop-window laws — the
  shape stated in `docs/engine-conventions.md`, §Loop words.
  `playback.rs` is the shared animator component.
- `present.rs` owns what things look like; `view.rs` owns the picture's
  shape (letterbox/zoom); `follow.rs` the follow camera. The physics owns
  where things *are*; these three own what they *look like*.

The engine-root split is RUN (2026-12-01):
the launch surface, the run-state table, the screen flow, the level
ownership, the measurement path, the presentation, the simulation
methods, the key handlers and the test modules all live where that
What still sits in `lib.rs` is named
exactly above — the loop, `App`, the scheduler, the helper tier — and
the rest of the loop's parts stand in named parts beside it (2026-12-16,
the root's payment of the 1 000-code-line law; dated JOURNAL entries).

## Game flow: boot chain, title card, menu, level switch

A run's flow is a state machine with an unusual law: **a state owns only
who holds the window and what a key means — it never owns a clock.** The
`RunState` enum in `state.rs` is the table `frame()` and `on_key()`
dispatch from; `Deflating` and `LevelEnd` are *mirrors* derived by
`sync_run_state()` at the top of every frame and key from the lion's own
rows, so asking the state and asking the lion always answer the same.

```mermaid
stateDiagram-v2
    [*] --> Boot
    Boot --> BootScreens: a bare launch - the game starting itself
    Boot --> Menu: the boot chain is empty
    Boot --> Playing: a measured run - init loads the level, no framing
    Boot --> TitleCard: a level-named play - init frames the card
    BootScreens --> Menu: the boot queue is down
    Menu --> TitleCard: Space confirms an arrow
    Menu --> Menu: a corner RESTART sets the run's memory down - back to first launch
    Menu --> Menu: the corner OPCJE raises the records' own form over the map; OK keeps what it set, ANULUJ puts the rows back, Escape puts the map back
    Menu --> BootScreens: the corner AUTORZY plays the game's own credits film when the data root carries it; its end or one of the three asking keys (Space, Enter, Escape) stands the map again
    Menu --> Menu: an arrow the run has not reached or this engine has not built says so and keeps the map
    Menu --> Ended: a corner WYJSCIE lets go of the window
    TitleCard --> Playing: its beat runs out, or any fresh key
    Playing --> LevelScreen: while the level is at its controls - F1 its help board, P its pause plate, Escape its back-to-menu ask (not the leaving word)
    LevelScreen --> Playing: the record's own answering word - any key for the plate, N/n/Escape for the ask, Escape or F1 for the help; Left/Right turn the help pages to the numbers the record's own buttons name; a click standing on a word answers it
    LevelScreen --> Menu: the ask answered TAK - its own letter, or a clicked or confirmed stood tak
    Playing --> Deflating: a life is spent
    Deflating --> Playing: the cut ends and lives remain
    Deflating --> Menu: the last life is spent - a framed run
    Playing --> LevelEnd: the lion departs
    Deflating --> LevelEnd: the lion departs
    LevelEnd --> TitleCard: the catalog names a next level
    LevelEnd --> Menu: the catalog names none
    LevelEnd --> Ended: a measured run lets go of the window
    Ended --> [*]
```

How the chain is entered and walked, end to end:

- **Composition.** `main()` parses `Args`, records whether this launch is
  the game starting itself — `opens_with_the_frame`: no `--level`, no
  `--assets`, no `--shot`, no `--script`, no `--steps`, no `--frames` —
  and resolves the level once through the catalog (`levels::bundle`:
  `--assets` raw path wins, else the `--level` slug, else the catalog's
  own default; an unlisted slug is refused naming what IS known — and the
  answer carries the level's slug beside the bundle, since the chain
  follows that identity, not the spelling of a path). A bare
  `--shot` takes the windowless short path. Otherwise `Game::empty` stands
  in `RunState::Boot` and the winit loop starts; `resumed` calls `init`.
- **Boot.** `init` resolves `config::Launch` (default → file → flag),
  builds `App`, then branches. A framed launch builds **no world yet**: it
  calls `start_boot_screens()`. Any other launch loads `World` immediately
  and enters `Playing` — framing its title card first when the run may
  frame, straight into the level when it is a measurement.
- **The boot chain.** `menu::chain` names the game's own screens in the
  order a launch walks them (`docs/roadmap/v0.2.md`, the user's shape of
  2026-12-02, which is also the order the original boots in — checked
  against the game's own records of its screens that day): `LOGO.IS`,
  `PRAWA.IS`, `INTRO_P.IS`. They come **from the screens bundle** —
  `menu::film_for_role` follows its manifest's `films:` entries by role
  (the hidden `--screens` names the bundle, default `assets_cooked/screens`)
  — and only when the bundle is not there from the raw `--data` directory
  under the shipped names, said at `warn` like every missing input
  (2026-12-03: before that day they were always raw, because no level
  owns them and no bundle carried them until `ll-cook screens` did).
  Each is decoded by the same
  `ll_format::is` codec and presented by `films::FilmPlayer` on the film's
  own audio clock (the codec has no fps; it counts 1/70 s DMA blocks).
  The films SPEAK with the sound inside their own files: the codec's
  `ESC` regions are their PCM, and the chain stands on its own mixer
  (`sound::Sound::open_screen`, then `play_film` like any level film) —
  a boot movie's speakers are its own, no level needed (retracted same
  day: an earlier sentence here claimed these screens were silent, and
  that claim rested on no record; `the_boot_movies_carry_their_own_sound`
  pins the PCM the shipped files hold). `PRAWA` carries none — its
  silence is the record's own. A missing file is passed over with a word;
  an empty chain opens on the menu at once. Only the three asking words
  take a screen down — Space, Enter and Escape (`keymap::ends_film`,
  asked 2026-12-02: "movies should stop esc, space or enter, rest of
  keys not"; the title card's any-key law is its own, and F11 still
  shapes the window under a film) — and
  held-key repeats are not presses; taking a screen down stops its voice
  too, so a skipped film does not finish its sound over the next picture.
- **The menu.** The menu is the game's own map: `show_menu` reads the
  catalog *at that moment*, and the map stands the chapters the RUN has
  reached — the finished prefix plus the one next, the first chapter
  always (`menu::stands`, which is `menu::unlocked` drawn as arrows) —
  and EVERY chapter the `MENU` block carries in its own chains (the
  records run `LEVEL01…LEVEL11`) and the catalog lists, whichever
  counts more, ONLY while the temporary unlock-all word stands (asked
  2026-12-02: "all arrows should be visible only with that param/option
  unlock all", `the_map_stands_the_reached_chapters_and_the_word_stands_all`
  and `the_map_draws_only_the_arrows_that_stand`). That RETRACTS this
  document's law of the same day — "the map stands EVERY chapter it has
  … progress decides not which arrows stand but what they ANSWER",
  which had itself superseded the map-menu's first law, "implemented
  means on the map, never more and never less" — at the owner's order:
  the map is the run's way through the game, and the word is the door
  that shows the whole of it. What the map CARRIES is unchanged (the
  records or the catalog, whichever is more), so a chapter with no
  bundle still stands as an arrow when the word asks for one, and
  answers that it is not built (below). (Since 2026-12-03 the map's picture stands in `screens.rs`, its answering in `answers.rs`, and its memory in `map_memory.rs`; the model — what stands, what an ask is, the progress file — stays `menu`'s.) The map
  stands on the original's island (`ANIMACJE` →
  `MENU` → `BACK.PCX`, 320×200) in the window's letterbox band. Its
  pictures come **from the screens bundle** — `menu::read_art` reads its
  manifest and sheets, the raw `ANIMACJE` decode answering only when the
  bundle is not there (2026-12-03); the map belongs to the game, no level
  owns it, which is why its bundle belongs to no `--assets` word either —
  and the
  pictures are uploaded once and kept on `App` between menus. The map
  then draws itself: every record carries its OWN place in the picture's
  anchor field, so a word, an arrow, a chapter name or the mouse cursor
  is drawn straight through the anchor subtraction every placed picture
  obeys, with no places authored here — `the_map_records_are_the_
  pictures_the_menu_claims` and `the_map_carries_every_chapter_chain_
  and_the_plate` pin the four corner anchors, the eleven chapter
  chains and the screens' plate against the records. The corner words are the records' own
  cursive (`WYJSCIE/RESTART/AUTORZY/OPCJE.SEQ`, each with the
  emphasized variant the records carry for the selection): the map shows
  all four, and it ANSWERS all four (asked 2026-12-02: "add rest of
  positions in options autors and options"), which supersedes the first
  answer of the two waiting corners, "asking waits and the map says so
  and stands". `WYJSCIE` is the
  run's own let-go and `RESTART` sets the run's memory down and
  stands the game back at its FIRST LAUNCH: the map's one START
  invitation up again, every level un-started — the word marks a run
  that has played NOTHING, so a played run shows no word and a run put
  back to its beginning shows the word again (asked 2026-12-02: "if
  level is started at least once, start title should disapeard, clickin
   `AUTORZY` answers with the game's OWN credits film when the data
   root carries `AUTORZY.IS`: the authored scroll of names, played as
   the boot screens are played — its own audio, ended by its last
   block or by one of the three asking keys (Space, Enter, Escape,
   `keymap::ends_film`) — and the map stands again when it ends
   (asked 2026-12-02: "click authors should appears movie with list of
   authors scrolled down"); where the film is not, the corner raises
   the credits as words on the plate instead, naming only what the
   records truly say of the game's making. `OPCJE` raises the block's
   own FORM: `OPCJEBK.SEQ` is one composed panel — its title, its four
   labels and its two slider bars — standing at its own anchor on the
   block's `OPTIONS.PCX` plate (asked 2026-12-02: "options not looks
   like orginal game options"; the form's geometry is what
   `the_option_words_are_the_pairs_the_form_asks_for` pins, and it
   RETRACTS this document's earlier picture, "the rows' places are the
   engine's own in the plate's free band"). The rows are the form's:
   POZIOM TRUDNOSCI answers with the block's `TRUDN.SEQ` pair
   (trudny/łatwy) and JOYSTICK with `TAKNIE.SEQ` (nie/tak). A row
   shows the state it STANDS, and only the ask itself moves it — the
   cursor never changes a value; what the cursor changes is the
   records' own SELECTION pose, the emphasized frame of the row's
   CURRENT word (each pair carries four frames: both words, each plain
   then emphasized). This RETRACTS the paragraph's own first shape,
   "the chosen row holding the emphasized frame of the answer its ask
   WOULD take" — asked 2026-12-02: "when i touch cursor in joystick
   option it change state to oposite, it should change state only after
   click, same sliders".
   The two sound rows are the form's own VOLUME SLIDERS (asked the
   same day: "audio isnt on/off there are sliders to change volume"):
   the bar is the record's, copied out of the form and filled to the
   row's level — the engine decides only where the bright part stops —
   and the knob stands at the filled edge from `SCROLL.SEQ`, anchored
   at its own middle like the record intended. The levels reach the
   mixers as gains (`sound::Sound::set_gains`): a tune already playing
   drops and rises with its bar, and both bars at silence IS the
   launch's mute word. Below the form stands the engine's one extra
   row, WSZYSTKIE POZIOMY — the very word `--unlock-all` asks,
   toggled for this run and stored nowhere. It answers like the
   gamepad row, with the same `TAKNIE.SEQ` pair — the engine's row
   for a switch that is on or off says TAK or NIE in the same column
   in the same lettering (asked 2026-12-02: "WSZYSTKIE POZIOMY:
   TAK/NIE like joystick") — and its label is the repository's own art
   (`docs/provenance.md` §Repository-authored art) with the sheet's
   word behind it: the form right-aligns every label it spells on one
   edge and ends each with a colon, and the authored label obeys that
   edge (`menu::OPTION_LABEL_EDGE`) — a fifth row drawn as if the
   form had spelled it.
   The screen ends with the form's
   two bottom words, and they are two different answers: `OK` keeps
   what the screen set, `ANULUJ` puts every row back as it was when
   the screen opened — the difference the original drew both words for.
   Escape puts the map back with nothing put back. The screen offers no
   switch the engine does not truly keep, and where a record is not,
   that row speaks with the sheet's words: a missing record costs only
   its art. The run's memory is kept untouched behind a screen.
   Each chapter is the record's own
  four-frame chain
  (`LEVEL01…LEVEL11.SEQ`: the arrow, the arrow with the START
  invitation drawn into it, a second arrow pose, and the
  level's own cursive name) — and the map reads three of them, using
  the second only for its colours' sake. That third frame is the
  record's own answer to a held arrow, but it answers by REPAINING:
  through the records' own palette it is greys where the standing
  arrow is reds — for chapters 1–4 even frame 0's shape unchanged
  (`the_records_second_pose_is_a_repaint_not_a_move`) — and a pressed
  arrow changes no colour ("hold on arrow shouldnt change color,
  should give pressed effect", asked 2026-12-02, later the same day as
  the earlier "there is something wrong with color"). The map's press
  is a MOVE: the same red picture, standing one px lower
  (`menu::PRESS_SHIFT`). At REST the map shows ONLY the
  arrows: an
  unasked map, and every chapter the ask does not stand on, draws its
  standing frame and no name ("all level names appears at once,
  should be visible only arrows, on hold should appears names", asked
  2026-12-02 — superseding "after first lauch other arrow with ZARIA
  level name" of earlier that same day). The HELD ask answers twice at
  once: the arrow stands shifted and raises the
  chapter's name over it (asked 2026-12-02: "on hover
  mouse to 'start' arrow it should be 'pressed' and title should change
  to sprite 'ZARIA I'"). That name is laid LAST — after every arrow
  the map stands — so a chapter's title is the FOREGROUND of the map's
  chapter art and no other chapter's arrow cuts through it ("levels
  titles in menu should be foreground, not be cover by arrows", asked
  2026-12-02, `a_held_chapters_name_stands_over_every_arrow`; the
  sprite list's order IS the painter's front-to-back order, so the
  order is the whole of the law). The ask SWITCHES the title: the chosen
  invitation drops its word — the record's own pressed frame carries
  none — and what stands there is the moved red arrow and the name,
  never
  word and name at once ("\"start\" title should switch between ZARIA
  I, not be showed both at once", same day). An arrow's ask is its
  WHOLE picture — pose,
  invitation word and all — so standing on any part of it stands on
  the ask. The map's memory is
  `menu::Progress` on the `Game`, and the ANSWER of a confirmed ask is
  `menu::answer`: a chapter the run has won its way to and this engine
  has compiled STARTS; a chapter the run has not reached and a chapter
  this engine has not built say so and keep the map
  (`a_chapter_that_is_not_built_keeps_the_map`). A temporary launch
  word — `--unlock-all` or the launch file's `unlock_all` — answers
  every LISTED chapter as if reached, for this run only: it stores no
  progress and compiles nothing (asked 2026-12-02: "add option to
  unlock all temporarly by command/property",
  `unlock_all_comes_from_the_command_or_the_file`). The invitation
  word keeps its law: it rides the first un-started chapter until the
  run begins one, and none after — and none at all while the
  unlock-all word stands: a run told it may play anywhere is asked to
  start nothing ("on, all levels flag start title shouldn appears",
  asked 2026-12-02, `the_unlock_all_word_takes_the_invitation_down`);
  the screen's row toggling that word takes the title down or brings
  it back live, mid-map. `level_chain_on` — the
  one edge that knows an ending was seen — opens the way to the level
  after the finished one. The map's memory is written DOWN between
  processes (asked 2026-12-02: "when i exit game and back to them if i
  choose zaria 2 i should start with 2 lives", `the_maps_memory_
  returns_to_the_next_process`): a launch that opens with the frame
  reads it at its start and writes it at its edges — the file stands at
  `saves/progress.ron`, `--save` points it elsewhere, and a measured
  run (`--script`/`--steps`/`--frames`/`--shot`) neither reads nor
  writes it; a corner RESTART sets the written memory down with the
  run's. What the interface counted at a finished chapter's ending is
  what the NEXT chapter starts on — the lives CARRY, one answer for the
  map's arrow, the chain and a later process alike ("if i finish zaria
  1 with 2 lives zaria 2 starts with 2 lives",
  `the_lives_an_ending_left_start_the_next_chapter`, reaching the world
  through `a_level_starts_on_the_lives_the_map_remembers`); what a
  chapter left is what its most recent ending left. The unlock-all word
  starts every chapter at the shipped count and writes no carry, so the
  numbers saved before it stand untouched and come back when the word
  comes down ("in case of unlock all i should have access to all levels
  with default 5 lives, but after disable that option previously seved
  values should be returned not reset",
  `the_unlock_all_word_carries_no_lives_and_keeps_the_saved_ones`).
  The keys
  are the shipped map read differently by this state, on the original
  map's two axes: Left/Right step within the standing group — the
  chapters, or the rows of an open screen —, Up/Down
  switch between that group and the corner words, the jump key (Space)
  confirms, and Escape closes an open screen first or, with none open,
  ends the run — no new key actions exist. The mouse
  is the SAME ask read by the same state: `screens` tracks the window's
  pointer, the map draws its own cursor there (the `MOUSE.SEQ` record,
  at its own pixels — a cursor never scales with the zoom, or it towers
  over the words it points at), standing on an arrow, corner or screen
  row HOLDS it
  — the one cursor the keyboard walks — and a left click answers exactly
  what is held. Where the container is not there, the same layout stands
  on the game's black screen at the `FALLBACK_*` places with words and
  names drawn from the 5×7 letter sheet in `menu/art.rs` — a missing record
  never takes the menu down; a chapter the records do not carry but the
  catalog lists takes a sheet name at the `FALLBACK_ARROW_SPOTS` place,
  and a chapter neither carries draws no name, rather than one invented
  here. (The sheet is this engine's ONLY invented
  text, and only as that fallback: with its records the map needs no
  letters of ours; the earlier law "the menu invents no text" is the
  record the fallback overrides, docs/JOURNAL.md 2026-12-02.)
- **The level switch and its title card.** `start_level` is the ONLY way
  a new level begins — from a menu pick or from the previous level's end,
  the same two calls. It points `args.assets` at the bundle, runs
  `World::load`, clears every held key and latch (a key held at a death
  must not leak into the new level), enters `Playing`, and calls
  `show_title`. The card is the cooked green title at its authored size,
  drawn like a film; while it stands the simulation never runs a tick. It
  comes down on `config::Launch::title_beat` (the shipped beat is
  `DEFAULT_TITLE_BEAT` = 4.0 s, movable from a `--config` file) or on any
  fresh key; the level's tune starts with the card gone. A bundle with no
  card opens unframed.
- **The level's own screens.** While a level is at its controls, its
  OWN `.MNU` records can stand a screen in front of its window: `P` the
  animated `PAUZA` plate, `F1` the `POMOC…` help board — page by page
  through the pages that block defines, turned to the numbers its own
  `next`/`prev` buttons carry — and `Escape` the `DOMENU` back-to-menu
  ask INSTEAD of the leaving word (asked 2026-12-03; a bundle whose
  records carry no such screen keeps the old word, and says so). The
  screens are the level's, wholly: composed from that bundle's
  `manifest.screens` and its `screens/` art (`manifest.screens_art`) by
  the same frame-local placement law as every other picture here — no
  measured constants —
  and answered by one table (`level_screens::asked_by`) read off the
  records' own `key=` lines, which composition checks line by line
  against it. The ask INTERACTIVE, as its own record draws it (the
  record is asked for): `DOMENU.MNU` carries a `cursor=mouse.seq`
  line, ids on its word buttons, a second STOOD face on each word's
  sheet, and `key=` lines naming which letter answers which id — so
  standing on a word (its `stands_on` rectangle) or walking onto one
  (Left/Right, wrapping) holds it and draws that second face, and a
  click, the confirm word (Space/Enter — the engine's one confirm),
  or the record's own letter answers it; T answers tak and N/n/Esc
  nie directly, wherever a stand is. That hover-walk-confirm-click
  shape is the MAP's law applied to the level's ask because it is the
  same kind of ask (asked 2026-12-03: "powrót do menu is not
  interactive i cant click ore use keyboard to select tak/nie"); the
  walk keys are labeled this engine's in the table, the record keys
  none. The drawn pointer IS the map's pointer, one cursor one size:
   `cursor_world_rect` reproduces `frame_map`'s arithmetic word for
   word — the sheet and its anchor offset in RAW world px, the place
   at the canvas scale — and both cameras frame the same `view_size`
   world, so map and ask agree at every zoom and window OF THAT FRAME
   (asked the same day, twice: "cursor stretches out instead of moving
   like in main menu", then "cursor size is not consistent, should be
   scaled to same size like in main menu"); nothing but the picture
   itself scales a cursor — never the map's band, never a screen's
   whole-canvas scale. The frame is what the agreement measures:
   `--world-view` hands the camera the level's own rectangle instead of
   `view_size` (docs/rendering-and-camera.md §The whole level at once
   is an option, not the default), and there a page and its pointer
   follow THAT view's scale — the plate fills the level's frame and the
   raw-px pointer rides it, about a third of the map's size on glass
   (measured on ZARIA.01's 2240×700 rectangle, 2026-12-03,
   docs/JOURNAL.md). So: one cursor one size across the picture's
   frame, at every zoom and window; the whole-level view is another
   frame, at the level's proportions, a run parameter and never the
   default. While a page
   draws that pointer the system cursor is hidden — the map's
   `set_cursor_visible` law again, per page as the records define it:
   every shipped ask and help page names a `cursor=`, no pause plate
   does, so the system's stays over a plate (asked the same day:
   "system and game cursor are visible in same time"). The help
   board's `next`/`prev` buttons hold and answer a
  click the same way, and its confirm word turns the page as the
  reference build's selector reads its pages. Like a title card, a screen borrows the WINDOW: `frame()`
  presents the frozen world under its pictures and no fixed-step tick
  runs. Unlike a title card, nothing touches the mixer: the level's tune
  plays on behind the screen (asked the same day: "that functionality
  shouldnt stop music in background"). Answered TAK, the ask hands the
  run to the map by the same edge death's last life uses; answered
  nie, or with the plate's wildcard key, the level plays again exactly
  where it stopped. These three keys belong to `RunState::Playing`
  alone — never over the title, a cut, a film or the map (asked the
  same day), and the scripted verbs reach them never, so no measurement
  has ever seen one.
- **Death hands back.** A spent life deflates — the cut is the lion's own
  rows, and `sync_run_state` mirrors that fact into `Deflating`. Any
  fresh key is the state's named way out (the record's own `|K_ANY`) and
  belongs to the cut alone: it skips the deflation and is not also a
  jump. When the deflation ends: if lives remain, the mirror returns to
  `Playing`; if the last life is spent and this run frames things, the
  game stops the music and hands him to the main menu. A measured run has
  no frame to stand on and keeps the older law — the life count simply
  stops — so every pinned scenario stays exactly the picture it was.
- **The level end hands back.** A completed level ends in its own two
  parts. First the departure inside the world — `A_ODLOT`, the vulture
  taking the lion — mirrored into `LevelEnd { asked: false, .. }`. Then,
  asked exactly once, the level's own ending film: the bundle's `.IS` for
  the role `ll_format::manifest::FILM_LEVEL_END` borrows the window, and it
  must be seen for `config::Launch::ending_beat` before a key may cut it,
  and the key that may cut it is one of the three asking words
  (`keymap::ends_film`), F11 excepted — it shapes the window while the
  film plays.
  When the film stands down, `level_chain_on()` asks the catalog for the
  entry after the level the run stands on. That level is named by its
  slug, which `Args` carries from the launch's one resolution and every
  `start_level` restamps: a bundle has one identity, so no spelling of a
  path (`./assets_cooked/…`, an absolute path, a symlink) can put a run
  outside the order — comparing path strings did (2026-12-02).
  `levels::next` walks the catalog's order by that slug — the authored
  `.NN` suffixes read as stage numbers — and a next entry is started by
  the same `start_level`; where the catalog lists none (today: only
  `zaria-01` is registered), the menu takes the run. A measured run never frames an
  ending film: it records the ending and enters `Ended`, letting go of the
  window.
- **The state table, once more.** `frame()` early-returns for every state
  that owns the window alone (`BootScreens`, `Menu`, `TitleCard`,
  `LevelScreen`, `LevelEnd` with a film): no input reaches the world, no
  physics runs, the level is not drawn — a level screen draws the level
  itself, frozen, under its pictures. `Playing`, `Deflating`, and `LevelEnd` without
  a film all fall through to the same fixed-step world — the deflation's
  frozen step and the ending's unhurried one are the step's own business,
  not extra loop states.

### The determinism law and what it does to this flow

The binding invariant (AGENTS.md): **`--script`/`--steps`/`--frames` runs
never see films, title or menu.** The mechanism is two small functions and
one honesty rule about `--frames`:

- `plays_films()` is false whenever a `--script` or `--steps` count is
  present — such a launch is a *measurement* of the level, and its pinned
  pictures must not move. The hidden `--films-always` flag is the one
  documented exception, so an opening chain can still be walked from one
  command.
- `opens_with_the_frame` rejects every flag that names a level or bounds a
  run, so a bounded run is never "the game starting itself" and never
  opens boot screens or a menu it could outlive. `--frames N` is a
  measurement too: the frame count only advances on the world path, so a
  framed run could never reach its own bound.

`crates/ll_game/tests/opening_flow.rs` pins all of this at the process
boundary: `a_measured_run_never_frames` and
`a_bounded_frames_run_still_exits` hold the law itself;
`a_framed_launch_holds_the_title_before_the_level` and
`a_launch_without_boot_screens_opens_on_the_menu` pin the chain's front;
`the_last_listed_level_opens_on_its_own_card` pins that each chapter frames
itself with its OWN cooked card — every card the catalog's chapters carry
is a different byte pattern, and the line that stands a card names the
level it was drawn for; the test stands on the LAST listed chapter, the
same rule the flow test's menu edge uses, so a new chapter is covered the
day its entry is written (2026-12-07, RAN.01's listing);
`the_last_life_brings_up_the_main_menu` pins death's hand-back; and
`framing_never_moves_the_measured_world` pins the law behind the whole
design — *a film borrows the window, not the world*: the same steps end
on the same state framed or not, and no physics line can precede a card
coming down. These are characterization tests: they describe what the
engine does, and only a deliberate `feat`/`fix` may change what they
expect.

## The catalog seam: a level is data plus one entry plus a recipe

The extension seam for new levels is the refactor's phase-P6 exit bar,
kept verbatim (the plan file is quoted from the archived copy,
`docs/archive/REFACTOR-PLAN.md`; this is
the sentence the test below pins):

> adding a level = data + one registry entry + its accept recipe; no
> changes to ll_game internals

And it is not prose: the sentence **is a passing test**, `level_seam.rs`
(`crates/ll_game/tests/level_seam.rs`), test
`one_catalog_entry_carries_a_new_level_to_the_game`. The test runs every
half of the sentence: it cooks the stand-in level with the ordinary
pipeline and the shipped `bake_laws.ron` (the data), writes the shipped
`levels.ron` with exactly one `Level` entry added (the one catalog
entry), and runs the real `ll-game` binary from that staged tree with
`--level ena2 --shot` — then asserts the game logs `loaded level
ENA2` and draws the level it had never heard of. No engine code
changed for it. The stand-in has moved three times, once for each level the
law accepted: ZARIA.02's own acceptance (2026-12-03) made RAN.01 the
stand-in, RAN.01's (2026-12-07) made it ENA.03, and ENA.03's
(2026-12-12) made it ENA2 — the law needs a
level the catalog has NOT listed, and by the authored order that is the
next one the records carry.

The third leg, the accept recipe, lives in `scripts/recipes/<slug>.sh` and
runs through `./scripts/accept.sh record|check`: a clean cook (no warn
lines — every warn IS an unknown-record fallback), every scripted route
through the shared anchor mechanism, and the window-verified feel kept
honestly human. The details of writing one belong to
`testing-and-harness.md`.

Two honest caveats, straight from the archived plan's P6 phase. First, ZARIA.02 taught
the parser a grammar fact (its belt's `crown=on` switch dialect) —
answered as a general grammar extension in `ll_format`, not a per-level
special case; the exit bar prohibits changes to **`ll_game` internals**,
and a parser learning a new fact about the original's files is the kind of
edit that stays allowed. Second — as written on 2026-12-01, and true until
ZARIA.02's acceptance closed it on 2026-12-03 — ZARIA.02 was deliberately
**not** in the shipped `levels.ron`: the menu lists only accepted levels.
It is accepted now — its data, its recipe with a route to the exit, and
its catalog entry are all shipped, and the flow around it (its card, the
map's second arrow, the lives across the boundary, ZARIA.01 chaining into
it) is proven in `flow::tests::the_win_chain_starts_the_next_listed_level_on_its_own_card`.
The rule the caveat stood for is unchanged and stands: a listed level is
an accepted one. The catalog order is also the game's
order — which is what makes "finishing a level starts the next, else
returns to the menu" answerable from data alone.

## What is built and what is planned

The deep refactor (P0–P8, 2026-11-30 → 2026-12-01, its plan archived at
`docs/archive/REFACTOR-PLAN.md`) is COMPLETE: its
phases live as commits (`git log --oneline` shows the `feat/fix/refactor
test/docs[…]` chain, each ticked task's verdict in its body), its dated
story in `docs/JOURNAL.md`. What is verifiable in the tree today:

- Built: the characterization suite (`opening_flow.rs`, the P0 golden
  anchors); the split of the old monolithic `main.rs` into the module
  families above, each carrying its own tests; the single `rows` module
  as its doc now states; the `App`-versus-`World` separation and the
  `RunState` table that replaced the old `title`/`film`/`run_ended`
  Options; configuration, the key map, and the level default as data
  (`config.rs`, `keymap.rs`, `levels.ron`); the menu, the boot chain, and
  the death and level-end hand-backs; the level seam as a green test;
  and the engine-root split (2026-12-01): the engine root emptied into
  those modules — the library target with a launcher `main.rs`,
  `config`/`harness`/`state`/`flow`/`world`/`level_build`/`present`
  taking their named parts, the simulation methods and key handlers to
  their owners, and sixty-five of the root's seventy-eight tests to the
  modules they test; the two hot functions came off the repo's worst list
  on 2026-12-02 — `step_fight`'s nineteen arguments became one borrowed
  `FightState` kit beside `FightKit`, branches verbatim, and `Lion::step`
  is now a twenty-five-line dispatch: six state guards, then the hit, the
  swing, the planted gestures, the climb, the jump, the walk, the move and
  the dive as fourteen named `step_*` verbs, bodies verbatim, the clock
  and every `rows::` scale kept at the caller (dated JOURNAL entries);
  and the holding in the gate, also 2026-12-02 — `scripts/size.sh` over
  the budgets it generates itself, `scripts/refs-check.sh`, and one length
  budget shared with `clippy.toml`. `accept.sh check` runs both, and
  `docs/testing-and-harness.md` states what they refuse; and the menu-
  structure split of 2026-12-03 — `menu.rs` into a module directory
  behind an unchanged `menu::` path, and `flow.rs` back to the chain
  alone, its picture, answering and the map's memory standing in
  `screens`/`answers`/`map_memory`, each with the tests that pin it
  (dated JOURNAL entry).
- The engine root was long held as "not a move waiting to happen" —
  that sentence is now superseded by the 1 000-code-line law (measured
  2026-12-15, paid 2026-12-16, dated JOURNAL entries): what still
  lives in `lib.rs` is the frame loop and `App`, the fixed-step
  scheduler and its dispatch, the run-state mirror and the small
  helper tier the seams name above — under the law at 963 code lines,
  down from 2 100 — and what that machinery used to hold has gone to
  its subject's module or to a named part beside the root
  (`gamepad.rs`, `audio_edges.rs`, `bird_plate.rs`, `machinery.rs`,
  `src/tests/` for the root-pinned pins). The loop's ORDER is still
  stated once, at the root, which is what the seam law was always
  protecting. The ~250-line figure the 2026-12-01 work order carried
  was written against the old directory spelling; the root was never
  ~250 and never claimed to be — every item in it was named in the
  seam list rather than hidden. It lands as **flat module
  files** — the old **directory** spelling (`app/`, `state/`, `level/`)
  was retired as the target on 2026-12-01 (dated JOURNAL entry), and
  the families this doc draws are its achieved form of P1–P3 plus the
  2026-12-01 module files, never folders.
- Not built, and where that work now lives: an options screen and
  key-rebind UI are v0.2 scope; ZARIA.02 is cooked but unregistered until
  v0.3 gives it its animals; and the five boxes the 2026-12-01 work order
  left unrun are written into the version files that own them, under each
  file's "Owed work, carried in" heading, with why each was not run in the
  dated JOURNAL entries of 2026-12-02. The topic docs are written; the
  README carries the short form and links here. A law changes in the doc
  that owns it, and the dated record is `docs/JOURNAL.md` (AGENTS.md).

## Decision homes

A decision lives in the doc that owns the topic it decides. The numbered
decision-record mechanism was retired on 2026-12-01 (its why is in the
JOURNAL entry of that date): a second home for a decision duplicates it,
and the dated trail already has one owner
(`docs/JOURNAL.md`). The rule AGENTS.md and this doc carry, in place of
"write an ADR first": a change that would contradict a docs law or a
live roadmap entry (`docs/roadmap/`) — the law's doc carries the why;
if the why is new,
write it there and add a dated `docs/JOURNAL.md` entry.

| The decision | Its home |
|---|---|
| The row clocks: `rows` is the one arithmetic home, the feed scale is an argument, and the two cycle windows stay unfused | `docs/engine-conventions.md` (§The row clock has two feeds, §Loop words); the `rows.rs` module docs |
| Level-is-data: the catalog is the menu, and adding a level is data + one entry + its accept recipe | `crates/ll_game/tests/level_seam.rs`; AGENTS.md's invariant |
| The per-level accept bar: clean cook, scripted routes, human-verified feel | `docs/asset-pipeline.md`; the `scripts/` recipes |
| Rejected tunings, and the trigger that would reopen one | `docs/JOURNAL.md` `REJECTED` entries |
| Game flow: a state owns the window and the key meaning, never a clock | `crates/ll_game/tests/opening_flow.rs`; §Game flow of this doc |

## Further reading

- The flow, pinned: `crates/ll_game/tests/opening_flow.rs`; the seam,
  pinned: `crates/ll_game/tests/level_seam.rs`.
- `docs/asset-pipeline.md` — the cook and the manifest contract.
- `docs/rendering-and-camera.md` — the renderer port and the picture's shape.
- `docs/engine-conventions.md` — the fixed step and the frame-rate law.
- `docs/testing-and-harness.md` — scenarios, recipes, and the accept harness.
- `docs/roadmap/index.md` for what each version owes; the git log for
  the deep
  refactor itself — it finished, and retired its plan file by design.
