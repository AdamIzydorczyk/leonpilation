# The accept recipe for RAN.01 (scripts/accept.sh): the level is accepted
# through its data and this recipe and its one `config/catalog.ron` entry
# only — the map's third arrow and the chain from ZARIA.02 stand on those
# two files (flow::tests::the_win_chain_starts_the_next_listed_level_on_its_own_card).
# Routes run against the bundle this harness cooks ($COOKED_BUNDLE,
# substituted by the harness), so what is accepted is a clean cook, not a
# shipped directory.
#
# What these routes are the first to reach, level by level (a mechanic no
# route of the level reaches is not accepted — docs/testing-and-harness.md
# §The accept bar):
#
#  * the sky and the cliffs as bodies: the load line of every route below
#    says `creatures alive: 190`, the cloud/bird/volcano/smoke cast of
#    `chmury.des`, `ptaki.des`, `wulkany.des` and `dymy.des` (the census,
#    docs/roadmap/v0.3-0.9.md §CENSUS RAN.01, answer 4), and the world is
#    the records' own 28 880 px, not the back layer's 3 200 (answer 2).
#  * the crown and the balloon: the ride his own states author (answers 5
#    and 6) — `ran-01-ride` is the only route in this repository that
#    flies.
#  * the end this level writes: RAN.01 states no ending at all — no
#    `A_CHANGE_LEVEL`, no `A_ODLOT`, no `AC_XCHG_LEVEL`, `regions: []` —
#    so its end is its edge, the third door of the order the records write
#    (answer 7). `ran-01-exit` reaches "the level's end has played" in a
#    bounded run on foot, which is what the answer says proves it, and
#    `ran-01-ride-edge` reaches it IN THE AIR — the way the game's own
#    recordings end this level (the film reading, docs/roadmap/v0.3-0.9.md
#    §ON FILM, RAN.01, §Q5, 2026-12-07).
#
# The open route walks from the level's OWN spawn (`pozycja=40,200`, the
# census header) a short way right — the same shape as ZARIA.01's and
# ZARIA.02's open routes.
cook_level="RAN.01"
needs_bundle=1
log_routes=(
    'ran-01-open|--mute --assets $COOKED_BUNDLE --spawn 40,200 --steps 300 --script i1,w2'
    # The level's one chain, end to end, TWICE, at the crown and the wall
    # in the middle of its world (x=14500). A step right and a hop meet the
    # crown at (14520,300): it TURNS — the law this engine already runs
    # from ZARIA.02 — and its turn asks the lion's own record, which puts
    # it on (`A_MA_KORONE`) and calls the balloon he owns, `BAL_RAN` at
    # (14520,210). The two half-steps are the wear state's side words, the
    # column the arrival asks for; then TWENTY SECONDS OF NOTHING HELD,
    # which is the point: the walk to his balloon is `[A_GO_TO_BALON_L/R]`'s
    # own `G=400,0` capped at its `T=90`, so a held key is not what walks
    # him (the pin `lion::tests::the_ride_runs_the_chain_his_own_states_author`).
    # The ride itself is `[A_FLY_WUL]` — `G=0,0`, thrust only from the four
    # control keys — so the 16 s of held LEFT is what flies him; his balloon
    # pops on its own `A_DEAD` row's word, that word asks `[A_START_LAD1]`
    # (`G=0,200`), and `[A_LADOW]` sets him down.
    # THEN THE SAME CHAIN OPENS AGAIN, which is what this route is the only
    # witness of: the set-down's rows run out (`i24` — `[A_LADOW]`'s own 46
    # rows), a held RIGHT walks him back toward the crown (`w15`), the gap
    # before it takes a life and the turned crown's spot stands him up
    # (line 22: the checkpoint law from ZARIA.02), and there, standing on
    # the checkpoint, he is asked a second time — the inflation takes him up
    # again (`i26`). `[A_STAY]` answers `A_MA_KORONE(1)=K_GEN1` with no gate
    # and no counter and `[A_LADOW]` hands back to `[A_STAY]`, so the ride
    # is a cycle; the mount is the one placement the level wrote and nothing
    # spends it (the film reading §Q2, 2026-12-07 — both recordings land,
    # lose the ride, and are flying again seconds later). Bounded: the
    # script is 104 s of keys = 12 480 steps, the cap is 12 600. The SEP
    # answers back inside the route (three 20s) and one life goes into the
    # gap, which the level's own checkpoint pays for.
    'ran-01-ride|--mute --assets $COOKED_BUNDLE --spawn 14460,339 --steps 12600 --script w0.3,j,i1,a0.5,w0.2,i20,a16,i24,w15,i26'
    # The exit. The level's ground reaches x=28799 and `ran.blk`'s last
    # face is x=28880 — the two records the census names (answer 2, answer
    # 7) — and this route stands on that last ground strip and walks right:
    # `step_move` clamps his body band to exactly that face and the ending
    # pass hears the level's own edge end it BEFORE the gap can take a
    # life (combat::answer_the_levels_edge). The two lines the anchor keeps
    # are the far-face word and "the level's end has played".
    'ran-01-exit|--mute --assets $COOKED_BUNDLE --spawn 28400,298 --steps 900 --script w6'
    # THE SAME EDGE, REACHED IN THE AIR — the route the game's own
    # recordings take: the second playthrough ends this level without ever
    # leaving the balloon (the film reading §Q5, 2026-12-07). It is the
    # chain from `ran-01-ride` again — the turned crown at (14520,300), the
    # walk to `BAL_RAN`, the 18.4 s of inflation — and then nothing but
    # held RIGHT, for as long as the level is wide: `[A_RIGHT_WUL]` is
    # `F=1000,0` under `T=90`, so the ride's own cap is 90 px/s and the
    # distance from its mount to `ran.blk`'s last face is 14 297 px, which
    # at that cap is ~159 s of flight. The script gives
    # 165 s of held RIGHT; the anchor's
    # line says the edge answered at x=28848, which is `step_ride`'s own
    # clamp to the face (lion.rs `ride_fly`), so reaching it is one
    # comparison, exactly as on foot. `--steps` is 193 s of clock.
    #
    # ONE KEY IS NOT THE RIDE'S OWN WORD, and the record it overrides is
    # cited here rather than dropped: a ride that holds its boarding height
    # is a ride that pops the first balloon it reaches. Boarding puts his
    # foot line at the BOTTOM of the mount's own picture — `bal_ran_uj11a`
    # is 62×206 at (14520,210), so y=416 — and his flying box is the 100 px
    # above his foot line that `uj01` draws (a 64×108 frame anchored at
    # (30,107)). Every `BAL` the level places east of the mount hangs at
    # y ≥ 252, so at the boarding height the meet at (19424,252) ends the
    # chain 4.9 kr in (measured on these keys, 2026-12-07: "the balloon at
    # (19424,252) pops"). The 1.9 s of held UP is the ride's own
    # `[A_UP_WUL]` — `F=0,1000` under its own caps — and it takes him to
    # the level's OWN roof, `ran.suf` = `20,100,28800`, where the body band
    # stops the climb at foot line 156; above the balloons, along the roof,
    # the crossing is 159 s of nothing but the level's edge.
    #
    # WHY `--no-creatures` IS ON, MEASURED (the film reading,
    # docs/roadmap/v0.3-0.9.md §ON FILM, RAN.01, Q8): this level's sky is
    # a wall. `chmury.des` places 184 clouds, each authored `damage=100`,
    # every 150 px from x=200 to x=28 750 in three rows at y=80, y=90 and
    # y=100 — the whole width of the level, in three rows, not one band at
    # one end. The art is 76×16, so the ceiling's lower edge is y=116, and
    # the lion's flying box is the 100 px above his foot line: the two
    # meet at ANY foot line above 216, while the level's own roof
    # (`ran.suf` = `20,100,28800`) lets him climb to foot line 156. So a
    # flight that rises off the balloons dies at once (on these keys with
    # the cast armed: "the zwierz hits the lion for 100 at (14534,116)"),
    # and the only line under the clouds is foot line ≥217, which is where
    # the level hangs its balloons (y ≥ 252, and the meet ends the ride)
    # and where its birds stand (y=200..351, 15-20 per touch) and its
    # geysers reach (tops from 221, 33 each): a 35 px corridor, flown.
    # A ride-to-the-edge with the cast armed is therefore NOT reachable in
    # this engine's reading, and that arithmetic is written down in the
    # reading instead of being tuned away; what this route asks is the one
    # thing no other route of this level asks — that the edge answers while
    # the balloon carries him.
    'ran-01-ride-edge|--mute --assets $COOKED_BUNDLE --no-creatures --spawn 14460,339 --steps 23200 --script w0.3,j,i1,a0.5,w0.2,i20,u1.9,w55,w55,w55'
)
shot_routes=(
    # The opening picture itself: the whole 28 880 px level at rest — the
    # first picture in this repository that shows the world as its own
    # records' reach (the extent fix, answer 2, is what makes this shot
    # mean anything).
    'ran-01-rest|--mute --assets $COOKED_BUNDLE'
    # The same view with the launch word `--no-creatures` on it: no animal
    # body and no animal picture in its place (docs/testing-and-harness.md).
    # With 190 animals in the sky and on the cliffs this is the level where
    # that word weighs most.
    'ran-01-animals-off|--mute --assets $COOKED_BUNDLE --no-creatures'
)
feel_cmd="cargo run -q -p ll_game -- --level ran-01  # play it; the map's third arrow; the level ends at its own far face"
