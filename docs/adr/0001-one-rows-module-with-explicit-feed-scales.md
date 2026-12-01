# 0001. One `rows` module; feed scale as a parameter, not a caller law

- Status: accepted
- Date: 2026-12-01
- Deciders: the owner's deep-refactor brief (REFACTOR-PLAN §P2) with the implementing session

## Context

Five implementations of “how long do these rows take” exist in `ll_game`, with
three divisors and three rounding shapes:

1. `lion::Animator::row_seconds`/`cycle_seconds` — the lion’s rows at whatever
   clock its `Tempo` names; ÷4 through `Tempo::StateFeedFrom` and the constant
   `lion::ROW_MS_PER_S = 4.0`.
2. `main.rs::row_ticks`/`row_start_ticks`/`state_ticks` — row-ms → fixed-step
   ticks at the same ÷4 under a second name (`creatures::TIME_FEED_SCALE = 4.0`
   is that name’s home), spelled inline three times (init’s pry gesture,
   `throw_state_ticks`, the function itself). Rounds the summed ms once; the
   two inline copies round **each row** and sum the ticks.
3. `main.rs::row_clock_seconds`/`row_clock_ticks`/`row_start_clock_ticks` —
   the same sums at face value (feed 1.0), “the clock their ART plays at” —
   the Walkman’s sit and the level’s own stand are measured this way.
4. `creatures::anim_seconds`/`row_clock`/`ask_at` and `gadgets::state_seconds`
   — the object-side spans at ÷4, accumulating per-row ÷1000 or summing whole
   ms depending on the helper; `anim_seconds` adds a `FALLBACK_STATE_SECONDS`
   floor when a record writes no durations.
5. `entities::chisel_pass` — the same sum at a **third** scale,
   `KILOF_ROW_MS_SCALE = 3.0`, with its stated reason: the ÷4 reads as a
   scramble and face value as a crawl; a third is what reads as pulling
   himself up hand over hand.

The loop law — which rows a looping state repeats — exists in three places
too: the cook records what the authored `GOTO`/`GOTO_REL` names, `main::
loop_rows` turns that into a **closed window** (`[from, jump-row+1)` — the
Walkman law: the reverse pass back to the bag must not come round every
cycle, README journal 2026-11-30, test `the_walkman_wait_cycles_only_the_
rows_its_own_jump_asks`), while `creatures::advance_playback` hand-rolls the
**old span law** — the cycle runs to the END of the list, because the
authored trailing rest rows `0,4400` ARE the pause between cycles (README
“Engine conventions”; test `a_dying_body_repeats_the_rows_its_own_death_
asks_for`). ROADMAP.md leaves this difference explicitly open: “the same
words … are still read as spans rather than cycles — the open half of that
law.”

REFACTOR-PLAN P2 asks for one `rows` module where the feed scale becomes an
explicit parameter — and §4 of the plan requires an ADR before anything
touches the creatures’ span law, since README/ROADMAP entries are decisions,
not prose.

## Options considered

1. **One clock for everything**, including one cycle-window law. Rejected:
   both windows are observable behaviour, each pinned by a README decision and
   tests on its own side; choosing one changes the picture (the Walkman would
   hide the radio once a cycle, or a dying bird would stand and breathe while
   it falls). The plan does not authorise behaviour change here, and the
   ROADMAP calls the span/cycle half deliberately open.
2. **A facade over the current state**, constants left where they are.
   Rejected: two `4.0`s keep living under two names whose docs already
   describe different laws; the ÷4 is a documented tuning knob (“raise it to
   slow attacks/unrolls”), and a knob one must turn in two files is the
   two-owners bug class §3.2 of the plan exists to kill.
3. **One `rows` module owning every row-duration conversion and the
   loop/tempo vocabulary, with feed scale as an argument and one name per
   scale.** Chosen: it unifies the *arithmetic vocabulary* — which is
   duplicated — while keeping the *laws that genuinely differ* (span vs
   closed window, per-row vs sum rounding, the ÷3 pull, the creature
   fallback) visible and named at the call.

## Decision

- `crates/ll_game/src/rows.rs` is the only place that turns row durations
  into seconds or fixed-step ticks; `Tempo` — which rows play at which clock
  — lives there, not in `lion.rs`.
- The ÷4 scale is defined once as `rows::TIME_FEED_SCALE` (the name the
  README cites). `lion::ROW_MS_PER_S` and `creatures::TIME_FEED_SCALE` are
  removed; the derived unit `ROW_MS_IN_S` lives next to it, not in `present`.
- Every call names its scale: face-value art clocks pass `1.0` (the
  `row_clock_*` names stay and delegate), state-feed call sites pass
  `TIME_FEED_SCALE`, and `chisel_pass` passes its documented `3.0` through
  the same API instead of hiding a third divisor in a local formula.
- Both cycle-window laws stay, as two named functions: `loop_rows` (closed
  window) and `span_loop` (span to end of list). They are not accidental
  duplicates and stay unfused; fusing them later is a behaviour change
  needing its own ADR and a re-recorded golden anchor.
- Rounding stays per-law and named: `row_tick` (rounds each row) and
  `state_ticks`/`row_start_ticks` (round the summed ms once) remain distinct.
  The one folded exception: `anim_seconds`’s per-row-÷1000 accumulation
  becomes the exact sum-then-divide form — its consumers compare at ≥1e-3
  tolerance and the golden anchors show no picture change.
- `FALLBACK_STATE_SECONDS` stays on the creature side: what to do when a
  record says nothing about length is an animal law, not a row-maths law.

## Consequences

- Positive: one grep answers “where does row time live”; retuning the ÷4 is
  a one-line change; the two clock families can no longer drift apart on
  their number; the ÷3 and the 1× uses are stated as scales, not folklore.
- Accepted, not hidden: several functions still differ in float shape (which
  values are summed before dividing, where `.round()` sits). Tests pin both
  shapes to exact values; reproducing each exactly is cheaper and more
  honest than proving a ULP drift harmless.
- Moving `Tempo` out of `lion.rs` touches every module that names one —
  churn, but the lion is one consumer of that vocabulary, not its owner.
- Follow-ups: the P8 naming pass may rename the scale constants toward the
  docs’ words; any unification of the cycle-window laws is a future
  `feat`/`fix` with its own ADR.
