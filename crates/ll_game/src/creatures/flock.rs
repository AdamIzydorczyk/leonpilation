//! Sky flock streaming, eagle swoop passes, and deterministic RNG streams.

use crate::creatures::{Creature, EAGLE_CORNER_INSET, FLOCK_ENTRY_CLEAR_PX, Phase};
use crate::tunables::Tunables;

/// One placement of the stream draws BOTH numbers the next pass needs:
/// the wait it sits out and the line it will fly, from the same seeded
/// stream — every bird, every pass, no shared rhythm in either (the
/// user's ninth word on this sky, 2026-12-07: "density appeard birds
/// should be higher, should be slower, and apperas over a larger area").
/// Setting `foot_line` here is lawful and only here: a flying shape's
/// walk holds the height it is given (the `G=20,0` it states is
/// sideways), so a drawn line is flown and never jumped mid-pass.
pub(super) fn draw_the_next_pass(creature: &mut Creature, props: &Tunables, draw: &mut FlockDraw) {
    // A CORRIDOR SAWFISH DRAWS ITS PASS ON THE WATER'S OWN NUMBERS
    // (the owner's ruling of 2026-12-15, docs/JOURNAL.md: the corridor's
    // sawfish appear randomly and go fast from one edge of the screen to
    // the other). The gap it sits
    // out is drawn like the flock's and the storm's — between the first
    // number and the sum of the two — and its line is the lane it was
    // seated on: the air's line draw (`band_for_line`, the flock's
    // framed sky) asks heights of a world the fish does not swim in,
    // and the seating already spread the lanes across the corridor's
    // whole water column.
    if creature.corridor_patrol {
        creature.flock_wait = props.corridor_sawfish_gap_s + draw.unit() * props.corridor_sawfish_gap_rand_s;
        creature.flock_line = creature.spawn.1;
        creature.foot_line = creature.flock_line;
        return;
    }
    creature.flock_wait = props.flock_return_seconds + draw.unit() * props.flock_return_rand_seconds;
    // THE AIR A PASS DRAWS ITS LINE IN IS THE LEVEL'S WHOLE FRAMED AIR,
    // AND THE LINE THE RECORD DREW IS WHERE THE SHAPE BENDS, NOT WHERE
    // THE FLOOR IS: the frame's edges are the world's own with the
    // twentieth word's bird-free band measured in from both of them
    // (`Creature::band_for_line`), and the draw reaches no further above
    // the member's own line than the ninth word's `flock_line_spread` —
    // at RAN.01 that bound never binds, because the air this level leaves
    // above its birds' own line is 166 px, inside it. (The ninth word's
    // area, 2026-12-07, was read as centred on that line and reached
    // 150 px below it; the word of 2026-12-10 first refused the lower
    // half — "birds shouldnt spawn on the bottom of level, and should
    // spawn at the top… less amount of them on the bottom" — and the same
    // user's next word, with the level's own picture marked up, asked the
    // top of it back: "currently on top of level still birds not appears",
    // its marked major zone running from the top edge of the view to the
    // middle of the level and its marked minor zone from there down to
    // the bird-free band at the bottom. §`FLOCK_LINE_SPREAD` carries all
    // three readings and the numbers each left behind.)
    let (air_top, air_floor) = creature.band_for_line(props.flock_edge_buffer_px);
    // A bird with no framed world has no floor but the one its own record
    // states: its line. (`band_for_line` answers an open frame for a
    // creature no level loaded with a `world_size`; the record's line is
    // then the only number under it, and nothing is invented.)
    let air_floor = if air_floor == f32::MAX { creature.spawn.1 } else { air_floor };
    let top = (creature.spawn.1 - props.flock_line_spread).max(air_top);
    // AND THE LOW AIR IS ASKED TWICE FOR THE HIGHER LINE: the line is
    // drawn from two numbers of the stream and keeps the higher of the
    // two. Over this frame that is the whole of the shape the word
    // marked, with no number added for either. The share of the two zones
    // follows from the frame, not from a weight: at these records the
    // band a line is drawn over is 296 px tall and the member's own line
    // stands 166 px below its top, so the air below that line is the
    // (130/296)² ≈ 19% tail of the min-of-two draw and the air above it
    // the rest — and the pictures agree: of the flock's on-view bodies on
    // the accepted `ran-01-sky` keys, counted with a temporary census line
    // on 2026-12-10, 83% stand at or above the line the members' records
    // place them at and 17% below it, 2% of them in the ground band under
    // y=300. §THE FLOCK'S AIR IS THE AIR, NOT THE GROUND carries the
    // reading. What the earlier word asked — the shape, not the count —
    // is what still decides the distribution; the count and the waits stay
    // the tenth word's. A level whose framed air leaves no room above the
    // record's line flies that line's edge, as the centred draw did.
    creature.flock_line = if air_floor > top { top + (air_floor - top) * draw.unit().min(draw.unit()) } else { top };
    creature.foot_line = creature.flock_line;
}

/// What the eagle's pass is DRAWN at: the wait it sits out and the
/// corner of THIS picture it comes in from — the BOTTOM-right one,
/// always. CITED, NOT DROPPED: the tenth-word sitting had it "attack
/// from right corner both down and up" (2026-12-07) and this engine
/// drew the corner per-pass; the twenty-fifth word settled it
/// (2026-12-08, its own sheets pasted: "eagle always starts from the
/// bottom of screen"). The corner is where the pass STARTS, inside the
/// frame on purpose — the hunt is to be seen from its first frame —
/// but the wait is parked OUT of the picture's right edge, and the
/// bird APPEARS at its corner only when the wait runs out (the
/// twenty-second word: "its appears for moment animation is executed
/// in place" was the wait parked visibly AT the corner). The line it
/// flies UP is aimed ONCE: at the balloon's line AS IT STOOD the frame the
/// bird appeared at its corner — `Creature::eagle_target_line`, taken by the
/// walk on that frame and held to it for the rest of the pass (the user,
/// 2026-12-08: "eagle/orzel should targeting lion when appears on screen and
/// not following him whole time"). CITED, NOT DROPPED: "should attack at an
/// angle and then fly horizontally to the left", the same tenth-word
/// sentence, stands unchanged as the shape itself; what moved is WHEN the
/// line is read.
///
/// AND THE PICTURE IS THE TWO PHASES THE RECORD'S OWN SHEETS NAME
/// (the twenty-fifth word, with `gptak_ra_orzel2` and
/// `gptak_ra_orzel1` pasted: "The animation should have two phases:
/// first, a flight at an angle, then a straight flight"). The cook
/// baked `A_RUN` onto `gptak_ra_orzel2` — the ANGLED-flight sheet —
/// and `A_RUN1` onto `gptak_ra_orzel1` frames 0..3 — the straight
/// flight. So the diagonal phase flies in `A_RUN` and the walk turns
/// the bird to its `A_RUN1` at the level-off. CITED, NOT DROPPED:
/// the twenty-first word's "`A_ATAK` is the dive" coupling and the
/// twenty-third's slope rule — both built on reading `gptak_ra_orzel1`
/// cells 4…9 (beak-DOWN) as the whole of the orzel's tilted art; the
/// user's sheets show the angled flight is a whole sheet of its own,
/// `orzel2`, the record's `A_RUN`. With the hunt always starting BELOW
/// the balloon's line, no slope runs down, and `A_ATAK` draws on no
/// part of the pass.
pub(super) fn draw_the_eagles_pass(
    creature: &mut Creature,
    view: (f32, f32, f32, f32),
    props: &Tunables,
    draw: &mut FlockDraw,
) {
    let (_, _, _, bottom) = view;
    creature.flock_wait = props.flock_return_seconds + draw.unit() * props.flock_return_rand_seconds;
    let (band_low, band_high) = creature.band_for_line(props.flock_edge_buffer_px);
    creature.flock_line = (bottom - EAGLE_CORNER_INSET).clamp(band_low, band_high);
    creature.foot_line = creature.flock_line;
    creature.eagle_levelled = false;
    creature.eagle_target_line = None;
}

/// One bird of the flock, one frame of the stream: its sky re-pointed
/// at this view, its next pass drawn if it left the picture, a waiting
/// bird held out of sight at whichever edge that sky still reaches, a
/// beaten one wound back in. Every law it applies belongs to
/// `keep_the_flock_in_the_view`, the function that calls it.
pub(super) fn stream_one_flock_bird(
    creature: &mut Creature,
    view: (f32, f32, f32, f32),
    world_width: f32,
    dt: f32,
    props: &Tunables,
    draw: &mut FlockDraw,
    entry_clear: bool,
) {
    if creature.is_perched_on_stone() || !creature.crosses_the_screen() || !creature.in_the_picture(view.0) {
        return;
    }
    let (left, right, _, _) = view;
    // The bird's own body, plus the margin that keeps it clear of the
    // picture's edge at both ends of its passage.
    let body = 2.0 * creature.half_width + 8.0;
    // THE SKY'S BIRD FLYS THE VIEW WITHIN ITS RECORD'S STRIP; THE
    // SCHOOL'S FISH FLYS THE VIEW OUTRIGHT. The strip of a corridor
    // school says WHERE its school is — the water its lane blocks make
    // (`level_build::seed_corridor_sawfish`) — and the gate below asks
    // that of the view. It does not shorten the run: the owner's word of
    // 2026-12-16 asked these fish at the middle of that corridor, and a
    // run that stopped at its strip's west edge while that edge stood
    // inside the picture was the walking statue of the word of
    // 2026-12-10 — one edge of the screen to the other is the picture
    // the word of 2026-12-15 asked for.
    let owns_this_view = if creature.corridor_patrol {
        creature.fly_the_picture(left - body, (right + body).min(world_width));
        true
    } else {
        creature.fly_between(left - body, (right + body).min(world_width))
    };
    if !owns_this_view {
        // None of this bird's authored strip is in this view: its
        // record keeps it, and the stream has no bird to place.
        return;
    }
    let (west_end, east_end) = creature.bounds;
    // WHERE a waiting bird sits out the draw — east, or west when the
    // strip ends inside this view and there is no invisible way in: the
    // law is at the stream's own doc, and `enters_east` is the whole
    // test for it.
    let enters_east = east_end - creature.half_width >= right;
    // THE PASS WALKS OUT OF THE PICTURE INSIDE ITS OWN SKY, OR IS NOT
    // DRAWN. `enters_east` above already asks this of the east end — where
    // the strip ends inside this view there is no invisible way IN. This is
    // the same question at the west end, which is the end every pass of
    // this flock walks out to: where the strip's WEST end stands inside
    // the view, a bird would walk to a halt at the end of its own sky in
    // front of the player and be snatched back by the stream — the stop-
    // and-go, standing-on-the-ground bird of the word of 2026-12-10
    // ("sometimes that bird is stucked on plane 1 texture"); and the same
    // corner of one stage's sky painted into the stage before it — that
    // word's other half ("that eagle should appears on last stage of level
    // (after level scrolling back after boss fight and erupting volcano
    // segment checkpoint)") is the RECORD's, which starts this eastern sky
    // at x=16 200, past the band's east crown at 16 100 where the level's
    // own drive resumes: what was broken was only that a view standing
    // short of the strip streamed its birds through anyway, measured on the
    // shipped level at the band's held view: the orzel was placed at the
    // picture's corner 16 438, walked west against its own west end at
    // 16 200 — 238 px of hunt, over the volcano stage, and stopped there
    // visibly. So NO pass — a hunt included — is drawn, and none re-arms,
    // unless the whole picture stands inside this bird's authored sky: its
    // west end at or west of `left − body`, the very line this function
    // parks every off-picture bird behind. No new number.
    // THE CORRIDOR'S SCHOOL IS ASKED AT THE PICTURE'S OWN EDGE, not a
    // body further west. Its strip begins at its first lane block, so a
    // body-width of margin in front of that gate held the whole school
    // out while the lion swam the corridor's first thousand pixels —
    // measured on the accepted `ena-03-gaps` line the same day the word
    // of 2026-12-16 arrived: 34 s of that route, from the wall at the
    // corridor's west end to its own middle, with never one of them on
    // the picture. The margin keeps a bird from stopping visibly at its
    // sky's west end; this school stops at no west end at all now — its
    // run is the picture — so nothing is left to stall and nothing is
    // drawn that the corridor does not own.
    let sky_west_line = if creature.corridor_patrol { left } else { left - body };
    let skies_the_picture = water_holds_the_picture(creature, sky_west_line, (right + body).min(world_width));
    if !skies_the_picture {
        // A view standing west of this bird's authored sky streams none
        // of it — and it may hold none of it in the picture either. The
        // refusal above only stopped the STREAM from placing the bird;
        // the walk clamps a bird to its strip, so the refused bird
        // stood AT its sky's west end, inside the view, walking in
        // place — measured on the shipped level at the last stage's
        // resume, all five eastern birds stood at x=16 200 for 2.2 s
        // while the drive reached its sky: the same statue of the
        // word of 2026-12-10 ("sometimes that bird is stucked…"), at
        // the sky's other end, named again the same day ("birds still
        // can stuck, especialy in last stage"). So a bird this gate
        // refuses is held at the stream's own park line — `left −
        // body`, one body clear of the picture's west edge, exactly
        // where every waiting bird of this function already stands —
        // for as long as this view sits outside its sky, and drawn
        // into its flow at the entry line the frame the gate opens.
        // A SCHOOL THAT OPENS EAST OF THIS VIEW — a corridor school,
        // the corridor sawfish (the owner's follow-up of 2026-12-15,
        // docs/JOURNAL.md) — parks at its own far edge instead, out of
        // the picture's EAST side: held at the west line it would
        // swim the opening pools the level uses to teach, and its
        // school comes when the lion reaches its water, never into
        // his first pools. The hold is absolute — the strip's far
        // wall, not this view's edge — so a view carried east by the
        // lion meeting the corridor finds no dead water: the school
        // already stands in it, and the flow draws its passes the
        // frame its sky covers the picture. Measured again on 2026-12-16
        // for the ask of that day: the school reaches the corridor's own
        // middle as soon as the gate above opens, and this hold is what
        // keeps a body out of the picture while the lion works the wall
        // at its mouth — a sawfish stood a body beyond the picture there
        // eats his bolts unseen, which is what the wall's own anchor
        // said when it was tried.
        // CITED, NOT DROPPED: the 2026-12-07 strip law is untouched —
        // no PASS of the bird leaves the record's strip; what stands
        // outside it is a parked body no view sees, and the walk's
        // clamp keeps it at the park line, not back at the strip's
        // edge, because the walk was given the picture's lines
        // (bounds), which is what every wait branch of this stream
        // already asks.
        let opens_east = creature.authored_bounds.is_some_and(|(from, _)| from > sky_west_line);
        let (park, park_bounds) = match creature.authored_bounds {
            Some(strip @ (_, to)) if opens_east => (to, strip),
            _ => (left - body, (left - body, right + body)),
        };
        creature.bounds = park_bounds;
        let off_side = if opens_east { creature.centre < park } else { creature.centre > park };
        if off_side {
            creature.centre = park;
            creature.speed_across = 0.0;
        }
        return;
    }
    // The very first time the flow sees this bird, treat it as out of
    // the picture even if its authored post happens to sit inside this
    // view — the level parked all five at (200,200), and no bird of
    // the stream is ever SHOWN at its post (the user, 2026-12-07:
    // "randomly appears from right edge of screen", not sits there).
    if creature.unstreamed || creature.centre <= west_end || creature.centre > east_end {
        // Out of the picture at one of its edges — the bird crossed
        // to the left, or the view moved past it, or it is being
        // placed for the first time. Its NEXT PASS is drawn here,
        // once: the wait it sits out and the line it will fly (the
        // ninth word, 2026-12-07: "density appeard birds should be
        // higher, should be slower, and apperas over a larger area"
        // — the wait and the speed carry its first two; this draws
        // its third). (This replaces both of the old flow's re-arm
        // rules: the beat said the next pass was immediate, at a
        // fixed one-screen-per-member line, at one shared height.)
        // The eagle draws a different pass: a corner and a diagonal
        // instead of a level line (the tenth word, same day).
        if creature.flock_wait <= 0.0 {
            if !entry_clear {
                // The entry is not clear — a bird of this strip is within
                // their bodies and a clear of air of this edge (`FLOCK_ENTRY_-
                // CLEAR_PX`, the twentieth word: "also birds shouldnt over-
                // lap"). The pass is not drawn YET. The bird already stands
                // off the picture at its own edge (that is what put it here),
                // and one shared speed (`FLOCK_BIRD_SPEED`) then holds the
                // gap for the whole passage once it does draw.
            } else if creature.eagle_hunt {
                draw_the_eagles_pass(creature, view, props, draw);
            } else {
                draw_the_next_pass(creature, props, draw);
            }
        }
        creature.unstreamed = false;
    }
    // ONE OF THE SCHOOL AT A TIME (the owner's ask of 2026-12-16,
    // docs/JOURNAL.md: the corridor's school crosses the picture one
    // animal at a time). Measured on the accepted corridor line that
    // same day, seven of the eight stood on one picture at once: members
    // re-arming behind the view inside a gap shorter than the crossing
    // itself is a shoal, not a hazard. A member whose gap has run out
    // while another of its school holds the picture sits out ANOTHER gap
    // drawn from the same stream — the wait branch below keeps it off the
    // picture through it — and the school runs its next member when the
    // picture is its own again. A member already standing in the picture
    // is on its run and finishes it — this holds the ones waiting at the
    // entry line, never the one that is crossing.
    // The sky's birds are asked the twentieth word's entry line and
    // nothing else.
    if creature.corridor_patrol
        && !entry_clear
        && creature.flock_wait <= 0.0
        && !creature.stands_in_the_view(left, right)
    {
        draw_the_next_pass(creature, props, draw);
    }
    if creature.flock_wait > 0.0 {
        creature.flock_wait -= dt;
        let park = if enters_east { east_end } else { west_end };
        creature.centre = park;
        creature.foot_line = creature.flock_line;
        if creature.eagle_hunt {
            // The eagle waits OUT of the picture — as invisibly as every
            // other bird of the stream (the eighth word's law: never a
            // bird standing visibly in its sky), which means on the
            // invisible side: east of the right edge while its strip
            // reaches past it, and its strip's WEST end when the strip
            // ends inside this view — exactly what the shared `park`
            // above chooses. Its corner is where its PASS starts, not
            // where it waits — a bird standing AT the corner while it
            // waits, and cycling its dive pose there, is the “appears
            // for a moment, animation is executed in place” of the
            // user's twenty-second word (2026-12-08). It used to park
            // at the right edge unconditionally, and the walk's clamp
            // held the over-flow there: at a strip's last hundred
            // pixels the clamp dragged the waiting bird back to the
            // strip's east end and kept it INSIDE the picture, standing
            // and flapping — measured on the shipped level at the band's
            // final stretch, 186 frames frozen at x≈28 595 with the view
            // at (28 000,28 640): the “stuck on plane 1 texture” of the
            // user's word of 2026-12-10. Parked on the
            // invisible side instead, the hunt after the wait still
            // starts at the corner — the corner needs no strip of its
            // own, since the sky gate above says any view that draws a
            // hunt already stands wholly inside one.
            creature.centre = if enters_east { (right + body).min(east_end - creature.half_width) } else { west_end };
            if creature.flock_wait <= 0.0 {
                // The wait is spent: the hunt APPEARS AT its corner —
                // its first frame inside the picture, at the picture's
                // BOTTOM edge, which is where the twenty-fifth word
                // starts every hunt ("eagle always starts from the
                // bottom of screen"). Nothing is asked here but the
                // swoop: the two art phases — the angled `A_RUN` of
                // the diagonal, the straight `A_RUN1` of the level —
                // are the walk's to wear, and the walk is the one
                // that knows where the line runs.
                // …and the corner stands inside the bird's own sky: at a
                // view whose right edge has passed the strip's east end,
                // the corner IS that end — entered east of it, the walk's
                // clamp would hold the hunt at the end and the stream
                // would read it as an exit and re-draw the wait, the
                // one-frame flash of the word of 2026-12-10. The sky
                // gate above says the view that arms this hunt stands
                // wholly inside the strip, so this line is never west
                // of the picture either.
                creature.centre = (right - EAGLE_CORNER_INSET).min(east_end - creature.half_width);
                creature.foot_line = creature.flock_line;
                creature.eagle_swooping = true;
                creature.eagle_levelled = false;
                creature.eagle_target_line = None;
                log::debug!(
                    "actor {} enters its hunt at the bottom corner; its walk \
                     flies the diagonal in its angled `A_RUN` and turns to \
                     its straight `A_RUN1` at the balloon's line",
                    creature.src_index,
                );
            }
        }
        // A bird flying in is already flying: it enters at the
        // stream's speed rather than accelerating from its rest. (The
        // record's `G=20,0` push stays its own — it is what holds
        // the speed, not what starts it.) A bird parked at the west
        // line is held there by its own bounds until the view gives
        // it an east it can enter. A corridor sawfish enters at its
        // own seating cap — `CORRIDOR_SAWFISH_SPEED_PX_S`, the fast
        // entry the owner asked for on 2026-12-15 — not at the flock's.
        creature.speed_across = if creature.corridor_patrol { -creature.cap } else { -props.flock_bird_speed };
    }
    if creature.dying_finished() {
        let park = if enters_east { east_end } else { west_end };
        creature.come_back_into_the_flock(park);
        // A beaten EAGLE comes back to its HUNT, not to an ordinary
        // line: the draw branch above picks the eagle's pass by kind,
        // and the re-arm must ask the same question — the twenty-second
        // word watched the difference (a re-armed orzel crossing level
        // at the balloon's height with no corner and no swoop is an
        // animation and a motion that do not belong together).
        if creature.eagle_hunt {
            draw_the_eagles_pass(creature, view, props, draw);
        } else {
            draw_the_next_pass(creature, props, draw);
        }
    }
}

/// THE WATER A SCHOOL MAY BE DRAWN IN, AND THE SKY A BIRD'S RECORD OWNS:
/// a member of the stream is asked only where its own records put its
/// ground. Its sky's west end must stand at or west of the line a pass is
/// asked at — the law of the refusal and the park below — and, for the
/// corridor's school, whose strip is the water its lane blocks make rather
/// than a box its passes are clipped at, its far wall must stand at or east
/// of the edge a pass would enter at. East of that wall the stream owns no
/// water, so no pass is drawn and none re-arms: the school is the
/// corridor's hazard and the water past its last lane block is the level's
/// ride (the owner's word of 2026-12-16, docs/JOURNAL.md; the seating that
/// gives the school its water is `level_build::seat_corridor_sawfish`).
/// CITED, NOT DROPPED: the tracked-school law of 2026-12-15 opened this
/// school as far as the level's own end, because a strip that stopped at
/// the last block left the stretch past it unstocked; the same owner's
/// next word named that far water something else. The tracked ask stands
/// whole inside the corridor — the school still comes for any body standing
/// in that water, from its first lane block to its last — and nothing here
/// shortens a run: a member that is already crossing finishes it, and only
/// the ones waiting at the entry line are held.
fn water_holds_the_picture(creature: &Creature, sky_west_line: f32, entry_line: f32) -> bool {
    let Some((from, to)) = creature.authored_bounds else {
        return true;
    };
    from <= sky_west_line && (!creature.corridor_patrol || to >= entry_line)
}

/// THE FLOCK IS AN OBSTACLE STREAM, NOT A ROW OF PLACEMENTS (the user,
/// 2026-12-07, at the level's end: "all birds stay in place, should be
/// as obstacles along the way randomly appears from right edge of screen
/// and fly to left edge"). A generator's bird flies the SCREEN, not the
/// level: it enters behind the view's right edge, crosses the picture at
/// `FLOCK_BIRD_SPEED`, and is gone past its left edge. There it stops
/// being a placement on the map and becomes the next draw of the stream:
/// its wait is drawn once (`FLOCK_RETURN_SECONDS` + a random span), it
/// sits out of sight behind the right edge until the wait runs out, and
/// it flies in from there. Every bird draws its own wait from the run's
/// own seeded stream (`FlockDraw`), which is what "randomly appears"
/// means here: five independent waits, so the birds come at no shared
/// rhythm — and a `--seed` run gets the same sky twice.
///
/// An earlier reading of the same law timed every bird to one fixed beat
/// — a screen per member, the first screen the view itself — and that is
/// what the eighth word refused: a beat that never changes is birds that
/// "stay in place" relative to the player, and the members' `T=5,5` cap
/// means a bird literally stays in place whenever the camera is not
/// carrying the meeting. The beat is now drawn, and the flight is a
/// flight (`FLOCK_BIRD_SPEED` cites that record).
///
/// RECORDS OVERIDDEN, cited and not dropped: `ptaki.des` writes a
/// `GEN_RAN` strip per member (`x_start=0 x_end=12250` for one,
/// `x_start=16200 x_end=28600` for another) and puts ALL FIVE members at
/// the same authored post, (200,200); what would separate them — the
/// group's `offset=`/`time_rand=`/`time_relax=` words — is read by nothing
/// downstream of the cook (the film reading §C2). THE STRIP'S ENDS STILL
/// OUTRANK THE VIEW (`Creature::authored_bounds`, the same day's "after
/// crown before stage with colorfoul lava birds should stop appears"): a
/// bird whose authored strip does not meet this view is not in this part
/// of the level, and the stream has no bird to place. Its `G=20,0` push,
/// its `damage=20` and its states stay the record's; its height is drawn
/// too, in the level's whole framed air — the world's own top and floor
/// with the bird-free band measured in from both — and no further above
/// the line its record placed it at than `FLOCK_LINE_SPREAD`: the ninth
/// word, "apperas over a larger area" (2026-12-07); that area's lower
/// half refused by the user on 2026-12-10 ("birds shouldnt spawn on the
/// bottom of level, and should spawn at the top… not to dense to cannot
/// avoid them"), and its top asked back by the same user's next word of
/// that day ("currently on top of level still birds not appears"), which
/// marked the level's own picture into a major zone reaching the top edge
/// and a minor one below the birds' own line. The draw's SHAPE is what
/// separates the two zones. §`FLOCK_LINE_SPREAD` carries the readings and
/// the numbers measured between them.
///
/// HOW MANY BIRDS THE STREAM RUNS is the tenth word's number, not the
/// placement list's (`FLOCK_STREAM_SIZE`, 2026-12-07: "density still is
/// to low, avarage should be visible 3+- birds on screen at once"):
/// `level_build::actors` reads the flock's membership and shares that
/// many birds a strip over ALL the flock's models (the twentieth word —
/// every model over every sky, citing the five-entry list it
/// supersedes). The members' records
/// — their art, states and `damage=` — are what the copies carry; the
/// count and the model-sharing over `GEN_RAN` are this engine's to
/// write.
///
/// ONE OF THEM IS THE EAGLE, and its pass is not a straight line. The
/// member `ptaki.des` gave `orzel.mov` enters at a drawn corner of the
/// picture — top-right or bottom-right, drawn like the wait — flies the
/// diagonal down (or up) to the balloon's line, strikes there, and
/// leaves level to the west: "this orzel should attack from right corner
/// both down and up, should attack at an angle and then fly horizontally
/// to the left" (2026-12-07). The flow draws the corner and the entry;
/// `walk_the_authored_path` walks the shape.
///
/// THE LEVEL'S OWN BIRD IS NOT IN THIS FLOW at all. It has no strip, so
/// the stream has no sky to re-point for it; the tenth word's correction
/// sits it on its stone in the middle of the level's volcanoes
/// (`Creature::sit_his_stone`), where it waits like the still sentry the
/// walk already knows. That replaces this sitting's sixth word, which
/// flew it the arena past the level's end line.
///
/// A beaten bird comes back through the stream too. `combat::answer_the_
/// levels_endings` leaves the sky's birds in the level, and when its
/// `A_DEAD` rows have run this function winds it back to its fly state —
/// and draws it a wait and a line like any other pass, so a beaten bird
/// is not instantly replaced in front of the balloon, at the height it
/// died at. The word `GEN_RAN` is a generator's word: five individuals
/// spent in one pass is what a placement list would read as, not that.
///
/// A WAITING BIRD PARKS OUT OF THE PICTURE, AT WHICHEVER EDGE ITS SKY
/// STILL REACHES. Behind the view's right edge when its sky reaches
/// past that edge — wholly clear of it, never half in the picture.
/// When the authored strip (or the level's own edge) ENDS inside this
/// view, this flock has no invisible way in here, and the stream parks
/// its birds off the LEFT edge instead, out of the picture, waiting for
/// a view they can enter — never a bird sitting visibly at the end of
/// its own strip, which is the very picture of "birds stay in place"
/// the user's eighth word refused (measured at the RAN.01 arena, where
/// the east flock's strip ends at x=28 600, 280 px short of the
/// level's edge: before this rule five birds parked visibly at 28 598
/// and the lion walked into a row of standing birds).
pub(crate) fn keep_the_flock_in_the_view(
    creatures: &mut [Creature],
    view: (f32, f32, f32, f32),
    world_width: f32,
    dt: f32,
    props: &Tunables,
    draw: &mut FlockDraw,
) {
    let (left, right, top, bottom) = view;
    if right - left <= 0.0 {
        return;
    }
    // Which entries are clear, asked BEFORE anyone moves: a bird may not
    // fly in closer to one already on the wing than their bodies plus a
    // clear of air (`FLOCK_ENTRY_CLEAR_PX`, 2026-12-08: "also birds
    // shouldnt overlap"). Reading the positions first, then placing, is
    // also what keeps the ask order-free — every bird answers the same
    // picture regardless of where it sits in the list.
    let entries: Vec<Option<(f32, bool)>> =
        creatures.iter().map(|bird| strip_and_entry(bird, left, right, world_width)).collect();
    let clear: Vec<bool> = entries
        .iter()
        .enumerate()
        .map(|(me, entry)| match entry {
            None => true,
            Some((at, _)) => entry_is_clear(creatures, me, *at),
        })
        .collect();
    for (index, creature) in creatures.iter_mut().enumerate() {
        stream_one_flock_bird(creature, (left, right, top, bottom), world_width, dt, props, draw, clear[index]);
    }
}

/// Whether this member may hold a pass of its own at this frame.
///
/// THE SKY'S BIRD ASKS ITS ENTRY LINE: no member of the same strip may
/// stand within their bodies and a clear of air of the edge it would
/// enter at (`FLOCK_ENTRY_CLEAR_PX`, the twentieth word: "also birds
/// shouldnt overlap").
///
/// THE CORRIDOR'S SCHOOL ASKS ITS RUN: one member of it crosses the
/// picture at a time (the owner's ask of 2026-12-16, docs/JOURNAL.md). A
/// member of the school standing west of the entry line it would enter
/// at is on its run — in the picture or on its way in — and every other
/// member sits its gap out behind that run; members whose gap ran out at the same frame queue behind the earlier
/// seat, which is the order these positions are read in. A member still
/// sitting a gap out at that line answers nothing, which is what keeps a
/// school with one runner on it from blocking itself.
fn entry_is_clear(creatures: &[Creature], me: usize, at: f32) -> bool {
    let mine = &creatures[me];
    creatures.iter().enumerate().all(|(index, other)| {
        if index == me
            || !other.crosses_the_screen()
            || other.unstreamed
            || other.flock_wait > 0.0
            || other.phase() != Phase::Alive
            || other.authored_bounds != mine.authored_bounds
        {
            return true;
        }
        if mine.corridor_patrol {
            return other.centre >= at && index > me;
        }
        (at - other.centre).abs() >= other.half_width + mine.half_width + FLOCK_ENTRY_CLEAR_PX
    })
}

/// The sky THIS bird's stream covers at THIS view and the edge it would
/// enter at — `Creature::fly_between` and the stream's own `enters_east`
/// ask, answered without touching the animal, so the entry-clear law can
/// read every bird's position before any of them moves. `None` is the
/// view owning no part of this bird's strip, or an animal that is not
/// one of the stream's birds.
fn strip_and_entry(bird: &Creature, left: f32, right: f32, world_width: f32) -> Option<(f32, bool)> {
    if bird.is_perched_on_stone() || !bird.crosses_the_screen() || !bird.in_the_picture(left) {
        return None;
    }
    let body = 2.0 * bird.half_width + 8.0;
    let (mut west_end, mut east_end) = (left - body, (right + body).min(world_width));
    if let Some((from, to)) = bird.authored_bounds.filter(|s| s.1 > s.0) {
        west_end = west_end.max(from);
        east_end = east_end.min(to);
        if east_end <= west_end {
            return None;
        }
    }
    let enters_east = east_end - bird.half_width >= right;
    Some((if enters_east { east_end } else { west_end }, enters_east))
}

/// THE FLOCK'S OWN CHANCE — the same xorshift64 stream as
/// `powerups::Draw`, seeded the same way: `--seed` fixes it, a windowed
/// run takes the clock. A bird's wait is a draw, so a scripted run gets
/// the same birds in the same order and every acceptance anchor replays,
/// while a played run gets a sky that is not the same flight twice
/// (the user, 2026-12-07: "randomly appears").
#[derive(Clone, Debug)]
pub(crate) struct FlockDraw {
    state: u64,
}

impl FlockDraw {
    pub(crate) fn new(seed: Option<u64>) -> Self {
        Self {
            state: seed.unwrap_or_else(|| {
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map_or(0x2d65, |elapsed| elapsed.as_nanos() as u64)
            }) | 1,
        }
    }

    /// A number in [0,1), from the stream.
    fn unit(&mut self) -> f32 {
        self.state ^= self.state << 13;
        self.state ^= self.state >> 7;
        self.state ^= self.state << 17;
        ((self.state >> 40) as f32) / (1u64 << 24) as f32
    }
}

/// When one animal may call its running state's word again is its own draw
/// from this stream — the same xorshift64 as `FlockDraw` and `powerups::Draw`,
/// seeded the same way, but kept a stream of its own on purpose: reading the
/// call gaps out of `FlockDraw` would move every flock's passes and entry
/// waits whenever a bird happened to call. `combat::answer_the_animals_rows`
/// draws the gaps; the law and its numbers are
/// `docs/engine-conventions.md`, §AN ANIMAL'S OWN CALL IS ITS OWN VOICE.
#[derive(Clone, Debug)]
pub(crate) struct CallDraw {
    state: u64,
}

impl CallDraw {
    pub(crate) fn new(seed: Option<u64>) -> Self {
        let asked = seed.unwrap_or_else(|| {
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0x9e37, |elapsed| elapsed.as_nanos() as u64)
        });
        Self {
            // MIXED, where `FlockDraw` is bare. A bare xorshift64 seeded with a
            // small number starts by returning small numbers, and this stream's
            // draws are places in a recording, not just waits: measured with
            // `--seed 0` on 2026-12-10, three of one flock's four birds started
            // their call at frame 0 of the level's row, which is exactly the one
            // bird repeated four times the draw exists to prevent. SplitMix64's
            // golden-ratio step puts the seed in the middle of the state space
            // before the first draw. `FlockDraw` keeps its bare seeding: its
            // numbers are waits, and the acceptance anchors replay on them.
            state: asked.wrapping_add(0x9e37_79b9_7f4a_7c15) | 1,
        }
    }

    /// A number in [0,1), from the stream.
    pub(crate) fn unit(&mut self) -> f32 {
        self.state ^= self.state << 13;
        self.state ^= self.state >> 7;
        self.state ^= self.state << 17;
        ((self.state >> 40) as f32) / (1u64 << 24) as f32
    }
}
