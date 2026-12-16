---
type: reference
---

# Audio — the bank, the level's list, and the laws that play them

ZARIA.01 speaks with its own sounds: a list the level wrote, files the CD
shipped, a tune the level named, and the exact rates it asked for. This page
is the reference for what the engine carries (the bank, the 27-row list, its
table) and the explanation of the laws behind them.

## The bank — the CD's `SOUND` container

The shipped `SOUND` container holds **291 records — 269 `.WAV` and 22 `.MOD`**
— and every WAV payload is a plain RIFF/WAVE stored verbatim.

| what | count | notes |
|---|---|---|
| `.WAV` records | 269 | all PCM **mono** |
| — 8-bit unsigned | 262 | `0x80` is silence — measured over every file, since a signed reading clicks on every one |
| — 16-bit | 7 | |
| `.MOD` records | 22 | whole modules, one of them the level's tune |

A chunk claiming more than the payload holds is CLAMPED and skipped rather
than an error — `OGIEN1.WAV` and `K2KROK1.WAV` declare trailing `LIST`s of
2.68 GB and 2.32 GB in a 15 kB file; `fmt ` and `data` come first in every
shipped file, losing a playable sound over a corrupt trailer is the wrong
trade, and both files are named in the tests so the clamping stays a
decision.

**What the cook does:** it reads the level's own list, copies each file
VERBATIM into the bundle (`assets_cooked/zaria-01/sounds/`, 27 files,
384 kB), and keeps every row in `manifest.sounds[]` — index, name, path, the
asked `play_rate`, and the `fmt ` read off the file itself (FORMAT_VERSION
25). The music the descriptor names (`muzyka=zaria.mod`) is carried as BYTES,
verbatim into `music/` (FORMAT_VERSION 30).

**What the mixer is:** `crates/ll_game/src/sound.rs` opens the machine's own
output device (`cpal`) once at load. NO volume is authored anywhere in the
shipped data, neither in a level nor in the bank, so one master gain is
ENGINE LAW: **0.55** (`sound::MASTER`) — head-room, because the bank's peaks
sit at full scale and two of them landing in the same frame must not clip.
The mix sums in f32, so a mono sample reaches both channels at one gain,
never two; a voice contributes until its last frame and is dropped at the
start of the next callback. The device is OPTIONAL, and so is hearing it:
with no output device, or with `--mute`, this is a quiet level and the
simulation cannot tell the difference.

The player's own dials — the OPCJE screen's two volume bars — are two
multipliers on the mixer: one for TUNES (the level's module, a
deflation's tune) and one for the world's sounds, each 0.0..=1.0 on top
of the master, applied to every live voice as it is read
(`sound::Mixer::{music_gain, effects_gain}`, asked by
`sound::Sound::set_gains`; `the_two_bars_move_tunes_and_the_worlds_
sounds_apart` pins that one bar moves only its kind, live). They are a
speaker choice like the config's `audio` master, not a level's word —
"NO volume is authored" stands — and they change nothing the simulation
can tell: a level that names no tune, and a run whose bars both stand at
silence, are the same quiet, and both bars at silence IS the launch's
mute word, kept in step from the screen (asked 2026-12-02: "audio isnt
on/off there are sliders to change volume").

## The sounds — every row the level names, and what asks for it

`ZARIA1.DES` names the level's own sound list — `sample=sample.des` —
and the level's `ETAPY` block carries that file: **27 rows of
`name,rate`**, and ROW ORDER IS THE INDEX. The engine keeps that law:
it never carries a table of its own, it asks for a row by INDEX (an
authored `sample=` word on a state, a creature or a placement) or by the
level's OWN WORD (a name from that list, at the edge of a state the
simulation already runs). Every sample is played **at the rate the level
asked for** (`16400`, and `13400` for the one row that asks lower) —
the asked-rate law is part of the authored sound, not a detail. This is
the whole list, and what makes each row heard in this game today; lengths
are at the asked rate.

| row | the level's word | len | who asks, and when |
|---|---|---|---|
| 0 | `miecz.wav` | 0.07 s | the lion's weapon blow — asked at the row of `A_FIGHT*` where the arm reaches, one per blow, never one per press |
| 1 | `jump.wav` | 0.48 s | the edge of the jump (`A_JUMP`, `A_JUMP_S`) |
| 2 | `metal.wav` | 1.64 s | **standing**: the radio's song. The sit's own rows ask row 2 (`A_BORRING`, `sample=2` at its first `smpauto` row); the voice stands and loops while the radio is on, and the level's tune ducks under it — the authored `VOL_MUSIC` walk 170→120→80→40 down the sit, 60→110→190 back up the stand |
| 3 | `katapult.wav` | 0.51 s | the catapult asks it at the seventh row of its own ten-row `A_RUN` — the whip of the throw. The fling itself does not play it |
| 4 | `wpad.wav` | 1.13 s | the edge of going into the water (`A_WPAD`, "fall in") |
| 5 | `sep.wav` | 0.84 s | the SEP in pain, asked by its own `A_DOSTAL` rows |
| 6 | `drab.wav` | 1.20 s | the ladder's `A_DROP`, at its second row |
| 7 | `rzut.wav` | 0.65 s | the fruit leaving the hand (`A_RZUT` row 4, `A_RZUT_UP` row 4) |
| 8 | `kilof.wav` | 0.11 s | one pull of the pickaxe at the rock — at the state's `m`-word row, which IS the visible blow. Asked at the press it rang 0.8 s before the picture hit the wall |
| 9 | `kokos.wav` | 0.52 s | **collecting the coconut** (2026-11-30, the user: "kokos.wav should be a sound of collecting coconut(pocisk)"). The 16 `POCISK` placements name no row at all, which is why the fruit was the only silent pickup; the level's row and the fruit's art are the SAME word — `kokos.wav` against `kokos.ani`, sheet `pocisk_kokos` — so this is read off the level, not invented. An authored `sample=` on a fruit placement would outrank it |
| 10 | `przedm.wav` | 1.30 s | taking a TOOL off the map: both tool groups write `sample=10` on their member lines (`KIJ.GRP`, `KILOF.GRP`) — `przedmiot`, "object" |
| 11 | `nosor.wav` | 0.74 s | the rhino in pain, asked by its own rows |
| 12 | `au.wav` | 0.40 s | the lion's cry — answers the HIT (teeth or a thrown body), not the animal that dealt it, and never the fruit's row |
| 13 | `liszka.wav` | 0.37 s | the lizard in pain |
| 14 | `balon.wav` | 0.36 s | a balloon popped for energy: the class's own word (`balonik.ani`), authored on its `A_DEAD` too |
| 15 | `pajakat.wav` | 0.23 s | the spider attacking, at its first row |
| 16 | `pajakde.wav` | 0.37 s | the spider dying |
| 17 | `spider.wav` | 0.37 s | **silent** — nothing in the shipped data names it and the spiders' rows are `pajakat`/`pajakde`. The bundle keeps it because the level wrote it |
| 18 | `korona.wav` | 0.96 s | the crown's placement (`sample=18`), at the touch that marks the checkpoint |
| 19 | `surprise.wav` | 0.34 s | a question-mark box opening — both its lines write `sample=19`, and it plays whether or not the box had a gift: the word is on the opening |
| 20 | `liszkat.wav` | 0.24 s | the lizard attacking, at its third row |
| 21 | `sepat.wav` | 0.69 s | the SEP attacking, at its fourth row |
| 22 | `nosoat.wav` | 0.66 s | the rhino attacking, at its first row |
| 23 | `nosode.wav` | 1.13 s | the rhino dying, at its fourth row |
| 24 | `lewglaz.wav` | 0.48 s | the boulder: asked at the press that STARTS the work — `lew` + `głaz`, the lion and the boulder, the only row naming that pair |
| 25 | `lewzwody.wav` | 1.02 s @13400 | the way out of the water (`A_WYJSCIE`, "the lion in the water"). The one row of the list that asks a LOWER rate: the sound of him in the water is pitched down |
| 26 | `wodospad.wav` | 2.63 s | **standing**: the falls run. Asked every physics tick while a column flows, its level re-set by the distance law (`sound::carry`) — walking up to the water is a rise, not a switch |

Around those rows:

* **the level's tune** — `zaria.mod` for ZARIA.01 (`lew.mod` for
  ZARIA.02), rendered once at load, looping at the frame its own table
  comes back to; it starts with the level (after the title card comes
  down), `M` stops it and starts it again, the radio stands over it, and
  it is off while a chapter film owns the speakers;
* **the films' own audio** — the `.MOV` tracks, played by `play_film`
  for exactly as long as the film runs;
* **the tune a lost life plays** — see "The death tune" below;
* **the silences** — `--mute` or no output device and the level runs
  silent (the same code paths, no voices at all); a state, creature or
  placement the level said nothing about is silent, and that silence is
  the level's, not a gap in the engine.

## The audio laws — why the game sounds like the level

Two laws carry most of the table, and they are why the game sounds like
the level rather than like an engine guessing:

* **a thing asks at the row its own art plays at** — creatures
  (`Creature::just_asked`) and machines (`Gadget::just_asked`) report
  the row their `smpauto` rows name, on the clock their art runs at.
  Nothing in the engine decides *when* a hit, a drop or a throw sounds;
* **standing sounds state the world, they do not edge it** — the caller
  says "water is flowing at x" every tick and the mixer hears one voice
  whose level drifts with the walk.

### The sample-index law — ROW ORDER IS THE INDEX

A `sample=` ON A PLACEMENT IS AN INDEX INTO THE LEVEL'S OWN LIST, and that
list is in the shipped data. `ZARIA1.DES` names it — `sample=sample.des` —
and the level's own `ETAPY` block carries that file (`SAMPLE.DES`, 476
bytes): 27 rows of `name,rate` in the order the level wrote them, and
ZARIA.01's are the game's own verbs (the `the level's word` column of the
table above). Five placements use the index: both tool groups' member lines
(`KIJ.GRP`, `KILOF.GRP`) ask `sample=10` → `przedm.wav` (`przedmiot`,
"object" — taking a thing off the map), `ANI2.DES`'s `KORONA` asks 18, and
`ANI1.DES`'s two `SURPRISE` lines ask 19. A box's `sample=` was never a
global sound id. The reference project
wrote this map off as absent from the shipped data ("`.des sample=sound.des`
(logical-name → WAV map) is absent", its PLAN §SFX); it is not absent, and
the law holds level to level — KADMAR.07 writes its list as `SAMPLE.LST`,
SADES.06 as `SOUND.DES`, and SADES.06 names `strzal1.wav` TWICE, at 32 000
and at 8 200. The row is the index, not the file: both rows exist, the bytes
are one.

The names carry one more law: a row is named for THE THING THAT MAKES THE
SOUND, with `-at` for its attack and `-de` for its death (`pajakat` /
`pajakde` for the `PAJAK`, `nosoat` / `nosode` for the `NOSOROG`, `sepat`
for the `SEP`), and a two-word row names the pair: `lewglaz` is `lew` +
`głaz` (the lion and the boulder), `lewzwody` is `lew` + `wody` (the lion
in the water). That law is what the level's rows LOOK like; the engine
reaches a row by name only for things the level's own scripts do not speak
for — its `A_*` states do all the talking for anything that has a script.

**The names are not the binding — the states are**, and the level says so
on their own headers. A script state writes `sample=N` and puts `smpauto`
on one of its rows: N is a row of the list, and the row carrying the word
is where it is asked — the same property the crown and the boxes use under
their placements (`PlacedObject::sound`). ZARIA.01 writes it for 47 of its
script states — the lion's verbs (in both his scripts, walking and
swimming), every animal's attack, hurt and death, its own waterfall, its
catapult and its ladder — naming 22 of the level's 27 rows:

```text
LEW.ZAR/LEW.MOV  [A_FIGHT] 0 — two rows ask it (`9,100,smpauto`,
                 `15,100,smpauto`), the first writes ATC_ON: the blow,
                 not the wind-up
                 [A_KILOF] 8 (`5,300,smpauto` twice; its own loop word
                 re-runs the rows around the first) · [A_KAMIEN] 24
                 [A_RZUT] 7 · [A_JUMP] 1 · [A_DOSTAL] 12 first row
                 [A_BORRING] 2 `7,400,smpauto` ← metal.wav
LEW.ZAR/LEWPL.MOV the same script again (the swimming lion)
LICHA3.MOV     [A_ATAK] 20 · [A_DOSTAL] 13 · [A_DEAD] 13
NOS.MOV        [A_ATAK] 22 · [A_DOSTAL] 11 · [A_DEAD] 23
SEP.MOV/SEP2.MOV [A_ATAK] 21 · [A_DOSTAL] 5 · no A_DEAD
PAJAKZ.MOV     [A_ATAK] 15 · [A_DEAD] 16
SPLYW.MOV      [A_RUN] 26 ← the water names its own fall
KAT.MOV        [A_RUN] 3 · DRAB.MOV [A_DROP] 6
```

What the index settles: the louse is answered by `liszka.wav` — a LIZARD's
row, for a class named `LICHA`, a louse, and the same row is written for
being hit AND for dying; `SEP` has no death sound at all (no `A_DEAD` row
exists in its script, so the level's vulture dies silent, and that is the
level's silence); and `metal.wav` — the row no name law could explain,
`metal` for a lion — is not a sound effect at all: it is the rest of his
Walkman. And `nosor` (the rhino's pain) is not `noso` + anything, which is
why no name law could ever have found it: **no class name is matched to a
row anywhere in the runtime now**, and `spider` still plays on no event,
because nothing in this level names it (states included).

### The asked-rate law — the rate the level ASKS, not the rate the file was recorded at

The second number on each row is the RATE TO PLAY AT, and it is not the
rate the file was recorded at. ZARIA.01 asks 16 400 Hz for 26 of its
sounds and 13 400 Hz for one — `lewzwody.wav`, the lion in the water —
while the files behind them are recorded at 11 025/16 000/16 726/22 050 Hz.
And of the whole bank, exactly ONE file is recorded at 16 400: a bank made
FOR this list. So playback resamples, and a sound played at its own
recorded rate is not the sound the level authored.

The asked rate is applied ONCE, at load, because it is a PITCH and a LENGTH
at once — not a playback hint:

```text
output[k] = input(k · play_rate / device_rate)        ENGINE LAW
```

so a loaded sample holds `frames · device_rate / play_rate` samples and
lasts `frames / play_rate` SECONDS, and playback after that is a straight
read, one frame per device frame. Linear interpolation only: every asked
rate here is BELOW a modern device's, so the conversion only ever
interpolates — nothing to filter away. A row whose rate does not read like a
is played at the rate its own file was recorded at, and the level says so —
the alternative is a sample stretched to nothing or to everything.

WHY `lewzwody` MATTERS MORE THAN ITS NAME: of the 27 rows, 26 ask 16 400 Hz
and exactly ONE asks lower — 13 400 — and that one is the lion in the water:
the level pitched his underwater voice DOWN, as a number in its own list and
not as an effect. The arithmetic is measurable, and measured (2026-11-30):

* `przedm.wav`: 21 328 frames at its OWN 11 025 Hz — 1.93 s of file —
  and 21 328 / 16 400 is 1.30 s, which is what the level asked and plays;
* `korona.wav`: 15 298 at 16 000 → 956 ms of file, 933 ms played.
  `drab.wav` is recorded at 11 025 Hz and its row asks 16 400, so it plays
  UP: 13 232 frames, 1.20 s of file, become 806 ms;
* `lewzwody.wav` is the one row asked DOWN: 16 298 at 16 000 → 1.02 s of
  file, played at 13 400 → 1 216 ms.

### The standing-sound law — a standing sound is not an event, and it is heard where it is

`Sound::stand(name, level)` / `stand_off(name)` take the row's NAME and are
idempotent, so the caller asks from the STATE of the world every tick —
`a fall is flowing, and its water is this far off` — instead of hunting for
the tick that state began, and the sound cannot drift out of step with the
water. The distance is the level's geometry: `Waterfall::water_distance`
measures to the `STRUMIEN` column it drew, crest to pool. What a distance
is WORTH is the engine's, and that number is the most invented one here:
**full within 150 px, silence past 450, a straight line between them**
(`sound::carry`). ENGINE LAW, because nothing in the shipped data states a
volume or a reach — no level, no object, no sample row. The two numbers are
read off this level's own geometry: its columns are 50 px of water placed at
x = 1 076, 1 174, 1 274 — 200 px apart — so "full" is a column plus a
stride and "gone" is well inside the gap to the next one. The lion's
authored start (50,640) is a thousand px along x from the nearest of them
and the falls are NOT heard from where the level begins, while walking down
to the pool is a rise. Asking once per physics tick (8.3 ms) is a fade for
anything that walks and a cut for anything that teleports.

One voice, not three: the level wrote ONE row for its three columns, and
three copies of one sample in a frame is three times the same noise, so the
sound is aimed at the nearest column that still flows. A standing voice
starts again at its first frame when it reaches its end: the level authored
a LENGTH and not loop points, so the join is the raw one (ENGINE LAW) and
the sound of running water is heard as running — it is never dropped to make
room in the voice pool, since dropping it would be a lie about the world.
The pool itself is silent, because this level's list
has no row for a lake: `lewzwody` is the lion in the water, `wodospad` is
the falling of it, and nothing else.

```sh
RUST_LOG=info,ll_game::sound=debug cargo run -p ll_game -q -- --spawn "1500,190" --steps 600 --script "w4.9"
#   [DEBUG ll_game::sound] sound: wodospad.wav plays for 2685 ms at the asked rate, standing
```

The sound follows the state of the water, not the existence of the level:
`--dry-falls` logs no `wodospad` line, and closing one of the three columns
(pry the boulder at (1420,231) — "waterfall at (1090,610) closed") leaves
the sound running while two still flow; it stops with the last one. A walk
from the level's own (50,640) (`--steps 700 --script "w6"`) logs none
either; near the water it is there (`--spawn "780,600" --steps 600
--script "w2"`) — between the two what is heard is a slope (`sound::carry`:
full at 150 px, gone past 450).

### One press, one sound — the row repeats, not the key

The sounds are short (`pajakat` is 0.24 s) and one state asks once, not one
row per tick of the window. The same ask-when-the-row-comes law answers a
state that LOOPS: `A_KILOF`'s rows end in `GOTO_REL 3` and every pass of
them is one pull at the rock — the level's own log says "-40 px a pull over
1.00 s, the blow at 0.80 s into each pull" — so `kilof.wav`, 0.1 s of one
chip, is asked at the BLOW of every pass (`Lion::just_chopped`): the row
its `m` word commands the lift is the row the art draws fully extended into
the rock, and its animation cycles the retained rows at uniform steps, so
that row IS the visible blow — 96 ticks into its 120 (asked at a pass's
first tick the chip rang 0.8 s before the picture hit the wall, a desync,
2026-11-30). Played at the key press alone, a seven-pull climb sounded like
one tap; played per pass it is what the state says it is: seven pulls. What
is NOT repeated is the press: the press is one sound, and it is the row,
not the key, that repeats — the same law the sword row carries ("one per
blow, never one per press").

### Things ask at the row their own art plays at — animals and machines

The animals are not asked by name — THEY ASK: their states' `sample=` +
`smpauto` pairs go straight to `Sound::play_index`, and
`Creature::just_asked` / `Gadget::just_asked` report the asked row on the
clock the art runs at (`ask_at` sums the row durations exactly as
`strike_rows` sums them for the reach), so one attack, one pain and one
death are one ask each, on the frame the art moves. Where the level wrote
the ask before its own bite (`PAJAKZ.MOV` and `NOS.MOV` write it on their
FIRST row and arm the bite at rows 6 and 3, so taken as written the spider
hisses through its whole wind-up and the rhino grunts 0.3 s early), the
ATTACK is asked at the LATER of the row written and the row that opens the
reach (`ask_at_strike`) — asked again with the level running, the ear
called that wind-up hiss a desync (2026-11-30) — while HURT and death stay
exactly as written (reactions: `NOS.MOV`'s `[A_DOSTAL]` bellows on its
first row because that row IS the tick the blow lands), the BITE stays
where `ATC_ON`…`ATC_OFF` arm it, and the machines keep their authored
rows — `katapult` at the seventh row of the catapult's ten, `drab` at the
second of the ladder's unrolling, sounds no reading of the names could
ever have produced. The lion has no state-driven ask yet: his blade takes
the first tick of his own `ATC_ON`…`ATC_OFF` window
(`Lion::fight_hit_open`; one `miecz` row answers the machete and the
packa alike — ENGINE READING, and a swing interrupted before its window
opens is silent, because nothing was swung). What no state speaks for —
his verbs and the water — is asked by the row's authored name; a level
whose list does not carry that word is silent for that event, so a
different level's list changes what is heard and nothing else.

THE SAME LAW, RUN BY EVERY MACHINERY THAT RUNS ROWS (the user's
sixty-second word, 2026-12-10: "also check that all level sounds are
used"). The ask is one reading — `rows::the_sample_this_row_asks`: the rows
carrying `smpauto`, and a state that names a `sample=` and writes no such
row asks it at its first row — and it is asked by whatever runs those
rows: `combat::ask_the_rows_word` for a placed state chain (so the level's
volcanoes bubble on their `[A_RUN]` rows and roar on their eruption rows,
and its lightning thunders on the bolt's), `Creature::advance_playback` for
an animal's own state that merely RUNS (so RAN.01's flock calls on row 1 of
its `[A_RUN]`), the stage machine at the moment its state begins, and — at
the word of 2026-12-11, which found the last of them — the body in the air,
drawn by a state of its own record and with no one to ask for it
(`Thrown::sound_of_the_running_state`; the user, at RAN.01's arena:
"boss fight has no voices, (no attack, no pocisk fly, no explosion) check
it that something leave in files". The files leave them: that vulture's
`POCISK` writes `[A_RZUT] sample=7` with `1,20,ATC_ON, smpauto` on its
FIRST row — `swist.wav`, and the row is the one its area opens on, so the
whoosh and the reach begin together — and `[A_DEAD] sample=8` with
`2,200, smpauto`, `trzas.wav` 200 row-ms into the burst's own rows. The
cook carried both since PR-551 and the game played neither. Measured at
the arena, `--spawn 14700,339 --steps 6000`: 16 bodies let go, 16 asks of
row 7 and 16 of row 8, beside the `vulstart.wav` of his `[A_START_FLY]`
that already sounded). Pinned by
`thrown::tests::the_thrown_body_asks_the_sounds_its_own_record_writes`.
Two words of that record are still not reached, and named as not reached:
his `[A_FLY_R1] sample=10` (`vulture.wav`) waits on a `K_GEN3` nothing in
his leaf or this engine's stage raises — his circle runs the other four
flight states — and the lion's own cry is asked by name as `au.wav`, row
12 of ZARIA's list, which RAN.01's list does not carry: that level's lion
writes no attack states at all, so on that stage nothing is asked and the
ask stays silent. Two things follow that the name law could not say: a word a placed state asks
is ONE VOICE, not one voice per placement (`Sound::play_row_word` beside the
one-voice-per-event `Sound::play_index` — 52 lightnings placed at no offset
from one another are one thunder, not fifty-two), and it is asked only in
the picture that holds the thing running it. An ANIMAL's call is the excep-
tion to the first of those two (`Sound::play_row_word_voice`, asked by the law
at §THE CALL IS ASKED AT THE BITE, NOT ALONG THE FLIGHT ROWS below). The law,
its measured numbers
and the rows it still leaves unsaid are in `docs/engine-conventions.md`,
§A STATE'S ROW WORD IS ASKED AT THE ROW ITS RECORD NAMES IT; the census of
a level's whole list is read from a run's own log at `RUST_LOG=debug`, which
names every row its records reach.

ONE THUNDER PER BOLT, AND THE BOLTS AT THE STORM'S PACE (the next word the
same day: "lightings appears much to often" — and the numbers, "lighting should
appears randomly, between 10-20s"). The row-word law and the picture gate
together still left 52 lightnings thundering twice a second, because every one
of them runs a 500 ms cycle in phase; the level's own hold word (`time=100,150`
on those rows) is 62…94 ms at that clock and answers nothing. `level_build::
Storm` is what decides WHEN a bolt may appear — one at a time, at the placement
the picture holds nearest the lion, at a gap drawn between 10 and 20 s — and
each bolt asks its `grzmot.wav` exactly once, at the row its own record names
it, so the census of a route like `ran-01-sky` is one clap per bolt — thirteen
in its 175 s where the picture gate alone had left 367. The light the bolt brings over the whole screen
(`present::the_storms_light`) belongs to the picture, not the mix; both halves
and their numbers are in `docs/engine-conventions.md`, §THE LEVEL'S OWN
LIGHTNING IS NOT THERE BETWEEN ITS FLASHES.

ONE CALL PER BIRD, AND THE FLOCK AT ITS OWN RHYTHM (the word after that, same
day and same stage: "currently sounds of birds sounds like looped" — and, at the
options, individual birds at their own 20…45 s, "Sparingly", at most two copies
of a call at once). The row-word law as first shipped answered the flock with the
same filter that makes one thunder out of 52 lightnings, and on a bird that is a
tape loop: `GPTAK_RA [A_RUN]` is a 2.45 s cycle of seven rows, its row 1 asks the
level's 10.7 s `ptactwo.wav`, and with any bird in the picture some bird
re-asked it within 2.45 s of its end, forever. So an animal's ask starts its own
voice (`Sound::play_row_word_voice`) when its OWN drawn gap is up
(`creatures::CallDraw`, `tunables.animal_call_gap_seconds` = 20 plus
`tunables.animal_call_gap_rand_seconds` = 25 in `config/game.ron`), up to
`animal_call_voices` = 2 copies of one call at a time, and an animal the cap
refuses stays ready rather than queued. A new animal's gap starts UP, so a flock
announces its arrival. (Two words the same day narrowed that gap: a call asked at
a bite needs no wait of its own, and the wait is left to the class of record that
has no blow to catch — see the last paragraph of this section.) (The gap is what the two passes below narrow: it is left to
the class whose record gives it no blow to catch; a call asked at a bite needs no
wait of its own.)

THE CALL IS ASKED AT THE BITE, NOT ALONG THE FLIGHT ROWS (the word after that,
same day again: "mayby better sync sounds with animation of attack"). That
flight cycle is seven rows of nothing but flying, and the same record's
`[A_ATAK]` — 14 rows, blow armed on its `ATC_ON` row, `contact` set — writes no
word at all; the two animals in the shipped data whose authors DID want a bite to
sound like something (kara-07's frog names its level's list row 28, ZARIA.02's
crocodile row 30) put it there, and `ask_at_strike` already asks those at the
strike since the ear's
ruling of 2026-11-30 that a sound leading an animation reads as a desync. So an
animal's call is asked at the second its own blow goes out
(`Creature::call_to_ask`) — the WORD still the record's, the level-list row its
running state names, and the moment the same one the hit and the art open on. (The two
paragraphs below moved that moment to the animal's attack state opening and cut the
length to that state and its re-arm; what did not move is the rest of this paragraph.)
An animal with no strike in its record asks at the row it wrote, exactly as
`ask_at_strike` falls back; an animal whose attack writes its own word gets no
call on top. Every other word an animal's states write keeps its own row
moment, and an animal with no call of his own still asks his states' words — the
first pass of this drained the call only and swallowed RAN.01's own bird's
take-off, which the run's own census caught (`row 9`: one start, then none). On
the measured route the trigger is the level's own fights: 44 attacks, **4**
starting a bird's own copy and **14** refused at the cap — and every one of those
four starts in the same second as the attack that asked it. Those four are the
number of that pass; the word after it moved the count, not the sync (below). The
law, why the gaps are drawn from a stream of their own, and the measurement are in
`docs/engine-conventions.md`, §AN ANIMAL'S OWN CALL IS ITS OWN VOICE.

THE CALL IS THE ATTACK, AND THE FLOCK CARRIES IT ON (the words after that, same
day: "currently sounds like long loop after first attack and long silence event
when apperas new attacks", then "seems that only it works on hit not on attack
animation", then "1. bird sound starts at attack and is continued bit longer after
that 2. if other bird attack meantime continue bird sound 3. dead bird, end of
sound or continue if meantime appears attack"). All three halves were measured
before anything was changed. The level gives its whole flock ONE row of its list:
`ptactwo.wav` is 10.75 s of continuous chorus at 8-bit mono, with no silence
inside it and no phrase that repeats — its autocorrelation never reaches 0.03 — so
a single ask of it is a bed, and that is the "long loop". Asking it at the row the
blow is armed on was the next wrong quantity, measured on the shipped records the
same day: this one record's four attack variants arm their blows 0.09, 0.06, 0.44
and 0.31 s into attacks of 1.23, 0.88, 0.70 and 0.50 s, so two of four birds
chirped for a fifth of a second at the end of their animation and the picture
disagreed with the sound. So the row is played as a WINDOW of itself
(`Sound::hold_row_word_window`): from the row its `[A_ATAK]` opens on, for the
seconds that state runs, plus the animal's own `attack_cooldown` re-arm on top —
2 025 ms and 1 675 ms of the 10.75 s recording for this level's two variants,
which is 1 225 + 800 and 875 + 800. The sound therefore starts with the animation
the player sees and is continued past it for exactly as long as that bird could
strike again: the tail is an engine number the animal's own body waits on, not a
new one. Each animal starts it at a place of its own in the recording, drawn once
from `creatures::CallDraw` and kept, so four birds of one file are four birds and
not one bird four times; and a bite that lands while the call sounds **carries
that same voice on** — it moves the voice's end to its own and starts nothing, so
the flock calls as one voice while it is attacking and the voice ends by itself
when the attacking stops. That supersedes the two-copies cap of the earlier
paragraph for this class: the cap counted overlapping copies, and these do not
overlap; the cap and the drawn wait stay for the class whose record gives its call
to a running state with no attack to ride. The last point is a hold: one animal at
a time holds a row's call — the one whose bite opened it, or the one that last
carried it — and the sound ends when THAT animal dies (`Sound::end_row_word`, cut
at the read position, no invented fade), while the death of a bird whose call
another bird carried on is silent. A row SHORTER than the window is played whole,
which is what every other animal's call in the shipped data already is — the
longest of the others is ena-03's gull at 3.08 s, and the frog, crocodile, cobra
and gorilla are 0.2…1.9 s — so the trim bites exactly the one long sample in the
data, and nothing is stretched. Measured after, same route and seed: of 44
attacks, **22** reach the mixer — **19** start the voice and **3** carry it, **0**
refused — and **19** of the voices are taken down by the death of the animal
holding them, because on that route the balloon kills the flock as fast as it
bites. The placed chains (rows 0, 11, 3) and the vulture's take-off (row 9) are
unchanged and the run has no warn line. The law and its numbers:
`docs/engine-conventions.md`, §AN ANIMAL'S OWN CALL IS ITS OWN VOICE.

### The Walkman law — the sit, the radio, and where a loop ends

The Walkman is what the `metal` row is for. `[A_DRAP]` — the lion's
standing state, `seq=idle` — writes `A_TO_BOR(1)=AC_TIME`: when its own
clock runs out and nothing has asked him for anything, he sits down and
takes out a radio. That clock IS `[A_DRAP]`'s row list: 31 rows, which the
idle art cycles whole, so the wait the level states is one pass of them —
14.5 s at their own pacing — and nothing else counts toward it, because
standing is `[A_DRAP]` and walking, climbing, fighting or looking about are
other states' rows (`rows::row_clock_seconds`). `time=350` on the same
header is not it: at the row clock that would sit him down inside his own
first standing row.

ENGINE LAW: these three states run at the clock their ART plays at
(`Tempo::LegacyHold`, and `LegacyLoopFrom` for the wait's own loop),
because their rows are nothing but art — `F=0,0 G=0,0` on every one of
them, no force, no target, no command. One clock is also what makes
`smpauto` mean what it says: `[A_BORRING sample=2]` names row 2 of this
level's list — `metal.wav`, the radio — from its SECOND row, so the ask
lands 400 ms into the wait, on the frame that asks, once per wait
(`row_start_clock_ticks`) — and what starts there STANDS: the state's first
row writes `smp_loop 0`, so the song runs round again from its first sample
under the whole wait (`Sound::stand_index`), one voice however many ticks
re-ask it. The level's own tune ducks under it — the authored `VOL_MUSIC`
walk 170→120→80→40 down the sit, 60→110→190 back up the stand. The drawing
follows the same row: rows 0…5 of `[A_TO_BOR]` come from `idle`, rows 6…10
from `borring`, and `StateTimeline::row_art` answers it (`Lion::anim_row`).

ENGINE READING: the wait ends when the player asks, with any key —
`[A_BORRING]`'s rows name no length at all and its only key-written line
is `|K_ANY`, and the one reading that cannot trap a player in an endless
pose is "any key stands him up": into `[A_BOR_END]`, whose three rows put
him back up from the sitting frames he is on. A tool press, a blow or being
hit answers first — his script raises `A_DOSTAL` out of every state, and
this is one of them.

THE JUMP SAYS WHERE THE CYCLE ENDS. A state's row gives the rows it wants
again both of their ends: from the row its jump returns TO, up to and
including the row that CARRIES the jump. That is the reference build's own
cursor law (`ported/ll_play.c` PR-323: the ROW CURSOR is rewritten at the
marked row's close; the jump suppresses only the step of the row carrying
the word) — the marked row plays, then the
cursor is elsewhere, and the rows after it are not reached while the jump
keeps firing. `[A_BORRING]` is what that is worth: its `12,0` — frame 12
for no time, a marker — returns to its fifth row, and the five rows after
the marker are the reverse pass back to the bag, `borring` frames 8,7,6,5,4
with the radio from his mouth back into his hands. Cycling to the end of the
list played those, so the radio went back into his hands and out of sight
once every cycle — the loop the ear called bad, once a second, in the middle
of a state that exists to play a radio. What the jump asks again is the
dance in frames 9…12, which he does with the HEADPHONES ON (read off
`borring.png`: 9…12 have them on his head, and 5…8 are him holding the set
and putting it on). The reverse pass is the way OUT — the rows the state
would play if the loop were not taken — and the reaching rows stay a way
in, played once. The law written is that **a wait which repeats may not
return to a frame without the thing it waits WITH** (`rows::loop_rows`,
`Tempo::LegacyLoopBetween`): the cycle is closed at its own far end, on the
frames that hold the radio at his ear. The level writes this shape
everywhere: `[A_FG_PACKA]` returns at row 15 to row 7 and only then has
5,4,3,2,1; `[A_KILOF]` returns at row 11 to row 2 before the thirteen rows
of letting go. `loop_rows` now takes the jump literally
(`Tempo::LegacyLoopBetween(target, marked + 1)`); a state whose jump sits on
its last row is the same thing as `LegacyLoopFrom`, which is what every
other state here still gets. Not yet read the same way: the animals' states
(`creatures.rs`), whose jump this engine ends at the end of the list — no
animal on THIS level writes a `loops` pair at all, so nothing changes until
ZARIA.02.

**A LEVEL'S VOICES END WHERE ITS LEVEL ENDS** (2026-12-03, the user:
"the walkman music keeps playing in the main menu after leaving play").
Every path out of playing — the in-level Esc's back-to-menu ask answered
yes, a chain with no next level, the last life spent — passes one edge,
`flow::show_menu`, and that edge takes the level's audio down with it:
`Sound::stop_music` for the tune, `Sound::stand_all_off` for every
standing voice (it debug-logs what it takes down — "what the level had
standing goes down with it: nin.wav" was the leak in ZARIA.02, the
radio's `nin.wav` outliving its level), and the radio's asking state
(`walkman_song/ask/asked`) is cleared, so the menu inherits no asking.
Death and deflation edges were proven self-cleaning when this was
root-caused; the ask-YES and chain edges were the leaks. The ask/pause
screen is deliberately NOT a silence: pausing stops the world, not the
level — "the level is exactly as it stopped". Pinned by
`the_end_of_a_levels_playing_takes_every_standing_voice_down`
(`sound.rs`) and `the_asks_tak_takes_the_levels_speakers_down_with_it`
(`level_screens.rs`).

### The tune law — the MOD verbatim, the player bit-for-bit

The level names its tune, the bundle carries it, the engine plays it.
`ZARIA1.DES`: `muzyka=zaria.mod`, and the SOUND record behind that name is
177 836 bytes — exactly 1084 of header, 25 pattern slots of 4×256, and the
151 152 bytes of samples it declares — so the record IS a whole module, and
the cook copies it VERBATIM to `music/zaria.mod` (FORMAT_VERSION 30): a
`.MOD` is a program, not a baked asset, and a chiptune stand-in would be
this engine's music, not the level's.

`crates/ll_format/src/modmusic.rs` reads and renders it, the way the shipped
files are built: the repacks' header is SHUFFLED — the title, then the 31
sample records from byte 20, then the song length at 950 and the pattern
table at 952, the `M.K.` tag at 1080. ZARIA.MOD is 4 channels, 43
positions, 25 pattern slots, 18 non-empty samples. An instrument whose
declared volume is 0 plays FULL, and sample loops clamp to the declared
length — both load-bearing for this file. The player is the tracker's own
law: the period tables, `inc = 5270959/period` at 16.16, a 64-position sine
vibrato, effect memory, B/D at row end, ED note delays, the E subset, tempo
as 110 250/tempo per tick with the frame fraction carried; `EE` is the
infinite row loop — a row re-arms itself at every tick 0 until an `EE0` or
the row itself changes (ZARIA uses none of it, but the engine must not
misread a module that does).

THE MIX IS THE AMIGA'S: four voices PAN L,R,R,L with a quarter cross-feed,
master at half for head-room. That is authored, so it is carried: the game's
mixer gained a stereo voice for it, and a one-channel device gets the MEAN
of the two sides — nothing in the data names a speaker count, and quietly
dropping half of an authored pan would be the louder invention (ENGINE LAW).

RENDER IS ONE PASS, and the pass says where it loops: it stops at the first
row it has ENTERED before, so what comes back is the loop the table actually
plays, and `loop_frame` marks where that loop begins — a song that returns
mid-table with `B` plays its intro exactly once, because the original player
loops the TABLE, not the file. A song that holds a row forever with `EE`
has no end to reach, so a render is capped at ten minutes and what it
returns is still what the original would have played (ENGINE LAW: a bound
so that `render` is a function that returns).

THE WHOLE THING IS CHECKED BIT-FOR-BIT against the shipped game's OWN
player — the reverse-engineered engine's `ll_mod.c`: this render is
byte-identical through 175 s of the real ZARIA.MOD, and the pass length,
peak and FNV over the interleaved words are pinned in
`crates/ll_format/tests/zaria.rs`. ZARIA's pass is 8 016 498 frames,
181.8 s, and its loop seam is frame 0 — its table walks forward and wraps,
its 29 `D` breaks only move FORWARD — and the game then loops it the way it
loops a standing sound: raw, at the seam. `M` hushes the tune and brings it
back at its start, and never anything else; the radio of the Walkman stands
over it, and it is off while a chapter film owns the speakers.

### The death tune — a chapter table, now data

The tune a lost life plays is not a row of the level's list, and no
descriptor names it: the archive's OWN gap does. Eight chapters carry an
end tune that no level names (`SADESDEA`, `TUNGADEA`, `KARADE`, `LONADE`,
`KADMDEAD`, `K2DEAD`, `ENA2ED`, and RAN's `RAN1`), and the one tune with
no chapter in its name is `DEATD.MOD`, whose own 20-byte header title is
the author's word `deatd`. ZARIA has none of its own, in neither of its
levels, so the SAME tune answers a deflation in ZARIA.01 and in
ZARIA.02 — which is what the original does (heard 2026-11-30).

THE GAP IS THE TEST, AND IT IS PINNED. Every `.MOD` in the SOUND archive
is named by a level's `muzyka=` line, or is one of the two screen tunes
(`MAPKA`, `LOOSER`), or is one of these chapter tunes, or is the common
one — and `cook_media::every_module_the_sound_archive_carries_has_a_role`
refuses any other split of that set. Until 2026-12-10 that census was one
record short: `RAN1.MOD` was carried by nothing, and the default answered
RAN.01, which is exactly what the user heard ("its playng sound like in
zaria 1 and 2"). What that record is was measured with this engine's own
loader over the shipped bundles, not guessed: a lost-life tune is short
and loops at frame 0 — 1 to 5 pattern slots and 7 to 42 s (`sades-06` 1
and 7 s, `ena2` 4 and 8 s, `kadmar2` 3 and 10 s, the common tune 5 and
14 s) — and a level tune is long (14 to 34 slots, 117 to 253 s:
`ran.mod` 14 and 143 s, `zaria.mod` 25 and 181 s, `lona.mod` 34 and
253 s). `RAN1.MOD` is 2 positions, 3 pattern slots, one play of 7 s, and
its name carries the chapter. CITED, NOT DROPPED: its name carries no
word for death, unlike every other entry — the shape and the gap are what
say what it is, and the table records it so.

Which chapter owns which tune is DATA, not Rust:
`config/bake_laws.ron`, parsed by `ll_cook::bake_laws` (the cook
takes its path as `--bake-laws`, default `config/bake_laws.ron`).
Its table matches chapter prefixes to SOUND records in file order, longest
prefix first (KADMAR2 is not KADMAR); its `default: "DEATD.MOD"` answers
every chapter with none of its own — both ZARIA levels, ENA.03, JUNCTION.
A new chapter owning its tune edits that file, not Rust. The cook
carries the chosen tune as `music/death.mod`, by its ROLE, because nothing
in the level data asks for it by name (`ll_cook::pipeline::bake_death_music`,
format 33); the game renders it at load like the level's own tune and starts
it at the first tick of a deflation. It OWNS the speakers while it runs —
the mixer's `solo` takes the level's tune and the standing water away and
answers every other ask with silence — and when the cut ends the level is
handed back: the tune again if the player has it on, the water from the
state that asks for it every tick. A cut that ends mid-music reads as a picture cut off, so the deflation is
HELD to the tune's length (`stretch_deflation`): its own rows at their
written pace, then its tail loop (`loops: (30,27)`, the settled balloon
still settling) repeated until the tune ends — 149 rows over 14.8 s here,
and `|K_ANY` still skips it. ONE PLAY, THOUGH: the tune is a jingle, not
a level's tune, and it is not looped under its own picture. Held to whole
turns of the loop the cut ran 15.1 s against the file's 14.8 s, and the
jingle — which stands, looping at frame 0 like every tune here — began
again inside the cut (the user, 2026-12-10: "death animation have wrong
sound"); the last turn is now taken only as far as the tune reaches, which
lands the two on the same frame (`the_held_deflation_ends_where_one_play_of_the_shipped_tune_ends`).
A lion script that writes no loop of its own — RAN.01's `[A_DEAD]`, 63
rows at 250 ms and a last one at 1 220 ms — is held on its own last
picture instead, which is the hold its own record already writes; the
jingle is heard whole there too (`a_state_that_writes_no_loop_is_held_on_its_own_last_picture`).

THE CUT'S LENGTH IS THE CHAPTER'S, WITH THE TUNE. The deflation is held to
one play of whatever the chapter owns, so naming RAN its own jingle
shortened the tune its cut is held to from the common one's 14 s to 7 s.
And the hold is asked IN MILLISECONDS, NOT IN ROWS
(`playback::deflation_was_held`): a state that repeats a tail loop gains
rows, and a state that writes no loop of its own gains one row's LENGTH
and no row at all — asked by row count, which is how the game asked it
until 2026-12-10, RAN.01's hold was never applied and the jingle was cut
off in the middle of its first play, which is the fault the last Pass
closed for the levels that DO write a loop. Measured at the level, before
and after: `the deflation is over: 64 rows in 4.2 s` (its own rows, the
tune still running) became `the deflation is held to its own tune: 64 rows
over 7.7 s` — the row clock's nearest row above the tune's 7 s, with no
row invented and every row before the last at its written pace. Both
shapes are pinned by `the_hold_is_applied_whether_it_adds_rows_or_adds_length_to_one_row`,
asked off ZARIA.01's rows (which write a loop) and RAN.01's (which do
not).

### The silences, and the one thing audio never touches

A state, creature or placement the level said nothing about is silent, and
that silence is the level's, not a gap in the engine: the vulture dies
quiet because `SEP.MOV` names no `A_DEAD` sample, and a test keeps it —
`an_animal_the_level_says_nothing_about_makes_nothing`. With `--mute` or no
output device the level runs silent on the same code paths ("sound: --mute —
the level runs silent"), and the determinism law holds: **sound is an output
of the world, never an input to it**, and every scenario stays reproducible
with or without a sound card. The pinned scenarios end on the same picture
sound on or off — `--script "a3"` from (260,200) at
a693cea36a737f3077ee1029240ccecde2a7b3f521cb14392d7080afbd956b7d, `"a1"`
from (1150,660) at
0c463c00ee3378073a65f8abeb29c3530a8193b8a338400c43423dbe7b9baefc,
`"w4.9"` from (1500,190) at
4540867407946da84208f441ad3e1083ef5ab0c86c0123aebe3b6aca09be2edb — the
audio thread never reaches the simulation. The asked rate shows in the logs
(`RUST_LOG=info,ll_game::sound=debug`): "sound: Default Audio Device at
44100 Hz — 27 samples ready, played at the rates the level asked for",
"collected stick at (224,237) — holding 1", and "sound: przedm.wav plays
for 1300 ms at the asked rate".

### The films' own audio — a `.IS` speaks for itself

A film's sound is INSIDE its own file: the `.IS` codec's `ESC` regions
are raw PCM — s16le at 22 050 Hz in DMA blocks of 1/70 s — and the same
clock walks the picture (`ll_format::is`: "the DMA clock the video counts
on is the sample clock"). A level's chapter film plays that PCM through
the level's mixer, `play_film`.

The boot chain — `LOGO.IS`, `PRAWA.IS`, `INTRO_P.IS` — has no level to
stand on, so it stands on its own mixer: `Sound::open_screen` raises a
mixer with no samples and no tunes, and the film's own PCM is its only
voice. The mixer is let go when the menu takes the window; the next
mixer to be asked belongs to a level. `--mute` or no output device, and
the chain runs silent on the same code paths.

This repository's pin of 2026-12-02, set straight the day the owner said
"logo and intro are not silent be construction": the shipped files carry
`LOGO.IS` 703 080 bytes of stereo PCM (≈7.97 s), `INTRO_P.IS` 8 497 810
bytes of mono (≈192.7 s); `PRAWA.IS` — the licence screen — carries
NONE, its silence is its own. Asserted by
`the_boot_movies_carry_their_own_sound`. An earlier claim here and in
the engine, that the boot screens were silent "by construction", was
retracted that day: it rested on no record.

## Further reading

* The states, rows and the `smpauto`/`ATC_ON` machinery: [gameplay-mechanics.md](gameplay-mechanics.md).
* How the cook reads `SAMPLE.DES` and builds `manifest.sounds[]`: [asset-pipeline.md](asset-pipeline.md).
* The pinned scenarios and their anchors: [testing-and-harness.md](testing-and-harness.md).
