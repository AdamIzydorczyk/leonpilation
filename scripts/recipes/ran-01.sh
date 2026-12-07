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
#  * the sky and the cliffs as what their shapes say: the load line of the
#    routes with the cast armed says `creatures alive: 197` — the 184 clouds
#    of `chmury.des`, the 12 birds the level's two `GEN_RAN` strips stream
#    (its `ptaki.des` places five members; six birds a strip is this engine's
#    density, cited at docs/engine-conventions.md §THE FLOCK'S DENSITY IS A
#    COUNT OF A STRIP) and the one `SEP_RAN`
#    (the census, docs/roadmap/v0.3-0.9.md §CENSUS RAN.01, answer 4) — and
#    the world is the records' own 28 880 px, not the back layer's 3 200
#    (answer 2). Every route carries the four lines the level's own records
#    are read into: the painted first layer as 3 983 walls for a ride and no
#    ground for a lion anywhere, with its end stage at x=25 600; the volcano
#    class read by its own state chains — 9 machines (6 `gejzer`, 3 `kamole`)
#    that stand while their own states show the vent and are flown through,
#    burning, while they show the column, 5 channels of `lawa` that are
#    never a wall and pay their authored damage once per eruption, and 119
#    pictures staying nothing; the 184 clouds as
#    painted scenery taking nothing; and the level's own `sep_ran` named at
#    his stone — (14 800,237), the top of the rock its own first-layer
#    picture draws in the middle of the volcano band
#    (docs/engine-conventions.md §THE LEVEL'S
#    VOLCANOES RUN THE STATE CHAINS THEIR OWN RECORDS WRITE and
#    §THE LEVEL'S OWN BIRD SITS ITS STONE IN THE MIDDLE OF ITS LEVEL'S
#    VOLCANOES — the user's laws of 2026-12-07, "volcanos should be solid",
#    "lava should be penetrable, but eruptions should be with some interval
#    to not give demage every time", and the tenth word's "one mistake,
#    fight with sep should be in the middle of vulcans with lava").
#  * the crown and the balloon: the ride his own states author (answers 5
#    and 6) — `ran-01-sky` flies the ride the LEVEL opens, from its own
#    balloon line to its first crown, and `ran-01-ride` flies the ride a
#    TURNED CROWN calls, which is the chain end to end.
#  * the level's VIEW, on the ride the level opens: `ran-01-sky` is the
#    route that reaches the drive's arithmetic — the picture runs the ride
#    record's OWN pace (`[A_RIGHT_WUL]` under its `T=90`), the balloon's own
#    motion neither speeds it nor stalls it, a balloon that falls behind the
#    picture is held at its left edge, and the view stops only at a ride the
#    level's own ground holds (the user, 2026-12-07; docs/engine-conventions.md
#    §THE RIDE STEERS FOUR WAYS AND THE VIEW KEEPS ITS OWN PACE). The meets'
#    positions are the evidence: the flock flies IN at the view's right edge,
#    so those moved with the picture — first meet x=931 → x=1 075, last
#    x=11 005 → x=11 780 — while the ride's own line, the crown at
#    (12 760,200) and the volcano band's nine prices did not move at all.
#  * the level's stages, as its own records separate them and as its own
#    picture stands in it: `ran-01-sky` ends its flock at the line
#    `ptaki.des` writes (x=12 250, west of the crown) and follows the level's
#    painted ridges with the keys the stage gives (its up and down, and since
#    the same day's second word its left and right states too; the drive is
#    stopped by
#    a tree of `plan1` at x≈1 745, and the user's word on that is "ride stops
#    couse blocks on tree and that is ok"); `ran-01-ride` flies the empty
#    kilometre on the other side of that line; `ran-01-guard` walks the
#    level's east end where its east flock ends (x=28 600) and pays the
#    meet of one of them, while the level's own bird sits the stone he
#    was placed at, 14 km west; and `ran-01-ride-edge` crosses the whole
#    of it in the air.
#  * the end this level writes: RAN.01 states no ending at all — no
#    `A_CHANGE_LEVEL`, no `A_ODLOT`, no `AC_XCHG_LEVEL`, `regions: []` —
#    so its end is its edge, the third door of the order the records write
#    (answer 7). `ran-01-exit` reaches "the level's end has played" in a
#    bounded run on foot, which is what the answer says proves it, and
#    `ran-01-ride-edge` reaches it IN THE AIR AND WITH ITS CAST ARMED — the
#    way the game's own recordings end this level (the film reading,
#    docs/roadmap/v0.3-0.9.md §ON FILM, RAN.01, §Q5, 2026-12-07).
#
# `ran-01-open` is the level's OWN opening, no `--spawn` on it: stage one
# of the sky (the user's law, 2026-12-07, docs/engine-conventions.md
# §The balloon ride… and roadmap Pass D) opens on the balloon, at the
# descriptor's x on the line the level hangs its own balloons at (y=252,
# the west-most `BAL`). What the first two seconds say IS the law: the ride
# reads, the level's balloon line reads, the drive starts with nothing held
# — and no bird is met yet: the flock is a drawn stream (the same day's
# eighth word, §THE FLOCK IS AN OBSTACLE STREAM, NOT A ROW OF PLACEMENTS),
# every pass waits out of sight behind the view's right edge for at least
# `flock_return_seconds`, and the opening is the level's own first ridge
# before any of it arrives.
cook_level="RAN.01"
needs_bundle=1
log_routes=(
    'ran-01-open|--mute --assets $COOKED_BUNDLE --steps 300 --script i1'
    # STAGE ONE OF THE SKY, RUN TO THE CHECKPOINT — the level's own first
    # stage, flown on the ride it opened. This is the route that answers the
    # user's law ("balloon should go forward without pressing button… the
    # first crown is the checkpoint"): the drive is the ride's own state, so
    # nothing held IS `[A_RIGHT_WUL]` and the balloon goes forward by itself
    # and holds its line — measured from the first tick, at the line the
    # level lets a ride open at (its stated balloon line y=252 stands inside
    # its own painted ground, so the ride opens at y=225, the load says so).
    # STAGE ONE ASKS THE UP KEY, AND THE SCRIPT IS THE ROUTE THAT READS IT.
    # Measured on idle alone: the drive carries the balloon from (40,225) to
    # x≈1 745 in ~20 s and stops there, against a tree of the level's own
    # first layer — the picture IS a wall for a ride, which is the law of
    # §THE LEVEL'S PAINTED FIRST LAYER IS A WALL FOR A RIDE, and the user's
    # word on it the same day: "ride stops couse blocks on tree and that is
    # ok". Measured with a temporary line in the frame loop (2026-12-07):
    # the idle drive is 0.75 px a physics tick — exactly the ride's 90 px/s
    # under its `T=90` cap — and it reaches x≈1 745 in ~19 s and stops
    # there. A route, then, is not one key: the script below is the measured
    # line of up and down corrections that follows the level's ridges from
    # its first tree to its first crown, generated against the shipped art
    # and kept here in full because the anchor is the argument. What the
    # flight pays, in its own log order: `ptaki.des`'s birds fly IN from
    # the view's right edge after drawn waits (the eighth and ninth words,
    # §THE FLOCK IS AN OBSTACLE STREAM, NOT A ROW OF PLACEMENTS) — six of
    # them, the strip's count the tenth word asked for — and
    # those the balloon meets are ENDED by their own `AC_ENEMY → A_DEAD`
    # (the meet asked of the balloon, not of the animal's gesture,
    # `combat::answer_the_balloon_meet`), 20 of shell each. The first is
    # met at x=1 075 — no sooner than a drawn wait and an entry flying
    # the slower speed at the ride's own pace put it there — and the last
    # at x=11 780, nothing of the flock east
    # of its own strip line x=12 250, 470 px west of it and 980 px west of
    # the crown. Nothing of
    # that flock is in the sky between there and the crown: the authored
    # strip outranks the view (`Creature::authored_bounds`, the user,
    # 2026-12-07: "after crown before stage with colorfoul lava birds
    # should stop appears"), and that gap is the level's arithmetic, not a
    # rule of this engine's. The level's
    # `SEP_RAN` is not in that sky either — he sits the top of the rock
    # its own first-layer picture draws at his column, (14 800,237), 100 px
    # east of the post `ran-01-ride` is stood on. The
    # anchor's arithmetic: 34 meets of 20 spends 680 of this level's
    # 1 000-point shell — the density asked for, paid at the authored 20 a
    # meet, and the reason this level's shell is 1 000 — and the `KORONA` at
    # (12 760,200) turns with 320 left and no life spent. `u1` at the end
    # climbs the ride to foot line 156 and into the volcano band's column
    # line — and that is the user's second order of the same day read on
    # film: "now its blocking at the end on lava from volcanno, but
    # shouldn't, lava should be penetrable, but eruptions should be with
    # some interval to not give demage every time and give oportunity to
    # move without hurt". The anchor keeps the passage through: nine burns
    # of the class's authored 33, one per placement — the `kamole` at
    # (13 463,290) pays twice, which is its own chain coming round again
    # (its 11 s of rows IS the interval, not a timer of this engine's) —
    # 297 of the 320 the crown left, and the ride finishes with 23 and no
    # life spent. Nothing blocks: the drive never stops inside the band,
    # and every price in it is paid by a picture, not a wall. (The 184 clouds are paint on the level's
    # second plane and take nothing, so this anchor carries no cloud blow;
    # the question-mark boxes are the level's own five and the harness pins
    # their draw with `--seed 0` — and each of them opens ONCE on this
    # route, one reward per crossing, the eleventh word's "suprise boxes
    # seems give rewards twice" (docs/gameplay-mechanics.md §Boxes and
    # powers, "THE PICK ANSWERS THE CROSSING, NOT THE TIME SPENT INSIDE
    # IT"). The script is ~150 s of keys; the cap is
    # 20 000 steps = 333 s.)
    'ran-01-sky|--mute --assets $COOKED_BUNDLE --steps 20000 --script u0.07,i1.75,u0.12,i1.72,d0.16,i0.38,u0.01,i13.77,d0.1,i0.59,u0.01,i0.72,d0.13,i0.54,u0.01,i0.56,u0.53,i2.14,d0.55,i0.46,u0.06,i1.66,d0.07,i0.72,u0.01,i1.29,u0.06,i1.68,d0.09,i0.55,u0.01,i6.9,u0.07,i1.73,d0.16,i0.78,u0.01,i13.38,d0.09,i0.96,u0.01,i0.35,d0.12,i0.92,u0.01,i0.19,u0.53,i2.13,d0.56,i0.31,u0.01,i0.12,u0.06,i1.66,d0.07,i0.79,u0.01,i1.23,u0.06,i1.68,d0.09,i0.48,u0.01,i6.97,u0.06,i1.75,d0.16,i0.29,u0.01,i13.86,d0.1,i0.68,u0.01,i0.62,d0.13,i0.45,u0.01,i0.65,u0.53,i2.14,d0.55,i0.47,u0.06,i1.65,d0.07,i0.79,u0.01,i1.23,u0.06,i1.68,d0.09,i0.47,u0.01,i6.97,u0.06,i1.75,d0.16,i0.3,u0.01,i13.85,d0.1,i0.68,u0.01,i0.63,d0.13,i0.46,u0.01,i0.63,u0.53,i2.15,d0.55,i0.46,u0.06,i1.66,d0.07,i0.8,u0.01,i1.22,u0.06,i1.68,d0.09,i0.47,u0.01,i5.92,u1'
    # THE LEVEL'S ONE CHAIN, asked at the crown in the middle of its world,
    # the cast armed. The spawn is EAST of the crown's strip edge: `dngani`
    # at (14 459,281) runs on the west edge of the ground strip the level
    # puts there (x=14 450…14 950 at y=339), and the walk west meets it —
    # which is itself half of what this anchor now keeps (the user,
    # 2026-12-07: "lava should be penetrable, but eruptions should be with
    # some interval to not give demage every time"): the walk pays the
    # authored 33 ONCE — the per-eruption `burned` word, and on the states
    # whose record names `[A_MIDDLE]=K_GEN1→[A_RUN1]` the eruption itself
    # ends at the touch (`combat::end_the_eruption_the_lion_ends`) —
    # and the walk goes on to the crown on its feet. The same strip is
    # under the level's own bird — his stone is the top of the rock that
    # picture draws at (14 800,237), 100 px
    # EAST of this route's post, and the route never turns east, so the
    # anchor carries only the load line that names where he is; what the
    # seated boss does when a body comes into him is open work (roadmap
    # Pass E). So: two steps LEFT and a hop
    # meet the crown at (14 520,300) from its east side, and it TURNS — the
    # law this engine already runs from ZARIA.02 — and its turn asks the
    # lion's own record, which puts it on (`A_MA_KORONE`) and calls the
    # balloon he owns, `BAL_RAN` at (14 520,210). The two half-steps are the
    # wear state's side words, the column the arrival asks for; then TWENTY
    # SECONDS OF NOTHING HELD, which is the point: the walk to his balloon
    # is `[A_GO_TO_BALON_L/R]`'s own `G=400,0` capped at its `T=90`, so a
    # held key is not what walks him (the pin
    # `lion::tests::the_ride_runs_the_chain_his_own_states_author`), and the
    # anchor keeps "the inflation runs out and he is aboard". Then SIXTEEN
    # SECONDS OF HELD LEFT on a ride whose own thrust is only what the four
    # control keys give it (`[A_FLY_WUL]` `G=0,0`), under the state's own
    # `T=90` cap — 16 s of one key is at most 1 440 px west, and where the
    # flight actually got to is what the anchor says (the same day's other
    # measurement, in `ran-01-sky`'s comment, is that the drive runs under
    # its own cap), into the band where the eruption's pictures stand
    # (x=12 930…15 935) — and the anchor says nothing about them, because
    # the ride flies it at its boarding line: boarding puts his foot line
    # at the bottom of the mount's own picture (y=416, the `ran-01-ride-edge`
    # note below), and every placement of that band stands on a post at
    # y=221…296 — under every column's base. The silence says a ride that
    # kept under the band, not one the band held. What the anchor
    # does say is the other half of the stage law: that band is between the
    # two flocks' strips (12 250 and 16 200), so a ride flown through it
    # meets no bird at all. `u1` then `i4` are the climb and the settle; the
    # route is bounded — 44 s of keys = 5 280 steps, the cap 9 000.
    'ran-01-ride|--mute --assets $COOKED_BUNDLE --spawn 14700,339 --steps 9000 --script a1.4,j,i2,a0.5,w0.2,i20,a16,u1,i4'
    # THE EXIT. The level's ground reaches x=28799 and `ran.blk`'s last face
    # is x=28880 — the two records the census names (answer 2, answer 7) —
    # and this route stands on that last ground strip and walks right:
    # `step_move` clamps his body band to exactly that face and the ending
    # pass hears the level's own edge end it BEFORE the gap can take a life
    # (combat::answer_the_levels_edge). The two lines the anchor keeps are
    # the far-face word and "the level's end has played".
    #
    # `--no-creatures` IS ON, MEASURED, and it is a word about this route,
    # not about the level. With the flock kept inside the strips its
    # records authored and streamed as a stream (the same day's eighth
    # word) at the tenth word's count, the level's east end is NOT empty of
    # birds: the east `GEN_RAN` strip ends at x=28 600, that line lies
    # INSIDE the clamped arena view, and `ran-01-guard`, below, is the same
    # keys with the cast armed and is met by one of them there. What this route is
    # for is the level's EDGE, which is a word about `ran.blk` and not about
    # a fight; the same keys with the cast armed — `ran-01-guard`, below —
    # is where the meets are anchored.
    'ran-01-exit|--mute --assets $COOKED_BUNDLE --no-creatures --spawn 28400,298 --steps 900 --script w6'
    # THE LEVEL'S END, WITH ITS CAST. The same ground and the same keys as
    # `ran-01-exit`, nothing left out. What it keeps now, measured, is the
    # meet ON FOOT — the bird-on-touch word in this engine's own words
    # ("bird on touch should die and give demage to lion", the user,
    # 2026-12-07): the walk is met by one bird of the east flock AT
    # x=28 600, the line its own record authored, its body is ended by its
    # own `AC_ENEMY → A_DEAD` and its authored `damage=15` comes off the
    # lion's energy (`combat::answer_the_meets_on_foot` — the same meet the
    # balloon asks, paid on foot), and the walk still reaches the far face
    # with the rest of the cast armed and 85 of energy. What it keeps
    # about the level's own bird is now a silence and one load line: he
    # sits the rock his own picture draws at (14 800,237), 14 km west,
    # and the arena holds
    # nothing of him — the tenth word's "one mistake, fight with sep should
    # be in the middle of vulcans with lava" over this engine's own staging
    # of the sixth word. (That staging was photographed, windowed, at the
    # time: 924 yellow-ish pixels at this view with the cast armed against
    # 53 with `--no-creatures`. That measurement is history now — the
    # arena's sky carries the flock, not the boss — and what the seated
    # bird looks like on his stone is a window question, which the feel
    # line below asks by hand. What to DO with him — his authored time=50,
    # his egg, the platform that falls — stays open work, roadmap Pass E.)
    'ran-01-guard|--mute --assets $COOKED_BUNDLE --spawn 28400,298 --steps 900 --script w6'
    # THE SAME EDGE, REACHED IN THE AIR AND WITH ITS CAST ARMED — the route
    # the game's own recordings take: the second playthrough ends this level
    # without ever leaving the balloon (the film reading §Q5, 2026-12-07). It
    # is the chain from `ran-01-ride` again — the turned crown at (14 520,300),
    # the walk to `BAL_RAN`, the 18.4 s of inflation — and then nothing but
    # held RIGHT, for as long as the level is wide: `[A_RIGHT_WUL]` is
    # `F=1000,0` under `T=90`, so the ride's own cap is 90 px/s and the
    # distance from its mount to `ran.blk`'s last face is 14 297 px, which at
    # that cap is ~159 s of flight. The script gives 165 s of held RIGHT; the
    # anchor's line says the edge answered at x=28 848, which is
    # `step_ride`'s own clamp to the face (lion.rs `ride_fly`), so reaching
    # it is one comparison, exactly as on foot. `--steps` is 193 s of clock.
    #
    # ONE KEY IS NOT THE RIDE'S OWN WORD, and the record it overrides is
    # cited here rather than dropped: a ride that holds its boarding height
    # is a ride that pops the first balloon it reaches. Boarding puts his
    # foot line at the BOTTOM of the mount's own picture — `bal_ran_uj11a` is
    # 62×206 at (14 520,210), so y=416 — and his flying box is the 100 px
    # above his foot line that `uj01` draws (a 64×108 frame anchored at
    # (30,107)). Every `BAL` the level places east of the mount hangs at
    # y ≥ 252, so at the boarding height the meet at (19424,252) ends the
    # chain 4.9 kr in (measured on these keys, 2026-12-07: "the balloon at
    # (19424,252) pops"). The 1.9 s of held UP is the ride's own
    # `[A_UP_WUL]` — `F=0,1000` under its own caps — and it takes him to the
    # level's OWN roof, `ran.suf` = `20,100,28800`, where the body band stops
    # the climb at foot line 156; above everything, along the roof, the
    # crossing is 159 s of one held key to the level's edge — what the
    # armed cast puts into it now is the flock, below.
    #
    # WHY THE CAST IS ON NOW, MEASURED, AND WHAT IT OVERRIDES. This route
    # used to run `--no-creatures`, because of an arithmetic about clouds:
    # the 184 pictures of `chmury.des` are authored `damage=100` each, which
    # read literally made the whole sky one balloon. The same day's records
    # say those 184 ride the level's `plan2` at 70/70 while every animal,
    # volcano, crown, balloon and lion state of it rides `plan1` at 100/100 —
    # they are the level's paint, not its melee, and the load says so
    # ("184 … painted scenery, they take nothing",
    # docs/engine-conventions.md §PAINTED SCENERY TAKES NOTHING). With that
    # read, the cast-armed flight runs. Measured on these keys it crosses
    # the eruption band on today's volcano law, and the anchor keeps that
    # passage: the walk to the crown pays the channel at (14 459,281) once
    # on foot, and the eastward flight at the roof line pays six of the
    # band's columns — (14 963), (15 235), (15 458), (15 575) and (15 768)
    # twice, that one's 7.5 s cycle coming round again while the ride was
    # still inside. One price per eruption (198 of the 1 000-point shell),
    # and no face of the band stops the drive: the anchor's last two lines
    # are still the far face at (28 848,156) and "the level's end has
    # played". What the roof line is for, now, is the level's own
    # geometry: the level lets a climb reach foot 156, the band's columns
    # reach the roof line and are paid for, and its vent pictures stand
    # below it, on the ground the level put there. And the flock's lines
    # are drawn now, not fixed: the same sitting's ninth word (roadmap
    # Pass G) draws every pass's flight line within 300 px of the post
    # its record placed the bird at, so the east flock reaches every line
    # the level has, the roof included — and this flight carries it:
    # forty-nine meets, at that trio's own authored `damage=15` (the census,
    # Pass E), 735 of shell from the 802 the band left, arriving at the
    # face with 67. That is the tenth word's density, measured on the
    # highest line the level has: six birds of the east strip, the first
    # met at x=16 272 — 72 px EAST of the line its record authored, so the
    # stage break the level wrote still holds — the last at x=28 372,
    # inside it. An obstacle stream that costs the way and still ends at
    # its own edge, not one that blocks it.
    'ran-01-ride-edge|--mute --assets $COOKED_BUNDLE --spawn 14700,339 --steps 23200 --script a1.4,j,i2,a0.5,w0.2,i20,u1.9,w55,w55,w55'
)
shot_routes=(
    # The opening picture itself: the whole 28 880 px level at rest — the
    # first picture in this repository that shows the world as its own
    # records' reach (the extent fix, answer 2, is what makes this shot
    # mean anything).
    'ran-01-rest|--mute --assets $COOKED_BUNDLE'
    # The same view with the launch word `--no-creatures` on it: no animal
    # body and no animal picture in its place (docs/testing-and-harness.md).
    # With 197 animals in the sky and on the cliffs this is the level where
    # that word weighs most — and since 2026-12-07 it is also the picture
    # where the level's own gas is NOT drawn over the figure it covers
    # (`present::gas_sprites`), because the 102 `dym` pictures of
    # `dymy.des` are placements and placements are what that word drops.
    'ran-01-animals-off|--mute --assets $COOKED_BUNDLE --no-creatures'
)
feel_cmd="cargo run -q -p ll_game -- --level ran-01  # play it; the map's third arrow; the level ends at its own far face. NOT yet window-verified for feel: the boss on the rock his own picture draws at (14 800,237) in the volcano band — three on the picture at once is a number to be watched by eye, and the fight itself has no end the level gives him (his authored time=50 and the platform that falls when the lion leaves are open work; his egg now rides his record and the bundle carries its two pictures — 45 sheets at load — but nothing asks him to throw it yet, roadmap Pass E/Pass J)"
