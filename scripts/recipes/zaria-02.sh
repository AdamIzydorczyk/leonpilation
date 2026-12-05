# The accept recipe for ZARIA.02 (scripts/accept.sh), the seam proof of
# docs/archive/REFACTOR-PLAN.md P6: the level is accepted through its
# data and this recipe only — and since 2026-12-03 that IS the game:
# the `assets_cooked/levels.ron` entry, the map's second arrow and the
# chain from ZARIA.01 all stand on it (the flow laws:
# flow::tests::the_win_chain_starts_the_next_listed_level_on_its_own_card).
# Routes run against the bundle this harness cooks ($COOKED_BUNDLE,
# substituted by the harness). The open route walks from the level's
# OWN spawn (described `pozycja=50,550`) a short way right. The exit
# route stands at the level's last animal and beats it: this level
# ends by the word on its crocodile's own last death row,
# `GEN AC_XCHG_LEVEL` (the census, docs/roadmap/v0.3-0.9.md §CENSUS,
# ZARIA.02) — a measured run lets go of the window at that word. The
# route presses the tool key in short chained blows; six land and the
# lion wears no life doing it, the record's 200-energy boss taken at
# the blade's own law — and the boss ANSWERS inside that fight: its own
# bites land and take the level's 100 of energy down to 25, and it
# walks its strip while it answers (the anchor's x moves with it). That
# half is the 2026-12-05 fight law: the reel a body is in is its own,
# and so is the gesture (creatures::hit_by_lion).
cook_level="ZARIA.02"
needs_bundle=1
log_routes=(
    'zaria-02-open|--mute --assets $COOKED_BUNDLE --spawn 50,550 --steps 300 --script i1,w2'
    'zaria-02-exit|--mute --assets $COOKED_BUNDLE --spawn 1900,550 --steps 4000 --script w0.6,x0.5,x0.5,x0.5,x0.5,x0.5,x0.5,x0.5,x0.5,x0.5,x0.5,x0.5,x0.5,x0.5,x0.5,x0.5,x0.5,x0.5,x0.5,x0.5,x0.5,i12'
    # The level's first ladder and the climb-out at its top (the user,
    # 2026-12-04: "every ladder or other climbing scenario should works
    # that after hands of lion touch platform it should be throwed up
    # slightly to reach platform"): walks in from the platform under the
    # ladder at (180,245), climbs, and is thrown onto the SEP's ledge.
    # No accepted route reached the top of a climb before this one,
    # which is why the mount law needed a route of its own to be
    # accepted at all.
    'zaria-02-climb|--mute --assets $COOKED_BUNDLE --climbs-down --spawn 300,380 --steps 700 --script i0.2,a0.7,u4.0'
)
shot_routes=(
    'zaria-02-rest|--mute --assets $COOKED_BUNDLE'
    # The same view with the launch word `--no-creatures` on it: no
    # animal body and NO animal texture in its place (asked
    # 2026-12-05: "--no-creatures should also disapears models of
    # creatures, currently texture still left in game"). The byte of
    # this picture is the whole-world view with the level's animals
    # and their pictures gone; `crates/ll_game/tests/animals_off.rs`
    # pins the difference against the `rest` view above.
    'zaria-02-animals-off|--mute --assets $COOKED_BUNDLE --no-creatures'
)
feel_cmd="cargo run -q -p ll_game -- --level zaria-02  # play it; the map's second arrow; the crocodile ends the level by its own word"
