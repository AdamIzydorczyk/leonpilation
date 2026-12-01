# Roadmap — what each version means

Versions are goals, not branches: work happens on `main`; a version
exists when it is **tagged** on `main`, and a tag means its scope
below is complete AND green-tested AND window-verified
(CONTRIBUTING.md, Version tags).

## v0.0 — ZARIA.01 opening slice  ✅ tagged (historical baseline)

What exists today: the route fling (opening catapult palm) →
ladder → rope → floor B → rock terraces → palms as authored crown
platforms (first palm holds the lion); water/fish tracks,
creatures, scripted test harness (`--script`/`--spawn`/`--shot`).

## v0.1 — ZARIA.01 complete  ⬅ next

Everything ZARIA.01's authored record contains, not just the
opening chain. Concrete gaps to close:

- the full room chain / rest of the map beyond the opening,
  all authored placements drawing and behaving (statics, PICT)
- pickups as authored objects (`KAMIEN` stones, `KPALMA`
  coconuts) and the lion's interact states (`A_PALMA`,
  `A_KAMIEN`, `A_PATYK`) — action-button family
  *(the authored interface is live: each level's `belka.des`
  belt is cooked (`des::parse_hud` → `manifest.hud` + `hud/`
  art) and drawn verbatim at view-proportionate scale — energy
  head + lives digits bottom-left, the framed slot bottom-right
  (the belt puts the fruit bowl exactly on the tool frame, so the
  slot holds ONE thing: the lion starts equipped with machete +
  packa, and Tab/`e` is the ONLY thing that moves the slot: a
  pickup joins the kit and stays there, so nothing the level hands
  him ever takes the weapon out of his hand, and the carried fruit
  cycles with the tools like anything else he owns). The pickables are
  authored too — `GRABG` headers
  expand through their `.grp` members into `GRABOBJ` placements
  (stick, pickaxe) with their real sprites and class-correct
  GWIAZDKI sparkles. What the action key IS is no longer unsettled: it is
  written out in `[A_DRAP]` of the lion's own script, one raiser per
  answer, and the tool in his hand is part of the condition —
  `A_FIGHT(1)=K_FIRE,K_F1` (machete), `A_FG_PACKA(1)=K_FIRE,K_F2`,
  `A_KAMIEN(1)=K_FIRE,AC_STONE,K_F3` (the stick, and only where the level
  says a stone is), `A_KILOF(1)=K_FIRE,AC_KILOF,K_F4` (the pickaxe at its
  one place), `A_RZUT(1)=K_ALT` (throwing the fruit he carries),
  `A_TURN(1)=K_BKWD` and `A_TURN_BACK(1)=K_UP,AC_DRAB_CATCH` (turning),
  and the two wind-ups, now drawn:
  `A_KAMIEN_PR(1)=K_FIRE,K_F3` / `A_KILOF_PR(1)=K_FIRE,K_F4` — a tool key
  held with no target here raises the HELD pose (its row list writes no
  loop of its own, so played once and held at its last row IS the pose),
  ended only by `!K_FIRE` or by the tool going out of his hand
  (`!K_F3`). `A_KAMIEN` itself is the stone work — done, the boulder item
  below — and its first two rows write `M -5,0`: he walks 5 px into the
  stone as he works it, which this engine does not do yet. Items are still
  picked up on touch today, and `A_PALMA`/`A_PATYK` belong to other
  levels' lion scripts, not to ZARIA.01's)*
- the level's own machinery at the lake: the three waterfalls
  (`ZWODOSPD` headers + `wodospad.grp`), the pool (`WODA`) and the
  three boulders (`KAMIEN`) above the falls
  *(live: the cook expands any `<TOKEN>,x,y,<stem>.grp` group header and
  keeps the parameters written after the coordinates verbatim
  (`group`/`params`), which is where the waterfalls and each boulder's
  stop x come from — none of it is invented. The three falls run from
  the start; each stone waits on the rock (its authored y is only where
  it is dropped from) until the lion works on it — one press (`X`) at
  ONE stone: the one whose own step he stands at, within a stick's
  length, its own authored switch. He works there with the level's own
  `A_KAMIEN` rows (the `stone` sheet, feet planted) and the stone comes
  loose at the row its art stops drawing it. It then rolls the level's
  own ground lines to the x its placement names and stands up in the
  notch at that fall's head, and that fall's column, crest and splash
  stop; `SOLID` is written on `[A_STAND]` alone, so a seated stone is
  ground at its drawn top AND a body with sides — the original's SOLID
  pushes a body out of its sides as well as holding it up
  (`ll_level.c::FUN_00053ae0`), so its two faces join the terrain in the
  same pass that makes its top ground (`Boulder::side_walls`), and the
  next stone along stops him AT its face; a waiting or rolling stone
  carries no such word and presents nothing. All three stations answer one
  press now — the top one at (1420,231) included, whose blocker was an
  animal's push and not the stone's own law (see the creatures item below). The
  level's own
  `blokady=zar.blk` walls are what stands in
  the lion's way — cooked into `manifest.walls` and asked of his box
  every step — so its three cliff-top faces close the ground behind the
  boulder stations and `1299,341,118` closes the bank under the third
  fall from 28 px under its crest down; its column is tiled from its own
  strip's chevron repeat and run down
  inside the column's box (at the `speed=6` its own `.grp` member
  writes, read as pattern repeats a second; `--water-speed` tunes it)
  and its crest and splash play the rows they carry. With every fall closed
  the pool answers its own `A_RUN → A_RUN_AF` edge: the still pool art,
  the bank opens, and the creatures the level put in that water come out
  of it. Still open: the cook drops a `.grp` member's own property lines
  (`offset=5`, `speed=6`), so those two numbers are named in
  `mechanics.rs` instead of read from the manifest; and nothing in the
  data spends the stick, so one stick opens all three stones. The walls
  themselves are the level's now: `blokady=zar.blk` is cooked into
  `manifest.walls` (6 records, `(x, y, ly)` vertical barriers — `0,0,700`
  and `2240,0,700` seal the world, one of them stands inside the third
  fall's column from 28 px under its crest, and three close the cliff top
  behind the boulder stations) and the engine adds none of its own — the
  only faces that join during play are a seated stone's own, from the
  `SOLID` word its `A_STAND` writes. Still
  open there: the original raises `AC_BLOK` and hands `A_WALK` to
  `A_ZABLOK(x)` — which is the SAME picture: `A_WALK` and `A_ZABLOK` are
  identical row lists in `LEW.MOV` (the `walk` sheet, 12 rows fed 6 px a
  row), so what the player sees against a face is what this engine already
  gives him — the walk pose going while the face holds him. What is not
  modelled is the state itself and its own exits (`A_FALL_DOWN(1)=AC_ONAIR`
  on air, back to `A_WALK` while a key is held). The ceilings are not an
  open item for this level: `ZARIA1.DES` writes `sufity=none.des`.)*
- the lion's own water chain: `A_WPAD` (the fall in, `seq=wet`) and
  `A_WYJSCIE` (the way out, `seq=dry`), raised by `AC_ONAIR,AC_DRECT`
  against the level's single region box, each played once at its own row
  length; the body holds, the way in keeps the fall's direction, and the
  way out carries the level's `pos 1020,692` and its own left turn.
  A fall that still runs offers its own column to that same test — its
  authored x span and crest down to the pool it falls into — so going
  into a waterfall at the top is the same chain, and the body is carried
  down the column with that column's water to the pool before the way out
  runs; a column is water and not a surface, so what drops into one or
  would rest in one is taken (standing in the water of a running fall is
  not offered), and only a body in the arc of a jump is left alone
  (`Water::column_at`), which is what lets the route along the cliff top
  cross the crests. Nothing in the readable data makes the water cost
  him life: the level's `DRECT,988,645;1340,750` writes no number, no
  `.MOV`/`.DES` record gives one, and the reference build spends the
  lion's energy in exactly three places — an animal's `damage=`, the
  balloon's `+32`, and the `-1` for falling below the level — and PR-531
  has since read that third one and shipped it: the step below the line
  writes the energy and the NEXT step spends a life, restores 100 and
  respawns, its own self-test on ZARIA.01 reading `4,3,2,1,0` over five
  falls (and the line itself is its `main_back` art's height + 500, so
  1 200 here: PR-532 measured it per level). Both halves of that are here
  now — the line is cooked (`LevelInfo::death_line`) and the pit costs the
  life through the same law as zero energy does (`lose_a_life`), where
  before a fall took nothing at all. So its water's cost
  is ENGINE LAW, and the level supplies its own number: `WATER_DIVE_DAMAGE`
  is 10 — what the spider, the sep and the rhino all write as `damage=`,
  and one whole frame of the ten-frame `hud_energia` face. (It was 5, half
  a frame, which the meter rounds to no frame at all; the user,
  2026-11-30: "falling to water should give demage".) Paid when its region
  or one of its falls' columns takes him, once per plunge however long that
  plunge runs.
  Still open: the lake's own crossing — an arc from the rising shore
  ledge reaches the water before the mid-lake stone at 1115..1183 does,
  so what was a fall out of the world is now a dive; either the jump
  that route needs is still wrong, or the stones are not the route)
- the pickaxe and the one rock it climbs: the level's `KILOF_PL` box on
  ZARIA.01's east bank raises the lion's own `A_KILOF` when his middle is
  inside it, he faces right (the box's authored verb) and the pickaxe is
  in hand (`K_F4` in its raiser); the state runs `F=0,0 G=0,0` and its
  `m 9,-40` rows, kept verbatim as `StateTimeline.moves` with the row
  loop it writes (`.loops`), pull him up an arm's length a pass. The
  climb ends at the top of the authored `RECT` band — its own last row's
  `AC_RECT` — and hands to `A_JUMP_S`, its authored exit, landing on the
  ledge at 1838..1925. Away from the box the same key is the stone
  gesture, or — where neither answers — the tool held out: `A_KILOF_PR`
  runs with the pickaxe in hand and nothing here to work, on the climb's
  own `use` sheet, and ends on the key or on the tool going away (see the
  wind-up note above). Still open: the original starts the climb from a
  hang at the rock's east edge (`A_DRAP`, not modelled), and no shipped
  data spends the pickaxe — or the stick — anywhere, so a tool here is
  never used up.
- creatures as the level's fight: whether an animal is a BODY at all is the
  authored SOLID-family word of the state it is IN — `SEMI_SOLID` on the
  spider's, rhinoceros's and lizard's run/bite/hurt states, no word at all on
  their `A_DEAD` nor anywhere on the fish — cooked verbatim as
  `ObjectAnim::solid` and asked per state as `ll_level.c::FUN_00053ae0` does.
  The push is that function's own too: the whole overlap for a plain `SOLID`, a
  fifth of it for `SEMI_SOLID`, nothing at all for a touch of 5 px or less, and
  a body that gives way never holds anyone up; a pair is separated along its
  shallower overlap, so a meeting that is only vertical moves nobody. That last
  half is what had closed the top boulder station — the spider hanging over
  that step shoved the lion 32 px off his footing, boxes that did not meet top
  to bottom, and the stone gesture is planted-feet work. He still cannot walk
  THROUGH an animal that is a body, and damage flows only through the window a
  state arms, which
  is the original's own law: the lion's `A_FIGHT`/`A_FG_PACKA` families
  carry `ATC_ON`…`ATC_OFF` row pairs (cooked as `StateTimeline.atc`) and
  a blow of his lands nowhere else; an animal's lands the same way, in
  the window its own `A_ATAK` writes (cooked as `ObjectAnim.atc`) — the
  spider arms at its 7th row of twelve and lets go at its last, the
  louse at its 4th of eight, the sep at its 5th of twelve, the rhino at
  its 4th of nine, so no one shape fits them and the engine's old guess
  (0.4…0.8 of the state, `creatures::STRIKE_START`) hurt the lion before
  the animal's art had its weapon out. That shape now answers only for a
  state that arms no pair at all, and an armed window is opened no earlier
  than the row its own art reaches on (`ObjectAnim.contact`, added to the
  bundle the same sitting for the rhino's horn). Life and bite are the placement's own
  `energy=` / `damage=` (worm 20/15, spider 50/10, sep 40 and 80/10,
  rhino 60/10), the lion's is
  22×16/10 = 35; a struck animal plays its authored `A_DOSTAL` and out
  of life its `A_DEAD`. His own fight states run in the three poses his
  raisers pick (ground / Down held / air), each ending with the art its
  own state carries — the machete names `A_FIGHT_END`, the packa's put-
  away is the rows past its own `GOTO`, the crouch poses stand back up
  and the air poses hand to the jump (`StateTimeline::transitions` is
  what says so) — and `A_DOSTAL` the reaction his script raises out of every state.
  Energy and lives are live now, and the interface reads them:
  `hud_energia`'s ten frames are the meter (the face fading to a bald
  head), `cyfryd` counts the lives (5, energy 100 — the level-start
  numbers, reference PR-550). Re-pressing the key is never dropped,
   exactly as `A_FIGHT(x)=K_FIRE` says, and ONE PRESS IS ONE BLOW: his
   states write more than one (`A_FIGHT` arms two strikes, `A_FG_PACKA`
   cycles its thrust with `15,200,GOTO 8`), so the row list is split at
   the rows that say so (`state_blow_spans`, `FightSpec::blows`): one
   press runs one blow, and a press made inside a swing is answered at
   the row the NEXT blow of the same state begins, sheathe-free. PAST
   the blows its own rows write the self-raisers answer by CYCLING
   them — first animation, second, first again, as many times as
   asked — by presses in series, and by a HELD key only for the weapon
   whose spec says holding it asks (`FightSpec::chain_on_hold`): all
   four ground records write the same `X(x)=K_FIRE` line and the
   reference build matches such a line against the live key, not an
   edge (`ll_play.c::live_bits_with`), so nothing in the data tells a
   held key from presses in series, and the split is the player's word
   ("long pressing should not work like packa") — the packa runs while
   the key is down, as its own rows do, the machete wants a press per
   blow. A release lets the running blow end into its hide; a cycle of the first
   blow begins at the state's own first
   `ATC_ON` row, never at its rows that draw the weapon out of the
   bag (`FightSpec::cycle_replay`, and the drawer follows what the
   lion armed, `Lion::fight_blow_rows`) — so three presses in series are three
   swings in series, the bag out only when the pressing stops
   (`FightSpec::chain_on_press`, read off the baked transitions; the
   air poses write no self-raiser and never chain, and a press inside
   the sheathe answers from it: `[A_FIGHT_END]` raises `A_FIGHT(6)=
   K_FIRE,K_F1`). A press after a finished chain is kept in the input
   buffer and lands as a whole
   new swing once the sheathe is done. The jump key and a step back away
   from his facing answer out of the pose and out of the sheathe alike:
   `A_FIGHT(1)=K_JUMP` is the authored raiser, and answering it at any
   row and adding the step back is this engine's. The air poses end at
   their own last row, and a ground attack starts out of the WALK as well
   as out of standing still: `[A_WALK]` writes the same raisers as
   `[A_DRAP]`, so neither key order may be refused — the pose plants the
   feet (the stride's speed goes at the entry) and that state's own `FC`
   rows are what move him after that.
  `FC` rows its own state writes (cooked as `StateTimeline.pull`,
  PR-250's velocity-pull channel: `FC 100,0` is half a walk by the walk's
  measured velocity law), and the ground rows carry only while the
  player holds a direction toward his facing — the carry answers the
  keys under the pose's planted shadow, at the player's word; an
  unasked swing plants him. Poses whose rows write no `FC`
  — the air poses, the packa — stand their ground, and `A_JUMP`/`A_JUMP_S`
  do write `FC` rows that this engine does not apply yet, its jump arc
  being its own tuned law. After a hit, ONE window keeps the next
  blow off the body and shows itself as a blink — drawn every other
  50 ms iteration, and exactly as long as the hurt reaction's own
  rows: the lion's `A_DOSTAL` for him (`Lion::blinking`), the
  animal's for it. The shipped game counted a separate gate there
  (`[obj+0x102]=30` at 50 ms an iteration) and recorded no visual
  for it; the user's eye binds the invisible window to the visible
  animation instead (2026-11-30: "invincibility frame connected with
  blinking animation", "same length like the damage taking
  animation"; ENGINE LAW, the shipped number stays noted in
  `lion.rs`, unspent). Inside that window a struck animal is immune
  and its bite is off, the blink saying nobody is home.
  An attack is aimed at what it attacks: `scope=` is the authored notice
  range and the reach that starts a swing is wider (the body box is as
  wide as the animal's own drawn frame, plus the same 40 px the lion's
  blow uses), so an animal can bite a lion it has not noticed — and it
  used to play those rows facing wherever its patrol was going, art
  turned away from the blow it was landing. ENGINE LAW: its first attack
  row turns it to face the lion and the rows hold that aim, as
  `Lion::launch` already turns him toward what throws him.
  An animal the level wrote `damage=` for but gave no attack state —
  the two `RYBA`, whose whole record is one `A_RUN` — is met by its
  body rather than by a strike window (`Creature::bites_on_contact`):
  that authored number otherwise asks of nobody. An animal with attack
  rows keeps the old rule exactly: where its own `A_ATAK` arms a window,
  those rows ARE it (`strike_rows` — `SEP.MOV` writes rows 5…10 of its
  twelve, and `sep_attack`'s 12 frames play across them), and the
  engine's startup/active/recovery shape — only the middle of the state
  bites — answers for the records that arm none.
  A bite taken in the water or mid-climb spends the energy and does
  not take the body off its own state — both are `F=0,0 G=0,0` with
  their rows under `lock`, and the original's own hit line reads the
  same whether the reaction pose runs.
  Balloons (`BAL`) heal +32 to the full 100
  and are skipped outright at full energy (PR-536), popping with their
  authored `A_DEAD` — drawn AS that state: rows are numbers inside a
  sheet, so the state the body is showing (`Balloon::showing`,
  `Gadget::state_index`, read by `shown_state_sprite`) is part of
  every object draw; reading them out of state 0 played the burst
  against the balloon's own wobble frames.
  Everything he can pick up, pop or open is met by ONE test — his box
  against the box of the picture the level placed (`boxes_hit` with
  `object_picture_box`), as the reference build's `rect_class_answer`
  asks it. ENGINE LAW, a deviation said out loud: the shipped pickup
  code asks a balloon ONE point, `pos` + (10,10), and on this level
  that point hangs where no ground stands under it — the balloon east
  of the three rolling stones, (1542,272), is a 24×49 picture over the
  end of the ledge at (1402…1546, 231), and its point is 400 px above
  the valley floor. Asking the picture is what makes the drop off that
  ledge pop it. Still open, and a tuning question rather than this
  one: the same balloon is NOT reachable by jumping the 82 px gap off
  the terrace below at (1322…1460, 283) — the authored terrace at
  (1427…1658, 185) catches him mid-jump, so that route wants a
  flatter, faster arc than this engine's tuned one.
  His throw (`A_RZUT`, `seq=throw`) is played as its own eight rows:
  planted feet, ground only, `A_DOSTAL` out of it on a blow — and the
  fruit is spent at the row the ART opens the hand, not at the keypress
  (a gesture cut short costs nothing). WHICH row that is was read off the
  sheet: frames 0..6 of the `throw` sequence still carry the 12×13 fruit
  and the last two draw an empty arm, so the release tick is asked of the
  same animator the window draws with and answered with the first tick
  showing the gesture's LAST frame (`throw_state_ticks`) — physics and
  picture cannot drift. What flies is the level's own `POCISK` class record
  (`crates/ll_game/src/thrown.rs`, cooked as `ObjectAnim::launch`): its
  `[A_RZUT]` word `F 1200,-300` is the LINE of the launch — its ratio,
  the x side turned by the thrower's facing exactly as
  `ll_play.c::apply_row_pull` turns it — and what it stops into is the
  class's own `A_DEAD` smoke. ENGINE LAW ×3, the
  standing steer (playable before exact) choosing all three: the pair is read in
  px/s, the unit his own impulse words are read in, and the body falls
  under the WORLD's gravity — the state's `G=0,80` floats that same launch
  for 7.5 s across 9000 px — its size is the engine's (`THROW_ARM` = 620
  px/s of forward), because that pair is one CLASS word, written the same
  in the script of all 18 of the level's fruit, and at its full size it
  carries the body some 640 px, most of a screen — and `WAIT K_NEVER`
  leaves only the END of the
  flight unauthored, so an animal (the reference's answer entry SPENDS the
  object; one fruit is one machete blow, one reach id per body), the
  ground, the map's edge or 4 s of air ends it, and a body that finds no
  ground at all leaves the level rather than falling forever. Still open: `A_RZUT_UP`
  (its `seq=i` names no art the game ships).
  The `POCISK,…,0,0` lines that follow the `SEP`/`SEP2` entries are the
  eggs those birds carry, and they are no longer dropped with the rest of
  the (0,0) placements: the cook keeps such a line AT the animal that wrote
  it (manifest v23, the same ownership law as the rhino's `PICT` line), and
  an animal whose record wrote one throws it — let go at the `ATC_ON` row of
  its own `A_ATAK`, at a lion its throw can actually reach (`Terrain::
  line_crosses_ground`: a lion under the bird's own ledge is no target at
  all) and only at a lion who STANDS — an animal holding a thrown weapon
  waits for the landing instead of committing to a body crossing its ledge
  mid-air, because an egg spent on a lion who may still fall back off the
  edge was thrown at an intent, not a target (a bite still answers a lion
  in the air: contact needs no landing, `Lion::grounded` is asked for the
  throw line), aimed so it ARRIVES where the animal looked (`Thrown::aimed_at`,
  `THROW_SECONDS` = 0.55 s) and never ahead of the lion, so that walking is
  still the answer to it. It costs the lion the animal's authored `damage=`.
  ENGINE LAW ×3 (the target law, the aim, and the 0.55 s), and the
  reference build leaves those children uninstantiated (PR-544/OI-134), so
  this is an engine reading of an authored child object, not a port.
  `SEP.MOV`'s `[A_DEAD]` is the only animal DEATH record on the level that
  carries a vertical word of its own (`G=0,70`, eight rows of `F 0,-70`),
  and its art IS the bird under a parachute. A death record that writes one
  is the animal saying this body no longer stands: the body is let go of the
  surface it died on, that surface is asked not to catch it again
  (`Terrain::surface_below_ignoring`), and it falls under the `G` that same
  state writes, its dying art still cycling. ENGINE LAW ×2: the `F` word is
  read as the fact and not the direction (every row repeats `-70`, which
  verbatim carries the bird off the top of the map), and the state's clock
  ends the dying ART while gravity ends the falling BODY — 1.6 s of rows
  against a 2 s drop of over 160 px, which is why the bird used to blink
  out in mid-air. Its last row also writes `GOTO_REL -3`, and that word is
  now kept (`ObjectAnim::loops`, manifest v24) and honoured: the state's
  rows play once on the way in and only the named rows cycle after that
  (`Tempo::LegacyLoopFrom`), so the bird sways under its parachute instead
  of standing up again mid-fall. The same words on the water's, the
  foam's and the boulders' states, and on the lion's own states, are still
  read as spans rather than cycles — the open half of that law.
  It ends on the ground under its perch or at the bottom edge of the map;
  only an ALIVE animal is pit-respawned back to its post.
  An animal that carries something to let go of still fights with its own
  body what it can reach with its body: the throw's near edge IS the
  body's far edge (`MELEE_REACH` = 60 px, so the bird's bite ends exactly
  where its egg begins). ENGINE LAW, read off `sep_attack` — its `ATC_ON`
  row is the egg leaving the hand and the rows after it are the bird
  throwing its whole weight forward, the drawn body reaching some 60 px
  past its anchor where its standing art ends at 30. One box answers both
  what the animal swings at and where the blow lands, so it never declines
  to hit what it could hit; an animal with nothing to throw keeps the
  40 px of the class box.
  what the original does at zero lives
  — read now, and not implemented: the counter has no floor on the death
  verb, zero arms the level loop's exit (code 2) and its consumer resets
  the count to 5 before stopping (PR-531) — this engine still only stops
  the count there, which is the honest half until v0.2's frame exists.
  Also open there: whether the
  animals are meant to be stood on as well as blocked by, and the
  `SURPRISE` boxes — a box says what it holds ON ITSELF (`count=`,
  `effects=`, `sample=`, `div=`, written under the placement in the
  level's own roster text, and the cooker carries them as
  `PlacedObject::power`), but the letters are not readable yet: the pick
  indexes one letter out of `effects=` and sends the player object
  `letter - 'A'` with `div=` as signal `0xb` — the only signal this
  class sends anywhere in the EXE — and the player's answer to it is not
  traced. The letters in use across the shipped rosters are A/C/E/F/G/H,
  six of them, and the instruction book lists six effects, but counts
  alone are not a reading: naming those six is the RE task, and until it
  is done the pool the box draws from is the book's list, read off what
  the level's roster supports: ZARIA.01 places no flying prop (`SMIGLO` is
  the KADMAR levels' class, which is the book's "only accessible in KADMAR
  I"), so its boxes give his health on the balloon's law, one more life,
  invisibility, the predator's armor, or his controls turned round
  (`steer_input`: answered once, on the direction he steers with and the
  aim that comes with it, before anything reads an intent — the verbs he
  presses and the level's own ladders and ropes are answered where they
  were pressed, which is this engine's reading of an effect nothing
  readable describes); his body ends an animal that
  reaches him, carrying that animal's own authored life, and no animal
  reaches him at all while any of the timed effects runs; while he is
  invisible he is also drawn that way, as his own outline and nothing
  else (`Powers::lion_mode` → `ll_render::SpriteMode::Outline`), because
  that is a render rule in the book and not a picture, and the armor is
  worn as a lens — his silhouette is not drawn but becomes a window on
  the world behind him, that world pulled along the shape's edge
  (`ll_render::Renderer::draw_with_lens`, `lens.wgsl`), the effect the
  user asked to see instead of any mark
  (2026-11-30). Open
  there: flight; whether turned controls are marked on the screen at all
  (nothing readable says how the original shows them, and this engine
  changes no picture for them); what those effects look like on
  the levels that own the real props (KARA.07's `KMASKA` mask =
  the book's "Predator's armor… because of the graphic effect",
  `MASKA.MOV` + `MASKA.SEQ`; KADMAR.07's `SMIGLO` prop), which is
  those levels' work, not this one's; the ~7 s durations, which come
  from the book and not from any readable word — the closest the data
  comes is the `div=` those same boxes write (the RAN level's five
  boxes: 2 and 3, which is the book's "shorter on the RAN level"), and
  what it divides is part of what the letters mean; the boss exception
  in the armor ("bosses may still require few
  hits" — no class says it is a boss); and the sound behind a box's
  `sample=` — the level's own list and its samples are cooked now
  (`manifest.sounds`), what is missing is the device to play them on. Crowns
  (`KORONA`)
  answer the meet with their authored `A_TWIST` — 31 rows of 200 ms at
  the row clock every other time-fed object state rides, and it writes no
  gate and no transition of its own, so a reached crown has no way out of
  it and turns continuously, one turn per 1.55 s (reading those rows as a
  countdown, and putting the placement back on its one-frame `A_IDLE` when
  they finished, is what made the turning stop after one pass) — and the
  crown takes nothing, since its `A_DEAD` names no frame at all;
  what the touch
  leaves behind is this engine's reading: the crown's spot becomes the
  checkpoint a spent life comes back to (`Game::checkpoint`), which is
  what a thing in a level is for when its only effect is to be reached.
  Driving one belongs to `Crown`, never to the set-piece machine: a
  crown's rest state really is gated, and a machine holds what it owns
  on that frame, so the crown stood still through its own twist
  (`machine_owns` is the one place that says who drives a placement).
  The level ENDS on its last vulture: `SEP2`'s authored `A_DEAD` is one
  row behind `K_NEVER`, a hold rather than dying art, and the answer to
  beating it is the lion's own `A_ODLOT` — the vulture taking him and
  flying away, `lock` rows, `G=0,0`, `RDIR`, out only at its own length
  (`Lion::start_departure`, `Creature::death_holds`). Holding that last
  picture once the rows are done, and asking nothing of him after it,
  is this engine's: the shipped script simply stops there. What drives
  such a placement is decided by its record: a set-piece machine is a
  placement whose REST state waits behind a gate (`gadgets::is_gadget`
  reads the first state only), so `SEP2`'s gated `A_DEAD` — the death
  that holds — belongs to its own animal body and never to a machine.
  Claiming it froze the level's last vulture on one standing frame
  while its body went on fighting; `level_gadgets` is the one place
  that says who owns a placement
- the level's exit/goal and what finishing it does beyond that last
  flight (a next level, a score, a screen) — nowhere in the data
- camera bounds per authored region, layer completeness audit
  *(the backdrop depth itself is authored now: LEVELDES
  `tlo=…, speed=39,40;85,66;100,100` cooks into
  `manifest.layers[].scroll` and each plan drifts at its own percent
  on both axes, keeping its authored ground line while never
  uncovering the top of the view; `--no-bg`/`B` drops every layer so
  the level can be inspected with nothing behind it. Which of those
  plans the level's OWN objects ride is authored too: `plany=` names
  the plane of each placement cell (the k-th `A` = the k-th cell of
  every placement key, riding the number of `|` before it), cooked
  into `manifest.objects[].plane` — ZARIA.01 puts its two background
  animals, the snake and the web, on the mid plan, where the level's
  own 85/66 drift law places them; the reference build's collision
  plane gate (`obj.plane == mover.plane`) is why nothing on another
  plane is ever interactive, and nothing of theirs is)*
- an entry may carry its OWN picture: a `.seq` line written inside a
  bounded walker's property block is that animal's art at an offset, not
  a placement — ZARIA.01's rhino ends `energy=60` and then writes
  `PICT,panc.seq,20,29`. Read as a placement it painted the map's
  top-left corner instead. Cooked as `attached_to` (parent position +
  offset, FORMAT_VERSION 18); what the game does with it is the animal's
  END, not its back — drawn nowhere while it walks, and after the blow
  exactly where the animal's own `A_DEAD` art lays it: its last frame
  showing the armour sits bottom-at-the-feet of the body where it fell,
  offset 20 px and mirrored per the face the animal died in (the same
  mirroring the death frames draw with), not +20 unmirrored off the
  defeat point, which sat it on a left-facing rhino's back
- palette ramp check: the reference video shows the ZAR.PAL
  blue/green ramp (entries ~12–17) brighter at runtime than the
  static data (item-slot interior, water) — likely a runtime
  palette cycle the engine applies; settle before claiming
  pixel-color fidelity beyond the baked palette
- the frame loop used to own three things the TICK should own, and all
  three are gone (2026-11-29): the ROW playback advanced on the wall
  clock of the frame, so the walk tempo, a struck animal's blink and a
  boulder's roll ran at the frame rate of the machine; falling below the
  map was repaired once per FRAME, so the lion fell a few more steps on
  a slow frame than on a fast one; and the physics loop and the exit
  check each decided "am I done?" their own way, so a run stopped ON the
  scripted end or one step short of it. A fourth came out of the same
  arithmetic: the scenario's 2 s settle was written `2.0 / PHYS_DT as
  u64` at f32 — 240.00000003 truncated to 239, one tick short. Now:
  playback by the steps actually run, the fall answered on its own tick,
  one `sim_target()`, and the settle a count. Verified by repeating the
  scenarios that used to vary (README, "THE PICTURE IS A FUNCTION OF THE
  SIMULATION"): `--spawn "300,650" --steps 1100 --script "w6"` hashed 3
  ways before and is one file every run now
- the level's OWN sounds, cooked, and not played yet: `sample=` was
  written off as unreadable, and it is a positional index into a list
  the level carries itself — `ZARIA1.DES` says `sample=sample.des`, and
  the level's `ETAPY` block holds that file (`SAMPLE.DES`; KADMAR.07
  writes `SAMPLE.LST`, SADES.06 `SOUND.DES`). ZARIA.01's 27 rows are
  the game's verbs, and five of its placements name a sound — the two
  tool groups on their member lines (`KIJ.GRP`/`KILOF.GRP`:
  `sample=10` = `przedm.wav`, `przedmiot`, "object"), the crown
  (`sample=18` → `korona.wav`) and the two boxes (`sample=19` →
  `surprise.wav`). Now carried per placement (`PlacedObject::sound`,
  FORMAT_VERSION 26), with the cook warning when a named index is past
  the end of that list. Each row's SECOND number is the rate to play
  AT — 16 400 Hz for 26 of them, 13 400 for the lion in the water —
  and never the file's recorded rate; the CD's `SOUND` bank is 291
  records (269 plain mono PCM WAVs, 8-bit unsigned in 262, 16-bit in 7;
  22 `.MOD`), and exactly one file in it is recorded at 16 400, which is
  what a bank made FOR that list looks like. The cook copies those files
  verbatim into `sounds/` and keeps every row, its asked rate and its
  own `fmt ` in `manifest.sounds[]` (FORMAT_VERSION 25); they PLAY now
  (`crates/ll_game/src/sound.rs`, cpal): the default output device is
  opened at load, every row is resampled ONCE to the rate it asked for —
  `output[k] = input(k · play_rate / device_rate)`, so length and pitch
  follow the row and not the file header — and the mix is summed in f32
  and converted to whatever format the device wants, with one master gain
  (0.55) because no volume is authored anywhere in the shipped data. The
  device is optional: no device, or `--mute`, gives a quiet level and the
  simulation cannot tell (`--spawn "1500,190" --steps 600 --script
  "w4.9"` ends at the same hash with sound on). Playing today: exactly
  the five placements this level authored — `przedm` on both tool
  pickups, `surprise` as each box opens, `korona` as the crown turns —
  the lion's own body, matched to the bank BY THE ROW'S OWN NAME:
  `jump` off the ground, `wpad` as the water takes him (the same word as
  the authored `A_WPAD`), `lewzwody` as he comes out of it, `au` when a
  blow reaches him. That last pair is the proof the asked-rate law is
  real and not a knob: 26 of the 27 rows ask 16 400 Hz and exactly ONE
  asks lower, 13 400, and that one is the lion in the water — the level
  pitched his underwater voice down and wrote it as a number in its own
  list. And his HANDS, same law, every row named by the level for the
  thing it is: `kilof` at every pull of the pickaxe at the rock (its
  state loops `GOTO_REL 3`, so the row is asked per pass, not per press,
  and at the pass's `m`-word row — the authored blow, 96 of its 120
  ticks — not the pass opening, which the ear refused 2026-11-30),
  `lewglaz` at the work
  on a boulder (`lew` + `głaz` — a two-word row names the pair), `rzut`
  at the fruit leaving his hand (`kokos` was played where its flight
  stopped — an ENGINE READING the ear refused 2026-11-30; the impact is
  silent now and the fruit's row unplayed),
  `miecz` at the first tick of a blade's authored strike window
  (`ATC_ON`…`ATC_OFF`, so the sound is on the blow, not the press —
  ENGINE READING, one blade row for the two blades this level gives
  him), `katapult` at the fling and `balon` at the pop. And the ANIMALS,
  by the same law: `Sound::play_action` resolves the class name the level
  placed (whole, or abbreviated the way the level abbreviates it — its
  `NOSOROG` rows read `noso`; `SEP2` is `SEP` again with its own art) with
  `at` for the attack and `de` for its death, so `nosoat` answers the tick
  its own `ATC_ON` row puts the bite out — the same point the lion's blade
  is taken at, not the tick its state begins — and `nosode` the tick its
  last life ends; `pajakat`/`pajakde`, `liszkat`, `sepat` resolve the same way, and
  a scorpion with no `sepde` row dies silent because that is what this
  level's list says. (SUPERSEDED: that name match was this engine reading
  what the level writes on its states — see the `smpauto` item below, and
  `Sound::play_action` is gone with it.) And the level's STANDING water, heard WHERE IT IS:
  `Sound::stand(name, level)` / `stand_off` take a row by name and are
  idempotent, so `frame` states the world every tick — an authored
  `ZWODOSPD` column flowing, and `Waterfall::water_distance` saying how far
  off its water is — and `wodospad.wav` runs with the falls, looping at the
  length the level authored (it wrote no loop points), one voice aimed at
  the nearest flowing column, never evicted, silent from the first tick with
  `--dry-falls` and silent a thousand px away at the level's own start. The
  falloff (full at 150 px, gone past 450) is ENGINE LAW and named as such:
  no volume and no reach is authored anywhere in the data. THE `.MOD`
  MUSIC LANDED since: the bundle carries the level's `muzyka=` module
  verbatim (`music/zaria.mod`, FORMAT_VERSION 30) and
  `ll_format::modmusic` renders it — its player checked BIT-FOR-BIT
  against the shipped game's own — starting with the level, looping at
  its own table's seam, `M` hushing it. Still open, in
  this order: the rows that name law left unexplained — `metal`, and the
  plain calls
  `nosor`, `liszka`, `sep`, `spider`. THOSE WERE THE LEVEL'S OWN WORDS,
  written where the name law could not see them: a script state's header
  carries `sample=N` and one of its rows writes `smpauto` to say which
  row asks. A census of every `.MOV` in the shipped set (507 such records)
  and of this level's 47 states names 22 of its 27 rows, including all
  five of those: `[A_DOSTAL] sample=11` is the rhino being hit
  (`nosor.wav`, a plain call, not `noso`+`de`), `[A_DOSTAL] sample=5` the
  vulture's (`sep`), `LICHA`'s attack, hurt AND death all three point at
  `liszka`/`liszkat` — a LIZARD's rows, for a class named louse, which no
  name law could ever have read — and `metal.wav` is `[A_BORRING]
  sample=2`: the lion's own rest sits down, puts a Walkman on and
  head-bangs, its sheet is `borring`, `A_TO_BOR(1)=AC_TIME` hands to it
  and `[A_DRAP]`'s own `time=` word arms that hand-off. `spider` is
  genuinely unused here: no state or placement of this level names it, and
  byte-compared with `pajakde` it shares its last 1 936 frames and
  differs only in the loud front. Now carried: `StateTimeline::sound` and
  `ObjectAnim::sound` (the level's row, and the timeline rows that write
  `smpauto`, renumbered like the attack windows), plus `time=` parsed as
  the state property it is — ZARIA.01's boxes say their own 350 ms open
  time that way, which this engine had been reading out of `transitions`
  as a hand-off to a state called `time` (FORMAT_VERSION 28). PLAYING
  THEM STARTED: the level's animals now ask their own rows — being hit is
  `nosor`/`sep`/`liszka`, dying is `nosode`/`liszka`, the louse's bite is
  `liszkat` — at the second the state's `smpauto` row says, and
  `Sound::play_action`, the `-at`/`-de` name match this engine wrote
  before the level's own word was readable, is gone. Three of its animals
  that were mute when struck now answer, its louse is heard end to end,
  and its vultures die silent because `SEP.MOV` names no `A_DEAD` row.
  Its MACHINES ask the same way (`Gadget::just_asked`, one ask per run of
  a state's rows): the ladder's `A_DROP` is `drab.wav` at its SECOND row —
  a sound no name law could ever have reached, `drab` being neither a
  class nor an act — and `[A_RUN]` of `KATAPULT` asks the plant's own
  `katapult.wav` at its seventh row of ten, which replaces this engine's
  "play it by name at the impulse". Only `SPLYW`'s `A_RUN sample=26` is
  left alone: the water is a STANDING sound here (`Sound::stand`), aimed
  at the nearest flowing column and following the state of the water every
  tick, which is a better answer than one ask per animation loop.
  THE LEVEL'S ROW, WHEREVER IT SITS: `PAJAKZ.MOV` and `NOS.MOV` write
  their attack word on the state's FIRST row, with the bite armed at rows
  6 and 3. As written the hiss runs through the wind-up and the grunt is
  0.3 s early; this engine moved such asks to the bite (`27b16b9`),
  reverted to the record (`e34959a`), and the game itself settled it —
  played, the wind-up hiss reads as a desync — so an ATTACK word is now
  asked at the LATER of the row written and the row that opens the reach
  (`ask_at_strike`, the user asked it 2026-11-30); hurt and death, being
  reactions, stay exactly as written. The BITE is unchanged: it stays at
  the `ATC_ON`…`ATC_OFF` rows its own record arms. Still unplayed:
  `kokos` is the one row of the 27 that neither a state nor a placement
  points at — it was played as the fruit's flight ending, an ENGINE
  READING the ear refused, and the impact is the level's silence now.
  IT IS PLAYED AGAIN, WHERE THE LEVEL'S OWN WORD SAYS IT BELONGS
  (2026-11-30, the user: "kokos.wav should be a sound of collecting
  coconut(pocisk)"): collecting the fruit asks row 9, because the fruit's
  ART is the same word — its 16 `POCISK` placements are built from
  `kokos.ani`, sheet `pocisk_kokos`, and the level's row is `kokos.wav`.
  The 16 placements write no `sample=` of their own, which is the whole
  reason the fruit was the only silent pickup in the game while both tool
  groups (`sample=10` = `przedm.wav`, "object") were not; an authored row
  on a fruit placement still outranks the name (`pickup_sound`, and its
  test reads the shipped bundle: 16 fruit placements with no row, both
  `GRABOBJ` with row 10, row 9 = `kokos.wav` against that sheet). The
  impact of a thrown body stays silent, as the ear refused it. README
  now carries THE WHOLE MAP — all 27 rows, what asks each and when, the
  tune, the films' audio and the silences ("The sounds"). The row that was
  still missing turned out not to be a row at all: the lion's `A_DEAD`
  carries no `sample=` in ANY shipped level — ZARIA.01, ZARIA.02,
  SADES.06, RAN.01, LONA.05, TUNGA.11/2.12, KARA.07, ENA.03/ENA2,
  JUNCTION read the same — while every animal's `A_DEAD` does (the user
  asked for it the same day: "death animation have no sound, it should
  mute all other and play own"; auditioned `kokos` against `przedm` and
  the second is the tools' row, so the search was open). Reading the
  whole `data/SOUND` archive closed it: **291 records, 269 effects and 22
  modules**; every effect is named by at least one level's `sample=` list
  and no level names a file the archive does not hold — but of the 22
  tunes, 11 are named by `muzyka=` and 11 by NOTHING. Those 11 are the
  engine's own: one end tune per chapter (`SADESDEA`, `TUNGADEA`,
  `KARADE`, `LONADE`, `KADMDEAD`, `K2DEAD`, `ENA2ED`), plus `MAPKA` (the
  map), `LOOSER` (the loser screen), `RAN1`, and `DEATD.MOD` — the only
  one with no chapter in its name, whose own 20-byte header title is the
  author's word `deatd`. ZARIA has no end tune of its own, in neither of
  its levels, so that ONE tune answers a lost life in ZARIA.01 and in
  ZARIA.02, which is what the user hears and said ("that sound is shared
  for zaria 1 and zaria 2 death", then "it is death music"). Built as
  MUSIC, not a row: the cook carries it as `music/death.mod`, by ROLE,
  because nothing in the level data asks for it by name (`death_tune`,
  `FORMAT_VERSION` 32 → 33); the game renders it at load like the level's
  own tune; the mixer gains a `solo`, so a deflation OWNS the speakers
  and every other ask is silence while it runs, and the level's tune and
  its water come back only when the cut ends and the game states them
  again. The cut is then HELD to the tune's length — the state's own rows
  at the pace their rows were written at, then its own tail loop
  (`loops: (30,27)`) repeated, never stretched — because a cut that stops
  in the middle of its own music reads as a picture that was cut off (the
  user, same day: "bit longer couse it seems be cutted, and music is
  longer than animation"): 151 rows over 15.1 s here, still skippable on
  any key, and it always starts from `death_rows`, the record's own list,
  so a second death costs the same cut and not a longer one. The two
  debug tools that found this are in the tree: `ll_cook --example
  mod_titles` (the 20-byte titles the shipped author wrote in each
  module's header — the only reading of those 11 unclaimed tunes that is
  not a guess) and `--example render_mod` (one rendered through this
  project's own module player so it can be HEARD before anything is
  decided about it).
- A ROW CAN NAME ANOTHER SHEET. A script row written `s <stem> <frame>,
  <dur>` says what THAT row draws, and the frame counts frames of the
  sheet it names. Census of ZARIA.01's own 33 scripts (`cargo run -p
  ll_cook -q --example art_switches -- …/ANIMACJE ZARIA.01`): 12 such
  rows, all in the lion's two scripts, in exactly two states —
  `[A_TO_BOR]` sits down on `seq=idle` and takes up his radio over its
  last five rows on `borring`, `[A_FALL_DOWN]` opens on `idle` before its
  own falling art — and none in any object script. Now carried as
  `StateTimeline::art`, `(row, sheet)`, with each switched frame checked
  against the sheet its line names (`FORMAT_VERSION` 28 → 29): those
  numbers happen to fit both sheets here, so the manifest moves no row —
  what the bundle could not say was WHICH art to draw, `borring`'s fifth
  frame asked of `idle`, which has nine frames to `borring`'s thirteen.
  ENGINE READING, the scope, named at the field: the line is its row's,
  and the state keeps its `seq=` — the wider "from here on, always"
  reading would leave `[A_FALL_DOWN]`'s own `seq=fall_dn`, the art that
  state exists to draw, unused. Its first consumer is the lion's own
  Walkman, below: `[A_TO_BOR]`'s rows are drawn from `idle` and then from
  `borring` through `StateTimeline::row_art`, which the renderer asks at
  the row the animation is on (`Lion::anim_row`). `[A_FALL_DOWN]`'s one
  `s idle` row is carried, checked and not drawn — this engine draws the
  fall from its own `seq=fall_dn`.
 - THE LION'S WALKMAN, which is what those states say he does. `[A_DRAP]`
   arms `A_TO_BOR(1)=AC_TIME` when its own clock runs out — and that clock
   is `[A_DRAP]`'s row list, 31 rows the idle art cycles whole, so the
   wait is one pass of them (14.5 s of standing, read at load with
   `row_clock_seconds`) and not a number this engine picked: `time=350` on
   that header would sit him down inside his own first standing row.
   `[A_TO_BOR]` sits him down over those rows and takes the radio up,
   `[A_BORRING]` asks `metal.wav` — row 2 of the level's list, from its
   SECOND row, asked once at the tick that row begins, on the clock its art
   plays at (`row_start_clock_ticks`, the same pairing the animals' and
   machines' rows get) — and `[A_BOR_END]` puts it away. All three are
   `F=0,0 G=0,0` states whose rows are nothing but art, so their lengths
   ARE their rows at the art's own clock: no state feed, no ÷4, one clock
   for picture and sound. ENGINE READING: the wait ends when the player
   asks, with any key — `[A_BORRING]`'s rows loop (`12,0` back to its
   fourth) and name no length, and its only key-written line is `|K_ANY`;
   the way out runs through `[A_BOR_END]` rather than out of the pose,
   because the frames he is on have him sitting. A tool press, a blow,
   letting go or a hit answer first, as his script raises them from every
   state. Still unread: `smp_loop 0` on `[A_BORRING]`'s first row — the
   row loops UNDER him, which is the level's word for a standing sound (it
   writes it for its water too, `1,200,smp_loop 13774`, and its falls
   already loop by this engine's standing law) — and the `VOL_MUSIC`
   numbers, 170→120→80→40 down the sit and 60→110→190 back up the stand:
   the level ducking its own music for the radio. The music plays now
   (`music/zaria.mod`), and the radio's law is wired in its plain form
   (2026-11-30, the user asked it): while the sit runs the tune is OFF
   and `metal.wav` STANDS, looping by the state's own `smp_loop 0`;
   putting the radio away ends the song and brings the tune back. What
   stays unread is the RAMP — those numbers are ducking, not off, and
   reading them would be a volume curve the game never shows.

Accept: a scripted walk-through of the whole ZARIA.01 to its exit,
window-verified end to end.

## v0.2 — frame around the game

(The frame as it now SHIPS — boot chain, title card, menu, and what the
ends hand back — is described as one flow in
[docs/architecture.md § Game flow](docs/architecture.md#game-flow-boot-chain-title-card-menu-level-switch);
the dated entries below stay as the record of how it got that shape.)

Title/menu (`LEO` screen), intro & rights screens (`LOGO.IS`,
`INTRO_P.IS`, `PRAWA.IS`), level select gated to implemented levels,
high-score/lives framing as authored. The `.IS` reader is DONE ahead
of the rest: `ll_format::is` decodes every shipped film byte-exactly
against the original's own codec — container, band opcodes, palettes,
and the clock, which is the audio's (DMA blocks of 1/70 s; no fps in
the file). The cook carries them VERBATIM (manifest v32, `films/`,
roles `level_end`/`game_end` — the same law as the sounds and the
module), and the GAME frames a level with its own two cutscenes: an
interactive launch OPENS with the authored green title card — the
`<stem>.PCX` the level's own `ETAPY` block carries, cooked to a still
(`manifest.title`; its index 0 is the game's screen black, its greens
the recovered menu DAC's) — and a won level ends with its OWN last
animation, `A_ODLOT` inside the world, THEN its named film carrying
the SEP and the lion over the jungle to the credits (2026-11-30, the
user: the flight "should be appears at end", "at begginig should be
green titles with name of level like in orginal" — decoding ZARIA1.IS
frame-for-frame is what settled which is which); `KONIEC` rides the
bundle for the GAME's end, which this build does not reach. Cards and
films present on the film's own audio clock through the level's mixer,
any NEWLY DEPRESSED key takes them down (a held key auto-repeats and
is not a press; the end film is seen for 2 s first — the user saw
the grab but no film when a hand still on the attack key skipped it
at its first frame), and measurement runs never see them. DONE
too, and NOT a film: what a lost
life looks like — the original's black-screen cutscene of his own
`A_DEAD` rows on the `death` sheet, the balloon deflation centred,
any key skips, the world and the next life go on when it ends
(2026-11-30). What remains here: the boot screens before the menu.
The music half is DONE
too: the `.MOD` the level names is carried verbatim and rendered at
load by `ll_format::modmusic`, its player verified bit-for-bit against
the shipped game's own; the tune plays with the level, loops at its
table's seam, and `M` hushes it.
The SHAPE of the picture is DONE
too, and it is the game's shape, not the window's: every frame goes
into the largest 16:9 rectangle the surface holds (`aspect_fit` → a
`DrawRect`, the pass run there by viewport + scissor), its margin
cleared black, and what the camera frames is the REFERENCE picture
(1280×720) over the zoom — the window's size decides only how big
those world px are painted, never how much of the level is visible
(2026-11-30, the user: fullscreen "change[s] proportion of screen",
"by default it should be static"; then, of a fullscreen that showed
all of it: "when i press f11 i see whole level, inproper rendered").
So a fullscreen on a 16:10 panel gets the same 640×360 world px at
3× and black bars, and `--shot` writes the same picture at any
window shape. winit 0.30 offers no aspect-ratio constraint, so the
letterbox is the only enforceable law; `F11` frames the game
fullscreen to see it, and `--window W,H --shot` writes the whole
window, bars and all. SEEING THE WHOLE LEVEL AT ONCE survived as an
OPTION rather than an accident — `--world-view` frames the level's
own 2240×700 rectangle, at the level's proportions and centered,
never pulled to 16:9 (the user asked for it as "a parametr on run
not by defaul", "whole level in its proportion not wtch changed to
16:9"). The interface is framed with it: the belt measures itself
against HALF the
authored 320×200 screen, because at the playing zooms the authored
size filled a third of the picture (the user, same conversation: "hud
is to big in current resolution, should be scaled down") — same art,
same corners, same order, half the share, at any zoom.
And the camera that frames it is measured in SHARES OF THE PICTURE
(2026-11-30, the user at the running picture: "camera seems not
enought move in direction of moving what resulting bit too much space
in the back and not enough in the direction of travel"). Its deadzone,
its lead and its look shift were world px — a number about the zoom,
not about the frame — and the lead was a tenth of the picture while the
deadzone pushed him a whole zone the other way, so at his top speed the
bigger half of the screen was the ground BEHIND him. All three are
fractions of the picture now, and the lead a quarter of it, which puts
him running INTO the bigger half: 43 % from the edge he came from, 57 %
of the picture ahead of him, measured off the rendered frames. The
answer came in two steps, because the first one over-corrected: at a
lead of a THIRD of the picture the same user read "now camera movement
seem be to agresive" — a lead is also a MOVEMENT, asked every time he
starts, stops or turns. So the framing law has a speed half now: the
view is never asked to cross more than half the picture in a second
(its worst one-frame step on a start or a turn: 3.3 px before, 10.3 px
at the first widened lead, 4.4 px now), and the room arrives 2.2 s into
a run and 0.8 s after a turn instead of in a swipe. The 46 px look-pan
is unchanged, because the look was never the problem. A share is still a
LEAD: `follow::standing_still_keeps_him_centred` keeps a level read
while standing still framed about its middle, and the carrying-blow
test's limit is written as a fraction of the lead so a wider lead does
not rewrite the test. What the change does NOT touch is the view's world
clamp — the room ahead ends at the map, and `--world-view` still frames
the whole level without moving at all.
THE WAY HE WAITS, answered at the running game (2026-11-30): his Walkman
wait looped badly — "animation with walkmen is badly looped, lion hiding
headphones in loop". `[A_BORRING]`'s rows jump back to where they repeat,
and a jump cannot say where the cycle ENDS, so this one ran to the end of
the row list, whose last row draws `borring` frame 4: the radio back in
his bag, once a second, in the middle of a state that exists to play a
radio. The law written is that a wait which repeats may not return to a
frame without the thing it waits WITH (`main::loop_rows`,
`Tempo::LegacyLoopBetween`): the cycle is closed at its own far end, on
the frames that hold the radio at his ear, and the reaching rows that
open the state stay a way-in played once.
AND THE WAY A LIFE IS SPENT, same sitting: the black deflation cut kept
its lion on one vertical line for its whole length, though the second
half of that animation is a streaked body blown sideways — "second part
of animation shouldnt be centred, lion without air should go right". The
puffing half keeps the centre line the original framed it by; from the
first streak frame the body travels right, at the pace its OWN rows run
at and never at a share of the length of the cut, because that length
belongs to the tune the cut is heard with and a travel measured against
it "runing slower than animation indicate" (the same user, minutes
later). Carrying him from the moment the life was spent instead put a
jump on the screen and eased to a standstill — "walking in place" — so
the carry begins AT the first deflated row and every SECOND of the
animation carries the same share of the picture
(`DEFLATION_CARRY_VIEW_PER_S`), whatever length the tune gave the cut.
AND ITS TEMPO, same sitting again: "after waching tempo of animation is
inproper vs sound, there are 2 tones first should be where 'back' are up,
second when move forward". The tune a life is spent to does keep a grid,
and it is read off the RENDERED audio rather than off the module's
pattern rows — 10 ms loudness windows, and the delay at which the tune
most resembles itself IS the gap its tones share: 720 ms for
`death.mod`, its first tone at 100 ms (`sound::tone_grid`,
`Sound::death_beat`). The settled loop of the deflation is two poses, so
the deflated half is held at HALF that gap: his back up begins on a tone
and his body stretched forward begins on the next one, and four rows
being two tones the cycle keeps the grid for the whole tune
(`keep_time_with_the_tune`, `back_up_frames` reading the arches off the
sheet's own frame heights). The rows that puff him up are not touched —
"it only touch second part of animation, first is properly sync" — so the
grid is met by holding the first deflated row, at most one tone's worth,
until the next tone falls; and because those rows are no longer one
length, the carry stopped being counted in rows. A state played this way
rides a new tempo, `Tempo::StateFeedFrom`: the record's row-ms at the ÷4
state-feed clock (`lion::ROW_MS_PER_S`, now named in one place), cycling
the rows its own `GOTO_REL` names. A tune with no steady grid, or a
level played with `--mute`, answers `None` and the cut keeps the rows its
record wrote.
AND THE SAME DAY, THAT TEMPO WAS UNDONE: "second part of animation
after lost life is still to slow, mayby change strategy and try to sync
it with first part". The tone grid was met exactly as asked and the
picture still read as slow motion, because a tone every 720 ms and a
loop of four rows is a row every 360 ms against the 100 ms the first
half runs at — the cut switched into slow motion half way through, and
that is what the eye was objecting to, not any missed tone. So the
deflated half runs at the PACE OF THE PUFFING HALF, every row of a held
cut at the length its record wrote, and the tune's length is covered by
MORE COPIES of the state's own loop rather than by longer rows: the
measured cut is now 151 rows over 15.1 s instead of 55 over 14.9 s, and
his centre walks 316 → 369 → 422 → 465 → 556 → 622 px across it. What
survives of the tone work is what the picture needed regardless: the
row list is longer than the state's own, so the cut's framing and the
carry are both clocked by the animation's own row clock
(`Tempo::StateFeedFrom`, `lion::ROW_MS_PER_S`,
`DEFLATION_CARRY_VIEW_PER_S`) and never by a row count or a share of
the cut's length; `sound::Beat`, `tone_grid` and `Sound::death_beat`
went away with the feature they served. Lesson kept: the user's eye over the record, and one pace
through a cut beats any beat it lands on.

THE CLIMB'S PACE, measured the same sitting: "animation of clawling is to
slow". It was not the animation. The climb had a speed written beside it
(`CLIMB_SPEED = 150` px/s) while its pose ran its authored rows at half a
second a cycle, so the body rose nearly four times faster than the frames
pulled themselves up — a lion climbing past his own hands. The pace is now
read off the art that draws it (`climb_pace_px_per_s`): a gripping hand
keeps its place while the body rises to it, so a cycle's climb is exactly
how much lower that hand sits above his feet in the frames that follow,
summed around the cycle over those same rows' seconds. That measures 31
px/s up this level's ladders and 59 px/s up its ropes, and it agrees with
the props it is drawn against — the ladder art repeats its rungs every
16-17 px, so one cycle of that pose climbs exactly one rung — and with
the record's own climbing pace, the pickaxe's `m 9,-40` at a pass of its
rows: 40 px a second, between the two. The pose's clock was left alone:
`A_WSP`/`A_WSP_LIN` play their own row-ms at the ÷4 state-feed clock
(`Tempo::StateFeedFrom`), as every other authored state here does, so
there is no cycle constant that can drift away from the travel either.
To check any of it from one command, `--climbs-down` starts the level with
its ladders and ropes already let down — the state the catapult fling or a
jump to a hanging rope reaches — because the route to the first rung was
otherwise the whole opening (and that recipe, `w2.8,i0.2,j0.6,…`, no
longer flings in a scripted run: noted, not chased here).

THE RHINO'S BLOW ARRIVES WITH ITS HORN, the next item of the same
sitting: "the rhino's damage arrives before its attack art". Measured
first: its record arms the blow on row 3 of nine rows of 400 ms (`ATC_ON`
… `ATC_OFF` = rows 3…7) and its art comes DOWN through rows 3, 4 and 5 —
the horn's tip sits 22 px, then 18, then 23 px above his feet — so the
tip is at ground level, in the lion's legs, only at row 4. The engine was
spending the damage on the first tick of the armed window, 0.31 s into a
0.90 s state: a tenth of a second before the picture reached him. So the
window is now OPENED by the art: the cooker compares every row of an armed
state with the pose the animal stands in (the ink of the packed frames,
placed by its own foot anchor — the pose shift, not a pixel diff, so a
palette never enters it) and carries the one row that reaches furthest as
`ObjectAnim.contact` (FORMAT_VERSION 34); the game opens the strike window
no earlier than that row, and the close stays exactly where the record
wrote it, because a pull-back is still touching what it bit. The record
says WHEN A BLOW MAY LAND; the art says WHERE IT LANDS. This level's four
attackers measure rows 6 (spider, 0.60 s), 5 (louse, 0.50 s), 5 (sep,
0.50 s) and 4 (rhino, 0.40 s): three of them the record had exactly right,
and the honest general rule was worth the one it corrected. The egg's
release row is NOT moved — the throw of the level's birds is an accepted,
measured thing (`sep hits the lion … 0.67 s into its flight`) and it is
asked of `ATC_ON`, as written. Lesson kept, again: measure the art before
changing the law, and check the animals that were not complained about.

THE ENDING FILM FOLLOWS ITS OWN ANIMATION AT ONCE, the next report of
the same sitting: "the lag between the level's catch animation and the
end film". Measured, the win chain was 2.4 s of flight (`A_ODLOT`: 32
rows of 300 ms at the ÷4 state clock — the last rows ping-pong 28, 27,
26, 27, 26, a wing-beat, not a rest) and then a **2 s beat held on its
last frame** before the film was asked for (`WIN_END_BEAT`). That beat
was a second guard for the same failure the film already survives: the
first frame of a film could not outlive a skip, so the film is SEEN for
`END_FILM_SEEN` on its own and a HELD key stopped being a press — and
between those two, a still held in the middle of a wing-beat is nothing
but a stall. The pause is gone: the film is asked for the tick the
departure's rows are done, and the level's ending is one cut — 2.4 s of
flight, then the film, nothing in between. The held last row
(`departure_end`, `Tempo::LegacyHold`) stays as what is drawn while the
film opens and for runs that frame no film at all. Measured again: "it
takes him and flies away" → "the film zaria1 starts" is 2.4 s apart, not
4.5 s. Lesson kept: a guard bought for one bug still costs its seconds
every time the chain plays.

CLIMBING WAS ASKED ABOUT AGAIN the same sitting, twice over, and the
engine ended where it started — worth recording so nobody re-walks it.
First: "ladders climbing is now to slow", then precisely "ladder and
rope should have same pace". Measured the two poses again: the rope pose
draws 25 px a cycle and the ladder pose 17, so the level really does go
up a rope at 59 px/s and a ladder at 31, and that gap is a property of
the art, not of the engine. Two answers were built and tried. (1) Play
the ladder pose ~1.9x faster so its own pull reaches 59 px/s: the climb
matched and the ANIMATION broke — ten rows at 26 ms each is a loop the
eye cannot hold, and that is what "with climbing animation is something
wrong, it seems be cutted / looks like not all animation frames appear,
like its not full loop" was. The row duration of a climb pose is a
legibility limit, not a dial; that experiment left a named floor in the
notes (a pose row under ~40 ms stops reading as a loop). (2) Keep both
animations authored and let the ladder's body carry the further distance
at one shared 59 px/s — defensible (the reverse-engineering record
measured the ORIGINAL climb at ~100 source px/s on this same art, over
3x what these frames pull), and it played, but the user checked the
original and asked for the previous values back: "nvm i checked orginal,
animation is ok", "back to values before i request last time to fix".
So each climb still goes at the pace its own art draws, the poses play
their authored rows, and the only thing this sitting added to the climb
is the measurements and the floor. The question that stays open is the
one the user keeps pointing at: a level whose two ways up feel different
is a playability problem, and the honest fixes left are level-side
(shorter climbs) or a pace band that is knowingly art-for-a-pixel
over-travelled — not a faster pose.

AND THEN THE USER PICKED THE OVER-TRAVELLING PACE THEMSELVES: "increase
ladder pace to 40", which is the option that entry named — and the exact
number is the record's own, `A_KILOF`'s `m 9,-40`, the same 40 that
`CLIMB_PACE_FALLBACK_PX_PER_S` answers with when nothing can be
measured. So `offered_climb_pace` puts that number under every MEASURED
pace: this level's ladders climb at 40 px/s (verified live: 120 px over
180 presented frames at (200,683)), its rope is left at its own 59
byte-exact, and no pose's clock moved — the ladder's body carries 1.3x
what its hands draw, against the original's ~3x. Test:
`a_climb_is_never_offered_slower_than_the_level_asks_of_one`.

SAME SITTING, ONE MORE: "when lion catch ladder/rope i cant jump when is
pressed up or down button". The grip required the jump key to be pressed
with the direction keys UP — and `u2,j0.5` is exactly the two-handed
gesture of a hop off a rung, so the press was swallowed. `[A_WSP]` names
`A_PRE_JUMP(1)=K_JUMP` as its own jump exit, so the record is on the
player's side. Space now ejects whatever the climb keys do; what that
guard half-right protected — the same held Up re-grabbing on the next
tick — moved to where the grip is asked for: no grip while the hop is
still RISING, a re-grip when he falls back inside the column with Up
held. `a_jump_off_a_rung_works_with_the_climb_key_held` replaces
`re_pressing_up_keeps_the_grip_a_space_press_hops_off` (a `jump_pressed`
alongside Up cannot even occur in this game's mapping — Space is the
only jump key). Verified with `--climbs-down --spawn "200,683" --script
"u1,j0.4"`: at step 170 he is mid-hop a metre above where the plain
climb stands, pose `A_PRE_JUMP`, ladder beside him.

LOOKING UP AND DOWN CAME IN AT 4x THE WRONG CLOCK, AND LOOPED: "looking
up, and looking down animations are to slow in relation to lion
movement" (2026-11-30). The record's row grammar writes EVERY `.MOV`
row at 4x the state's own clock — `ROW_MS_PER_S`, the ÷4 the climb and
the work states already run at — and the two look states alone were
being played at full source milliseconds: 1.7 s a glance, 1.9 s to
settle into a crouch and back, against a walk cycle of 0.5 s. Fixing
the clock alone then drew the second report: "animation of looking up
and looking down is looped". Right — a there-and-back row list CYCLED,
so the held crouch kept standing up through the wait and the held
glance kept coming back through level eyes: a repeating wait returning
to frames without the very thing it waits with, the fault already
refused for the Walkman. And the authored state says the same thing in
one row: `WAIT !K_DOWN` sits on the bottom of the squat — STAY there
while the key is held; the way-up rows belong to the release, which
leaves for Idle. So `look_timeline` cuts the crouch at its WAIT row
(look-up already ends on its glance) and `look_tempo` plays any look
list ONCE at the feed clock and holds its last frame: way in ~0.3 s
for the crouch, ~0.4 s for the glance — the walk's rhythm, which is
what "in relation to lion movement" asks for — then nothing moves
until the key lets go. Rows and their authored numbers untouched up to
the cut; only the clock and the tail. Test:
`a_held_look_gesture_holds_its_look_instead_of_cycling_it`. Live: at
(400,683) with Down held from step 0, bending at 0.125 s, fully
settled by 0.25, STILL down at 0.75 and 1.25 — and standing the
moment `d0.5,i0.75` lets go; the look-up holds its glance at 0.5 s
and 1.25 s alike.

ONE STARTED ATTACK, ONE BLOW ON THE LION: "spiders and sep can do
double hit" (2026-11-30). The engine already keeps a per-swing budget
against an animal's body — `hit_by_lion`'s fight id, one swing one
hit — but the animal's OWN attack had no matching budget over the
lion: the only thing between two aims of ONE strike window was his
A_DOSTAL grace, and this level's spider (bite out 0.60..1.20 s of
rows) and sep (0.50..1.00) carry windows longer than that grace. Walk
into a sep on its ledge and the same gesture logged two hits with no
second attack between them. `Creature::lion_bitten/note_lion_bite`
mirror the swing law this way round — the bite is spent when a blow
LANDS, never by an aim his grace swallowed (same discipline as the
fight id: an unlanded reach spends nothing, so the window may still
reach him once he can take it) — and a touch-biter (the fish, no
attack rows) re-arms only when the touching ends, so being pressed on
the lion drains him once per contact, not once per blink. Test:
`one_started_attack_puts_one_blow_on_the_lion`. Live A/B:
`--spawn "240,510" --steps 900 --script "w2"` before — two `the sep
hits the lion` lines (energy 90, 80) inside ONE `starts its attack`;
after — one hit per gesture, the second only from a new one.

THE BLINK KEEPS THE BODIES OFF HIM, NOT ONLY THE BITES: "during
i-frame phisical efect should also dont touch not only give no
demage" (2026-11-30). `step_fight` asked `solid_word` of every
animal's CURRENT state and separated the pair with the reference
build's own `body_push`, and it did that whether or not the lion was
in his reaction: a body that cannot hurt him was still dragging him
sideways while his own picture flickered. The loop is now
`push_lion_off_bodies`, and its first line is `lion.blinking()` —
the window `hit_from` armed, the same `A_DOSTAL` rows as the grace,
one clock for "no damage" and "no shove". (Naming found on the way:
the loop's local was called `gives_way` while `solid_word` answers
whether the state IS a hard body — `SEMI_SOLID` is `false`, `SOLID`
`true`. The value was used correctly; the name said the opposite, so
it is `is_solid` now.) Small on paper, since a semi-solid body pays
only a fifth of the penetration: the same walk into the rhino reads
`frame 60: lion x=1619.2` before and 1614.6 after, while every sample
outside a blink is identical (frame 420: 1665.7 both). Test:
`a_blinking_lion_is_not_shoved_by_a_body_that_cannot_hurt_him` —
the level's own NOSOROG, whose `[A_RUN]` writes `SEMI_SOLID`, moved
out of the meeting or left exactly in it.

THE JUMP ENDS ITS OWN CYCLE (again the Walkman): "animation of
using walkman is still badly looped, lion trying hide walkman
during loop" (2026-11-30). The first cut at this only trimmed the
state's LAST row, because that row draws `borring` frame 4 — the
radio back in the bag — and the cycle had been running to the end of
the list. The real reading is the reference build's own cursor law
(`ported/ll_play.c`, PR-323): "`goto N` / `GOTO_REL n` rewrite the
ROW CURSOR at the row's close… the jump does not suppress THAT, only
the step of the row that carries the word". So a cycle is the rows
from the jump's target up to and including the row that carries it,
and the rows after that row are the way OUT — never reached while
the jump keeps firing. `[A_BORRING]` marks its jump with a 0 ms
row (`12,0`) at row 8, and five rows follow it: the reverse pass
8,7,6,5,4, the radio from his mouth back into his hands. Cycling to
the end of the list played them every cycle, and that is the radio
"being hidden". `loop_rows` now returns `LegacyLoopBetween(target,
marked + 1)`; where the marked row IS the last row that is exactly
`LegacyLoopFrom`, which is what every other state on this level
still gets, so nothing else moves. Read off the art to be sure of
what the cycle is: frames 9…12 of `borring` have the HEADPHONES ON
HIS HEAD (the dance), 5…8 are him taking the set out and putting it
on — the way in, played once. Live: the walkman recipe's
`action=Boring` samples were `7 10 8 5 12 6 10 7 9 12` (the radio
back in his hands every cycle) and are `7` once then `10 9 12 11
10 12 9 12`. Test: `the_walkman_wait_cycles_only_the_rows_its_own_
jump_asks` — the span, the frames inside it, the reverse pass kept
out, and the Animator asked directly: once the wait is entered, no
way-out frame comes back. Open in the same reading: the animals'
states still end their cycle at the end of the list; no animal on
this level writes a `loops` pair, so this waits for ZARIA.02.

THE AIM OF A THROW IS TAKEN WHEN THE GESTURE BEGINS: "targeting
for distance attack should be done on begining of animation, not
same way like mlee attacks" (2026-11-30). The engine had one law for
a bite (the rows of a BITE hold the aim their first row took — a
body cannot turn mid-swing) and the opposite for a throw: `step`
re-took `aim_at` every tick while a throwing animal's gesture ran,
so the egg was aimed at where the lion had GOT TO by the time the
hand opened, and the test `a_throwing_animal_aims_at_where_the_lion_
got_to` said so out loud. The user's word ends the split — the
wind-up and the throw are one gesture, and a player who sees it
starting is playing that one: the re-aim is gone, and the aim a
gesture began with is the aim it is let go with. (The other half of
the old reasoning survives: nothing aims where the target is GOING,
so walking is still the answer — now twice, during the wind-up and
during the flight.) Test rewritten with the law:
`a_throwing_animal_aims_where_the_lion_was_when_the_gesture_began`.
Live A/B on the sep (`--spawn "430,500" --steps 700 --script
"w1.5"`): before — `aimed at (472,449)` (where he got to) and
"the thrown pocisk reaches the lion at (491,482): energy 90"; after
— `aimed at (432,442)` (where he STOOD), and "the thrown pocisk
comes down at (458,505)" behind him while he is already at 521.
A lion who stands is aimed at and met exactly as before (the
README's `--script "i3"` recipe is unchanged, hit for 10).

CENSUS OF AGGRO, ZARIA.01 (the user, 2026-11-30: "check that every
creature have aggro mechanism, and start distance attack bullet"). Done
by driving each placement against a lion STANDING at a known distance
(`--script "i6"`, `RUST_LOG=ll_game=debug`) and reading what the animal
does about it. Every kind answers the lion; two of them answer only at
contact, and that is what their own records describe:

- `SEP` (300,450), `scope=40`, carries a `POCISK`: its own body reach
  gets the bite, what is past the reach and inside `THROW_RANGE` with
  clear ground between gets the egg. Both halves seen live.
- `SEP2` (2120,200), `scope=200` — the widest authored notice on the
  level: bites AND throws, 10 each. Seen live from its terrace.
- `PAJAK` (1250,450 and 1460,120), `scope=100`: notices and walks at
  him from 100 px, bites at its reach. The (1250,450) one is not in
  the world at all while the supply runs — it stands under the falls
  and is one of the `waiting_creatures` that come out when the lake
  is cut ("the water is gone: 3 creatures and 2 balloons come out of it"), which the
  user confirms is the intent: "spider below waterfall appears when
  water stop falling". Both states seen live.
- `LICHA` (120/250/2050, 650), `scope=20`: its notice is SHORTER than
  its own strike (its reach measures ~50 px), so it never chases — it
  walks its authored strip and answers what walks into it. A lion
  standing 90 px away is left alone; a lion that comes to 50 px is hit
  for its authored 15. Nothing is missing here: the record gives these
  lizards no pursuit. They are territory, not hunters.
- `NOSOROG` (1700,600), `scope=[40,150]`: strikes at 80 px because its
  drawn body is 96 px wide, and its notice said 40 px — inside its own
  strike. THE one real gap; fixed in the entry below.
- `RYBA` (1090,680 and 1270,680): no `scope=`, no `A_ATAK` rows, no
  `bounds=`. Its answer is its body — contact for its authored 20,
  seen live with the lake drained ("the ryba hits the lion for 20 at
  (1090,680)"), and while the water runs it is a `waiting_creature`
  and is not in the world. There is no aggro to give it: no attack
  state in the record is there to be started.

RHINO AGGRO, RAISED (the user, 2026-11-30: "rihno aggro should be bit
increased"): the census' one finding. `NOSOROG` is the only animal on
this level whose `scope=` is tall and thin — `[40, 150]`, 150 px up
and down and 40 px along the path — and 40 px is inside the box it
strikes with, so read literally it first notices a lion it is already
hitting; the `accel: (180, 0)` its `A_RUN` writes, the hardest start
of any animal here (spiders and lizards 100, seps 110, every one of
them capped at 40 px/s), is never asked for anything, because a lion
walking at 180 px/s spends 40 px in a fifth of a second while the
horn comes out 1.2 s into its nine 400 ms rows. The engine floors a
rhino's sideways notice at its own record's OTHER number, 150 px
(`creatures::RHINO_NOTICE_PX`): not an invented range, the one it
already claims, and inside the range the level uses sideways (the
spiders 100, the SEP2 200). A `.max`, not a replacement — a record
that asks for more keeps more — and the authored `bounds=1680,1950`
and the vertical half of the box are untouched, so it still never
leaves its strip. Test: `a_rhino_notices_a_lion_the_other_end_of_
its_strip_away` (the rhino sets out along the ledge at 110 px; the
same box written for a lizard, at the same lion, does not; a record
asking for 300 keeps 300). Live A/B, the lion standing at (1800,660)
where the strip gives the animal 250 px to walk: the first attack
line comes half a second earlier and a FOURTH blow lands in the same
900 steps — "the nosorog hits the lion for 10 at (2025,682)" — one
the build before never got around to. Met from the left the difference
is 11 px: it takes him at x=1680 instead of 1691, because the record
leaves the animal 20 px of room in that direction; that is the wall
this does not cross.

THE WATER COSTS TEN, NOT FIVE (the user, 2026-11-30: "falling to water
should give demage"). The water already cost him something — 5 per
plunge, once, at the level's region or one of its falls' columns — but
`hud_energia` draws ten frames over the lion's 100 points, so the frame
index is `round(drained * 9)`: at 5 that is `round(0.45)` = 0, and the
meter never moved. The number is now the one this level already writes
for being hurt — the spider, the sep and the rhino all carry
`damage=10` — and 10 is exactly one whole frame of the face. The
"once per plunge however long it runs" law and every trigger of it are
untouched; only the size changed. Live: `--energy 60 --spawn "1440,283"
--steps 200 --script "a1.2"` went 60 → 55 and now goes 60 → 50
("…down the column to the pool at y=608: energy 50"); the other two
heads say the same (`--spawn "1050,292" --script "w0.45"` in at
(1077,295)); and the lake itself — `--energy 60 --spawn "1250,600"
--steps 400 --script "i1"` → "the lion goes into the water at
(1250,677) facing Right: energy 50", its authored exit then carries him
out onto the bank at (984,686). Test: the existing
`being_taken_into_the_water_costs_him_life_once_per_plunge` now pins the
size too — `ENERGY_AT_START - 10.0`, one whole frame — next to the cost
being paid exactly once per plunge.

THE LIFE COUNTER IS CAPPED AT NINE (the user, 2026-11-30: "verify that
counter of lifes is caped at 9, if not fix it"). It was not capped:
`grant` did `*lives += 1` for the box's `Effect::ExtraLife` with no
ceiling, and the interface asks for `lives.to_string()` out of
`hud_cyfryd`, the authored `cyfryd` digit strip, as ONE value — the belt's
fruit count is a separate field drawn two glyphs wide (`hud_cyfry_m`,
`{fruit:02}`), the life count is not. ZARIA.01 cannot reach the ceiling
today: its two `SURPRISE` placements write `power.count=1,1` (`--easy`
doubles them to `2,2`) and the level starts the lion at 5, so the most its
boxes add is four — nine exactly. Live under `--easy --power life`, the
near box pays twice ("an extra life — energy 100, 6 lives", then "…7
lives") and goes. The cap is for the levels that place more charges, and
at nine the offer is refused the way a balloon at full energy is refused:
`draw.give` moves on down the level's own roster, so the box gives
something else instead of wasting itself. `MAX_LIVES` is the ceiling;
test `the_lives_the_interface_counts_stop_at_nine` — the counter fills to
nine, a tenth offer returns false, and spending one opens the offer again
(the cap is on the counter, not on the reward).

THE BALLOONS UNDER THE LAKE WAIT FOR THE SUPPLY TOO (the user,
2026-11-30: "baloon below water should appears after water dissapears
same way like fishes and spider"). The level places six `BAL`; two of
them hang in its own water — (1270,460) in the column of the middle
fall, (990,608) at the near edge of the lake — and the engine had made
that waiting a rule about CREATURES: the split at load asked
`Supply::lives_in_the_water` of the placements in `creatures` only, so
the fish and the under-falls spider waited out of sight while two
balloons hung in running water, and were popped there. Now the same
predicate asks the same question of anything the level placed there:
`split_in_the_water` is one generic split (placement in, hidden list
out), the load-time creature loop and the balloon loop both call it, and
`lake_answers_creatures` became `lake_answers_what_it_held` and lets go
of both — creatures first, balloons in manifest order, their placements
un-hidden. `level_falls` came out of `init` with it, so a test can ask
the real level the same question (`the_balloons_under_the_lake_wait_for_
the_supply_with_the_rest_of_its_water`: two wait, four hang, and after
the release all six are out and nothing is hidden). Live: the census
line now says "the level's balloons: 4 hanging, 2 waiting under its
water", and the cut says "the water is gone: 3 creatures and 2 balloons
come out of it". Two README recipes moved with it: the balloon at
(1270,460) is in a fall's column, so it is only there to pop once the
supply is cut — the recipes carry `--dry-falls` now, and with the falls
running that spot has nothing to pop, which is the point. The pinned
frame for the `a1` scenario (`--spawn "1150,660" --steps 400 --script
"a1"`) moved with it, from 13ea3c38… to 0c463c00…: that walk used to end
with "the balloon at (990,608) pops: energy 100", the +32 healing the
dive's 10 straight off the meter, and the frame is the same walk with the
meter left at 90 — a picture-diff puts the removed balloon's own art at
screen rows 240..300 cols 192..270 (the red of `balonik` over the lake's
teal) and the `hud_energia` face at rows 320..358 cols 0..32. The other
two pins are byte-exact.

THE QUESTION-MARK BOX TURNS AT THE CROWN'S CLOCK (the user, 2026-11-30:
"increasing rotation of question mark suprise box, to pace like activated
checkpoint crown"). The level wrote its two boxes and its crown the same
turn: `SURPRISE`'s `A_IDLE` and `KORONA`'s `A_TWIST` are both 31 rows of
200, row for row identical. The engine read those two row lists as
different things — a reached crown's turn is built with
`Tempo::Cycle(crown_twist_seconds)`, and `crown_twist_seconds` is
`creatures::anim_seconds`, the rows' own length divided by
`TIME_FEED_SCALE`, the ÷4 every other authored state here rides — while a
placement with no state machine of its own got `Tempo::LegacyLoop`, the
milliseconds exactly as written. Same picture, 1.55 s against 6.2 s. A
rest loop is now asked what it is, and one that IS the crown's turn rides
the crown's clock: `object_animator`, the animator builder `init` runs
over every placement (the loop that used to be spelled out inline), picks
`Tempo::Cycle(creatures::anim_seconds(anim))` for `SURPRISE` and leaves
every other prop at its source tempo. `is_surprise_box` is the one answer
for the class, and `level_surprises` asks it instead of matching the kind
word inline.

Checked where the box is the only thing moving: `--world-view --no-bg`
frames the level at its own 1:1 scale and `--steps`/`--script` put the
world's clock where asked, so one frame every 15 steps for one second is
eight samples of the same box. New build: 8 different rows of its turn.
Old build, the same eight samples: 5, each row held twice. And the two
builds' pictures of the SAME step differ exactly there — 459 px inside
two 20×22 areas, at world (684..704, 454..476) and (1724..1744,
254..276), which is the two boxes' marks and nothing else in the whole
2240×700 frame.

Test: `the_question_mark_box_turns_at_the_crown_turn_clock`, against the
real manifest. It first pins the thing the law leans on — that the two
records ARE one turn, the same row count and row for row the same
durations — then asks the box's animator, the crown's turn as
`step_crowns` builds it, and the box as this file built it before, where
they stand after the same 60 steps: the box and the crown on the same row
of their turn, the old clock a quarter of the way there.

The pinned frame of the `w4.9` scenario moved with it, c6cb4d07… →
45408674…, and the diff says why: that walk's last frame has the box at
(1720,250) in it, and 239 px inside one 20×22 area at cols 544..564 rows
238..260 — that box's mark — is all that differs; the level, the lion and
the interface are pixel for pixel what they were. The other two pins are
byte-exact.

FIVE PX MORE UP THE LADDER (the user, 2026-12-01: "ladder climbing 5px
faster"). The floor under an offered climbing pace was the level's own
number — the pickaxe's `m 9,-40`, forty px a pull over a pass a second —
and it is still that number with five on top: `OFFERED_CLIMB_FLOOR_PX_PER_S`
= the record's forty (`lion::CLIMB_PACE_FALLBACK_PX_PER_S`, unchanged,
still what a bundle with no climb art falls back to) + 5. Only a climb
measuring below the floor moves, which is exactly the ask: this level's
ladder art draws 30.9 px/s and is now offered at 45, its rope art draws
58.8 and keeps 58.8. The rows' clock is untouched, as always — the extra
distance is carried per cycle (1.45x what the hands draw, where the
original carried ~3x), and the pose is never played faster. Live: the
grip names the pace it took, "lion gripping the ladder at (195,640) at 45
px/s" and "lion gripping the rope at (530,640) at 59 px/s" from the same
`--climbs-down` scenario, and at 150 steps of held Up the lion is 56 px
up the ladder's column in the picture, which is 1.25 s at 45.
`a_climb_is_never_offered_slower_than_the_level_asks_of_one` pins 45 on
the ladder and 58.8 on the rope; `a_climb_goes_at_the_pace_its_own_art_
pulls_at` still measures the art at 30.9/58.8 and compares both against
the record's own climb, not against the offered number.

THE BLINK AND THE I-FRAME WINDOW ARE TWO NUMBERS (the user, 2026-12-01:
"getting hit and using item (kilof) give blinking animation for whole
time of animation of climbing", then, asked which of the two readings
was meant: "in case of using kilof on wall blink should dissapeard, but
for whole animation character should have i-frame(be immortal), in case
of using ladder and rope blinking should disapeard when iframe timeout
come like in normal case"). Until now they were one countdown: `hit_-
from` armed `hurt_cd` and the draw path blinked on it. That splits:
`blink_cd` is what the picture shows, `hurt_cd` stays the immunity and
what `push_lion_off_bodies` keeps bodies off him for. Where a reaction
can play — ground, ladder, rope — the two are still the same number, the
reaction's own rows, exactly as the 2026-11-30 law wrote. Where his body
is held by an animation that plays no reaction, the two separate by
design: up the rock with the pickaxe (`A_KILOF`, which writes no
`A_DOSTAL` exit at all) the blink is never shown and the immunity is
stretched over the whole rest of the climb — and it is HELD there, not
counted down: the climb re-arms a pass at its own `AC_RECT,K_GEN1` row
and the window does not run out while the pose plays, so the whole act
is the i-frame window. It is only ever armed by a blow, so a tool held
out at nothing buys no immunity at all.
The stick at a boulder (`A_KAMIEN`) answers the same way because the
player asked the two tools alike ("same behaviour like with kilof should
be with stick") — the record does raise `A_DOSTAL` from its first row,
and playability outranks it here: the blow costs energy, the work on the
boulder goes on, its rest is the window, no blink over the pose. Under
water the pose is his own art and holds no other signal, so the window
is still shown there; that answer stands unchanged. A tool at NOTHING
(`A_KAMIEN_PR`/`A_KILOF_PR`) or off the ground bought him nothing: the
reaction plays, blinks, and the window is its rows and no longer ("using
it in air not giving effect of immortality nor cancel blinking"). And an
animal already dying plays its `A_DEAD` whole, with no blink on top of
it, while its window keeps running ("death animation should cancel
blinking in context of creatures"). Live, both sides: the pickaxe
scenario at steps 88…136 counted the lion's own body colours at every
step (608, 608, 619, 619, 619, 596 … 655) where the build before this
law lost him every 12 steps (…, 619, 619, 0, 596, 596, 0, 631, 631, 0,
655) for the length of a reaction he was never allowed to play; and the
worm's death frames at steps 70…142 now differ from the old build only
at 70 and 82, over its whole body box (x 111..129 y 320..340), and are
byte-identical from 94 on. Tests: `the_pickaxe_climb_goes_on_while_the_
rhino_takes_its_bite` now asserts no blink on any row and no second bite
reaching him, `the_stick_gesture_at_a_boulder_answers_a_blow_like_the_
pickaxe` and `a_tool_held_out_at_nothing_is_hit_like_anything_else` are
new, `a_worm_takes_two_blow_and_then_its_own_death` pins the death art
shown whole with its window still running.

THE FISH LEAP A BIT HIGHER (the user, 2026-12-01: "fishes should jumb
bit higher"). A swimmer's leap lives entirely in its packed frames: the
cook bakes each frame's surface ring (`water_line`), the game pins that
row to the placed spot (`water_track`, `swimmer_sprite`), and the fish's
height above the water is whatever the frame drew above it — 94 px for
the first fish's apex, 83 for the second's. So the height the player
asked for is taken as a stretch of that rise and nothing else:
`SWIMMER_LEAP_STRETCH` = 0.25, applied in `swimmer_sprite` as a lift of
`ring × 0.25` above the pin. A stretch of the frame's own rise is a
stretch of the leap: the frames that hold the fish at the surface
(`ring` 9, most of the loop) move 2 px and read unchanged, the apex
frames rise 23 and 21 more, and the arc keeps its authored curve,
phases and row clock. Nothing else moves — the fish's body stays exactly
where its placement and its own `F`/`T`/`G` numbers put it, the bite is
the same contact it was. Measured at the lake in a `--world-view` still,
where image px are world px: the top green pixel of the fish at step 440
moves y 595 → 574, at 400 and 480 620 → 605, and at 240, 280, 320 — the
loop holding the fish at the surface — 680 on both builds. The
green-pixel count is identical at every step (55, 74, 33), which is what
says no new art was drawn, only the same frames higher.
`the_fish_leap_is_stretched_and_the_frames_at_the_surface_are_not` reads
the level's own two swimmer sheets and pins both ends of that rule:
nothing at the surface, a fifth of the rise at the top.

THE FISH'S OWN SPLASH STAYS ON THE WATER (the user, 2026-12-01, on that
first version: "after change with fish high water discharge point is
above water"). Lifting the whole frame lifted the surface it paints: the
`water_line` row is not a registration mark, it is the row of art where
the artist painted the bright-teal ellipse at the pond surface — the same
pixels the cook reads to FIND the row. So a swimmer frame is now split
there (`swimmer_parts`): its rows above the ring are the fish and they
are lifted with the leap, its ring row and everything painted below it
stay exactly where the placement pinned them. A ring is inside its own
frame's rows exactly when that frame paints a surface, so the ring-less
dive frames — whose virtual ring from `water_track` stands past their
foot — have nothing to leave behind and draw as one piece, exactly as
before, lifted by the rise that ring stands at: one row of one frame is
never drawn twice or lost, which the level test now checks over both of
the level's sheets frame by frame. Measured over the drained lake at the
same steps as the entry above: the fish's green body still rises (top y
595 → 574 at step 440, 620 → 605 at 400, 669 → 666 at 520) while its
teal ellipse does not move at all — 40 px at y 680..685 at step 400 and
40 at y 680..686 at step 520, identical on both builds. Before this
correction that same ellipse read y 665..670 at step 400: the fish's
water floating 15 px above the pond. That is the whole of what the player
saw. Test:
`the_fish_s_own_splash_stays_at_the_water_while_its_body_rises`.

THE FRAME AROUND THE GAME — BOOT SCREENS, THE MENU, AND WHAT THE ENDS
HAND BACK (docs/archive/REFACTOR-PLAN.md P5, 2026-12-01). A launch that
starts the GAME itself — no level named, no scenario measured, no picture
asked for — now opens with the frame instead of a level. (As shipped, the
whole chain is documented once:
[docs/architecture.md § Game flow](docs/architecture.md#game-flow-boot-chain-title-card-menu-level-switch).)
First the
three screens the v0.2 naming has always had: LOGO.IS, INTRO_P.IS,
PRAWA.IS, in that order. They belong to the GAME and not to a level,
so the cook never carried them: they stay raw in `data/` and ride the
same pinned `.IS` reader and the same audio-block clock the level
films do (`menu::chain`, `ll_format::is`, `FilmPlayer`); any NEW key
takes the standing screen down — the skip law of every authored cut,
the title card's exactly, with no seen-first beat because these open
the game rather than follow a fight — and an empty chain opens on the
menu directly. Then the MENU: its rows are exactly the level catalog
(`levels.ron`) — implemented means listed, no level the menu can name
that cannot be played, none it can hide that can — and each level
presents itself by its OWN title card, the same self-contained
picture that stands in front of the level, bracketed by a thin frame
at a one-second beat; there is no letter sheet in the authored art, so
the menu invents no text. The keys are the shipped map read by the
state: the move keys move the cursor (wrapping the list), the jump
key — Space, its only shipped binding — starts, Escape quits.
Starting a level IS the level switch P3 pinned as two calls:
`World::load` through the standing window, and the level opens the
way the game opens one — its own card, its tune with the card down.
And the two ends hand back now: at the count's zero the LAST
deflation does not start another life — MAIN MENU takes him (this
engine's first answer to the original's game-over exit; a measured
run frames nothing and keeps the old honest half, the count simply
stopping, so every pinned scenario and golden stays byte-for-byte the
picture it was); and a level whose ending has been seen asks the
registry for the entry after the running bundle — where none is
listed, the menu takes the run. Tests: `the_cursor_stays_on_the_list_
and_wraps`, `the_boot_chain_is_the_named_screens_that_exist`,
`the_menu_rows_are_exactly_the_registered_levels`,
`a_menu_confirmation_starts_a_playing_level`,
`the_last_deflation_hands_the_window_to_the_main_menu`,
`a_finished_level_with_no_next_returns_to_the_menu`,
`the_next_level_is_the_catalogs_order`; at the process boundary, in a
real window: `a_bare_launch_opens_on_the_menu` (LOGO first, no menu
before the chain is down), `a_launch_without_boot_screens_opens_on_
the_menu`, `the_last_life_brings_up_the_main_menu` (one life, placed
below the level's line: the deflation ends on the menu).

Accept: from process start, through intro/menu, into a
level, with sound.

The shape the user set for the chain on 2026-11-30, when the
one-level build ends by the SEP flight: losing ALL lives brings up
the MAIN MENU; finishing a level — after its SEP departure animation
plays out — starts the NEXT level (ZARIA.02 for this one). Skipped
until the menu and ZARIA.02 exist; until then the window lets go.
2026-12-01: the menu half of that sentence now stands — both ends
above answer it as written. ZARIA.02 is still not registered, so a
finished level returns to the menu today, which is what "starts the
NEXT level" means when the registry lists no next.

## v0.3 … v0.9 — the remaining 11 levels, grouped by world

Verified against the archive and the era's sources: the game has
**12 levels** (Wikipedia/GOG say 12; `ll-cook dump data/ETAPY`
holds exactly 12 level records + `JUNCTION` (the hub between
levels — game code logs "Lew zszedl w Junction...") + `CHEATS`
(cheat codes — neither is a level).

The authored `.NN` suffixes read as stage numbers 01–12 with the
un-numbered continuations filling the gaps (`ENA2`→04,
`KADMAR2`→08); exact placement of `RAN.01`, `KARA.07`, `MKARA.07`
gets confirmed against the game's level table when the JUNCTION
hub is implemented. Roadmap grouping by world:

| tag  | levels                                      |
|------|---------------------------------------------|
| v0.3 | ZARIA.02 + RAN.01 (ZARIA art shared w/ 0.1) |
| v0.4 | ENA.03 + ENA2                               |
| v0.5 | LONA.05                                     |
| v0.6 | SADES.06                                    |
| v0.7 | KADMAR.07 + KADMAR2                         |
| v0.8 | KARA.07 + MKARA.07                          |
| v0.9 | TUNGA.11 + TUNGA2.12 — the last level       |

Accept per level: cook clean (no unknown-record fallbacks), a
`--script` route through it, window-verified feel.

## v1.0 — full end to end

The whole game wired and played through: all twelve levels and
the JUNCTION hub sequenced start → finish with the v0.2 frame,
end/credits as authored. Accept: one uninterrupted playthrough,
menu to credits, window-verified.

## v1.x — improvements (post-faithful)

Only after the faithful reconstruction is complete: gamepad
support, key rebinding UI, options (volume/zoom), performance
work, QoL the original never had. These must not change authored
behaviour — they get their own minor versions.
