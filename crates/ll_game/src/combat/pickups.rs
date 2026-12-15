//! Level pickups, balloons, surprise boxes, crowns, and level-ending triggers.

use super::{FightState, boxes_hit};
use crate::creatures::{Creature, Phase};
use crate::entities::{Balloon, balloon_pop_seconds, box_pop_seconds, crown_twist_seconds, pop_signal_delays};
use crate::level_build::world_size;
use crate::lion::{Lion, PHYS_DT};
use crate::playback::object_state_timeline;
use crate::powerups::{grant, power_effects};
use crate::present::lion_body;
use crate::rows::Tempo;
use crate::{kind_of, object_picture_box};

/// A HEALTH BALLOON ENDS NO RIDE, AND THE RECORD IT REFUSES IS NAMED.
/// `pop_signal_delays` has read what the balloon's own `A_DEAD` writes —
/// RAN.01's is row 6, `GEN K_GEN2`, the word `[A_FLY_WUL]` reads toward
/// `[A_START_LAD1]` — and `answer_the_balloons` raises none of it at a lion
/// the balloon is carrying (the user, 2026-12-10, asked which of the two
/// readings to keep: "Never end the ride at a balloon"; docs/engine-conventions.md
/// §A HEALTH BALLOON ENDS NO RIDE). This function is where the refusal says
/// itself out loud: once per balloon, naming the word, the place, and which
/// ride it was refused at — the ride the level opened in its own sky, or one
/// his crown called — because a record this engine declines is named where
/// it is declined, never quietly dropped.
pub(super) fn say_the_landing_word_refused(words: &[(f32, String)], balloon: &Balloon, driven: bool) {
    let Some((_, word)) = words.first() else { return };
    log::info!(
        "the balloon at ({:.0},{:.0}) wrote its landing word {word} and the ride keeps flying: a health balloon \
         ends no ride — the word is the record's, cited not dropped, and this ride is {}",
        balloon.centre,
        balloon.foot_line,
        if driven { "the level's own" } else { "one his crown called" }
    );
}

/// The balloons: his box against the picture the placement draws, the
/// heal, the pop and its state — and, since 2026-12-10, a ride that keeps
/// flying through the pop.
pub(super) fn answer_the_balloons(lion: &mut Lion, state: &mut FightState<'_>) {
    let props = state.props;
    let level = state.level;
    let balloons = &mut *state.balloons;
    let hidden = &mut *state.hidden;
    let sound = state.sound;
    let object_anims = &mut *state.object_anims;
    let held = state.inventory.selected();
    let objects = &level.manifest.objects;
    // Balloons. The reference build's shipped pickup path (PR-536) is
    // exact about these: at full energy the pickup is skipped outright,
    // it gives +32 and never past 100, and it is taken once. What it
    // asks of the balloon is a point, `pos` + (10,10) — the middle of
    // the object's box — and this engine copied that point.
    //
    // ENGINE LAW, and a stated deviation: the meet is his box against
    // the PICTURE the placement draws, which is what the crown, the
    // palm crowns and the catapult answer — all four classes the
    // reference build grounds on the same `K_GEN1` signal, "his box
    // meets the object's". A single point is not a thing the player
    // can aim at, and here it stops being a detail: the balloon at
    // (1542,272) is a 24×49 picture, its point 51 px below the end of
    // the platform beside it, and no walk, jump or drop from that
    // platform ever put that one point inside the lion. The level
    // placed a balloon that could not be reached.
    for balloon in balloons {
        if let Some(left) = &mut balloon.popped {
            *left = (*left - PHYS_DT).max(0.0);
            // The word its own pop writes on its row — RAN.01's
            // `A_DEAD` ends `6,100,GEN K_GEN2`, the very word his
            // flight asks for a landing — arrives at the clock of that
            // row, the same clock its art plays at: one signal, raised,
            // and every record that listens answers it.
            if !balloon.pop_signals.is_empty() {
                let mut asked: Vec<String> = Vec::new();
                for (due, word) in balloon.pop_signals.iter_mut() {
                    *due -= PHYS_DT;
                    if *due <= 0.0 {
                        asked.push(word.clone());
                    }
                }
                balloon.pop_signals.retain(|(due, _)| *due > 0.0);
                for word in asked {
                    lion.balloon_signal(&word);
                }
            }
            if *left <= 0.0 && !hidden.contains(&balloon.src_index) {
                // The pop has played out: the placement is gone, the
                // way a picked-up fruit's is.
                hidden.push(balloon.src_index);
            }
            continue;
        }
        // THE LEVEL'S OWN BALLOONS RESTORE WHAT A RIDE SPENDS (the user,
        // 2026-12-07: "balloons should restore hp"). A ride — the one the
        // level opened, or one a crown called — IS met by a `BAL` placement
        // it reaches, and what the meet gives back is the SHELL the ride
        // spends its blows on: a balloon's health is its balloon, and the
        // level's balloon line at y=252…300 is the sky stage's one
        // lifeline. CITED, NOT DROPPED: what this function first did,
        // which held a driven ride clear of every balloon it passed — the
        // pop's row-6 `GEN K_GEN2` word asks `[A_START_LAD1]` and lands
        // him (the RAN.01 census answer 5, the §Q2 cycle), and measured on
        // the sky keys the first pickup at (3424,252) ended stage one 9.3
        // km short of its crown. That ending now stands at NO balloon, for
        // no ride: asked which of the two readings to keep, the user chose
        // plainly (2026-12-10: "Never end the ride at a balloon"), and the
        // words before it, at the same sky, were the complaint ("still
        // sometimes animation of leaving baloon is invoked after get health
        // restore baloon"). What ends a ride is the level's chain: the
        // plate its own bird waits on (`Lion::ask_to_be_set_down`, which
        // raises the flight's OWN word), the crowns that hand the sky back
        // and take it, and the level's far face. What the meet keeps is the
        // fill and the pop — and on foot the pop still raises its word,
        // which is the record's reading for a lion with no ride to end.
        let riding = lion.riding();
        // WHICH ride it is — the one the LEVEL opened in its own sky, or one
        // a crown called — is no longer what the meet branches on: one rule
        // for every case that meets it. It is still named, because the log
        // that says a record is being refused should say which ride it is
        // refusing it at. Reading this off `ride_driven` was the older
        // defect, quoted at `lion::Lion::ride_is_the_levels_own`.
        let driven = lion.ride_is_the_levels_own();
        // A BALLOON IS ASKED ONLY WHERE IT HAS SOMETHING TO FILL: his
        // energy — the one health, on foot or in the air (the user,
        // 2026-12-10: "health restoring baloon shouldnt react when lion
        // have full hp"). The gate is the reference build's own pickup
        // path (PR-536: at full energy the pickup is skipped outright, and
        // the balloon is left whole to be picked up later), and since the
        // word of 2026-12-11 ("balloon shell and lion shouldnt have
        // separated hp") it is ONE gate and not one per body: the bar the
        // interface shows is the number a blow spends whatever is carrying
        // him, so a full bar has always been a full everything, and a
        // balloon that pops while filling nothing is exactly the reaction
        // the word refuses — and when this gate was written a ride his own
        // crown called was losing more than a picture at that pop, since
        // its landing word set him down (`a_health_balloon_a_called_ride_
        // reaches_at_a_full_bar_stays_hanging` measured it on RAN.01's
        // own band balloon at a full bar: burst, filled nothing, landed
        // him). That ending is refused now, at every balloon and for every
        // ride — the paragraph above, and the word that refused it is the
        // user's, not this engine's guess.
        // CITED, NOT DROPPED (the RAN.01 census answer 5, 2026-12-06):
        // its reading — a balloon a ride reaches pops whatever his energy,
        // because the chain a CROWN called ends only at that pop's word
        // and a ride that cannot end is unplayable — was kept from
        // 2026-12-06 on the strength of that last clause. The clause is
        // what was measured to be wrong: the chain has other endings, and
        // they are the level's own. Refusing the meet takes none of that
        // chain away either: the refused balloon is not spent, it hangs
        // whole and is asked again the next frame, and the first blow that
        // costs him anything gets its act. Every ride of this level runs
        // its volcano band, which spends that same energy on its own
        // columns (the accepted `ran-01-ride-edge` pays three of them
        // before the level's far face).
        let Some(lion_box) = lion_body(level, lion, held) else { continue };
        let Some(picture) = object_picture_box(&level.manifest, &objects[balloon.src_index]) else {
            continue;
        };
        if !boxes_hit(picture, lion_box) {
            continue;
        }
        // ONE BALLOON, ONE AMOUNT, WHOEVER IS HOLDING THE KEYS AND
        // WHATEVER IS CARRYING HIM: the pickup path is the only fill in
        // the game, on foot and in the air alike — the same 32, the same
        // never-past-full half of the PR-536 law, and one ledger for it
        // to fill (2026-12-11: "balloon shell and lion shouldnt have
        // separated hp"; and the day before, "demage should be tuned,
        // currently lion almost not getting demage" — a full refill made
        // every sky weightless).
        if !lion.heal(props.balloon_energy) {
            continue;
        }
        balloon.popped = Some(balloon_pop_seconds(objects, balloon.src_index, props.fallback_state_seconds));
        // A RIDE NEVER ENDS AT A HEALTH BALLOON — its own or anyone's. The
        // word this balloon's `A_DEAD` writes on its row 6 is a LANDING
        // word (`6,100,GEN K_GEN2`), and a balloon that has just filled
        // his bar is not where this level's sky ends: the ride's endings are
        // the level's chain, the plate its bird waits on, its crowns, its
        // far face (the word of 2026-12-10 above). That was already the law
        // for the drive the level owns; it is now the law for a ride his own
        // crown called too, one rule for every case that meets it. CITED,
        // NOT DROPPED: the record does write that word, and the pop still
        // pays all the rest of it — its rows play, its art goes, the
        // placement is spent — only the word is not raised at a lion who is
        // riding. It is said out loud once per balloon, with the ride named,
        // because a record refused by this engine is named where it is
        // refused. On foot the word is raised, exactly as the record reads:
        // a lion on foot has no ride for it to end.
        let words = pop_signal_delays(objects, balloon.src_index);
        if riding {
            say_the_landing_word_refused(&words, balloon, driven);
            balloon.pop_signals = Vec::new();
        } else {
            balloon.pop_signals = words;
        }
        // Row 14 is `balon.wav`. The class here is `BAL` and its art is
        // `balonik.ani` — `balonik`, "little balloon" — and the row is the
        // level's own word for the same thing: this is the one act a balloon
        // has, and it names its pop.
        sound.play("balon.wav");
        // The pop is the level's own state: its `A_DEAD` (`bal_dym`),
        // played once and held while its rows run out.
        let tl = object_state_timeline(&objects[balloon.src_index], "A_DEAD");
        if let (Some(tl), Some(Some(anim))) = (tl.as_ref(), object_anims.get_mut(balloon.src_index)) {
            anim.set_timeline(tl, Tempo::LegacyHold);
            anim.restart();
        }
        // The number that was actually filled, whichever body reached it.
        log::info!(
            "the balloon at ({:.0},{:.0}) pops and fills energy by {amount:.0}: {:.0}",
            balloon.centre,
            balloon.foot_line,
            lion.energy(),
            amount = props.balloon_energy,
        );
    }
}

/// The question-mark boxes: their charges, the authored pop, and the
/// effect drawn from what this level can honour — its roster for the
/// prop, its own properties for which of the lion's own changes it
/// asks for.
pub(super) fn answer_the_question_boxes(lion: &mut Lion, state: &mut FightState<'_>) {
    let props = state.props;
    let level = state.level;
    let surprises = &mut *state.surprises;
    let hidden = &mut *state.hidden;
    let sound = state.sound;
    let draw = &mut *state.draw;
    let powers = &mut *state.powers;
    let lives = &mut *state.lives;
    let held = state.inventory.selected();
    let objects = &level.manifest.objects;
    // Question-mark boxes: the level placed the box, authored what it
    // holds (`count=`, `effects=`) and authored the pop that follows a
    // pick (`A_WAIT`, `time=350`) — see `SurpriseBox`. A collect spends
    // the box: its own `A_WAIT` plays out and the box goes, which is the
    // half the sixteenth word asked for ("question marks/suprise boxes
    // should disappeard after collect", 2026-12-08). What it hands over
    // is drawn from the effects
    // THIS level can honour — the game's instruction book calls it a
    // random effect — and a box that finds nothing the lion can take now
    // spends itself anyway and says so. The meet is the one every other
    // pickup on this verb uses: his box against the box of the picture
    // the level placed (see the balloons above).
    for surprise in surprises {
        if surprise.tick(PHYS_DT) && !hidden.contains(&surprise.src_index) {
            // The pick's pop has played out: the original wrote
            // `-1` into the box's own energy when its last pick went,
            // and an object with no energy is gone.
            log::info!("the question-mark box at ({:.0},{:.0}) is spent and goes", surprise.centre, surprise.foot_line);
            hidden.push(surprise.src_index);
        }
        // ONE MEET, ONE PICK: the pick answers the CROSSING, not the
        // duration of the touch (`SurpriseBox::arrives` — the user,
        // 2026-12-07: "surprise boxes seems give rewards twice", and the
        // sky route measured exactly that, twice at each of its three
        // boxes). Asked first, before the pop and the count are read, so
        // the meet is tracked while the box is busy and the edge it answers
        // cannot be missed by a tick that had nothing else to do.
        let met =
            match (lion_body(level, lion, held), object_picture_box(&level.manifest, &objects[surprise.src_index])) {
                (Some(lion_box), Some(picture)) => boxes_hit(picture, lion_box),
                _ => false,
            };
        let arrived = surprise.arrives(met);
        if !arrived || surprise.popping() || surprise.charges == 0 {
            continue; // `0x3e6b6`: an empty box does nothing, and a busy one waits out its own `A_WAIT`
        }
        surprise.spend(box_pop_seconds(objects, surprise.src_index));
        // The box's sound is the one its OWN placement authored — both of
        // this level's `SURPRISE` lines write `sample=19`, and its row is
        // `surprise.wav`. It plays whether or not the box had anything to
        // hand over: the word is on the opening, not on the gift.
        if let Some(sample) = objects[surprise.src_index].sound {
            sound.play_index(sample);
        }
        // WHICH effects this box may hand over is asked of THIS level:
        // its roster for the prop, and its own section of
        // `config/levels.ron` for the word about what the player can see
        // (`powerups::BOX_EFFECTS_ARE_VISIBLE` — RAN.01's boxes, and no
        // others, hand over none of the two the player cannot see
        // working).
        let pool = power_effects(objects, props);
        let given = draw.give(&pool, |effect| grant(effect, lion, powers, lives, props));
        match given {
            Some(effect) => {
                log::info!(
                    "the question-mark box at ({:.0},{:.0}) opens: {} — energy {:.0}, {} lives",
                    surprise.centre,
                    surprise.foot_line,
                    effect.label(),
                    lion.energy(),
                    *lives
                );
                // What runs for a while says how long, so a scenario can
                // ask for the moment it stops.
                if let Some(seconds) = effect.duration(props) {
                    log::info!(
                        "the lion is under {} for {} steps ({:.1} s)",
                        effect.label(),
                        powers.steps_left(effect),
                        seconds
                    );
                }
            }
            None => {
                log::info!(
                    "the question-mark box at ({:.0},{:.0}) opens on nothing it can give",
                    surprise.centre,
                    surprise.foot_line
                )
            }
        }
    }
}

/// The crowns: `K_GEN1` answered with `A_TWIST`, and the marked spot
/// that becomes the checkpoint.
pub(super) fn answer_the_crowns(lion: &mut Lion, state: &mut FightState<'_>) {
    let props = state.props;
    let level = state.level;
    let crowns = &mut *state.crowns;
    let checkpoint = &mut *state.checkpoint;
    let creatures = &*state.creatures;
    let sound = state.sound;
    let object_anims = &mut *state.object_anims;
    let crown_parts = &mut *state.crown_parts;
    let (crown_won_at, step) = (&mut *state.crown_won_at, state.phys_steps);
    let held = state.inventory.selected();
    let objects = &level.manifest.objects;
    // Crowns. Their own record says a crown answers `K_GEN1` — the
    // meet signal, raised when his box meets the crown's picture — with
    // `A_TWIST`, 31 rows of 200 ms, and takes nothing: its `A_DEAD`
    // names no frame. So the touch plays its rows and marks the spot
    // (see `Crown` for why that is a checkpoint here) — and since those
    // rows lead nowhere else, the marked crown goes on turning.
    for crown in crowns {
        // A CROWN THE LEVEL STOOD BEHIND ITS WALL IS NOT THERE YET: no
        // meet of any body turns it or marks it, until the wall's own
        // chain has reached the state it never leaves
        // (`entities::Crown::waits_for_wall`, the owner's words
        // of 2026-12-15 at that set piece: "a crown with a checkpoint
        // should appear… currently the crown is visible at all times").
        // The tick the wall comes down this crown is opened
        // (`entities::open_the_fallen_walls_crowns`) and from then on it
        // behaves exactly like every other crown of every other level —
        // which is what those levels keep doing today, since none of them
        // places a wall.
        if crown.waits_behind_a_wall() {
            continue;
        }
        // THE ARENA'S CROWN STANDS WHERE THE LEVEL STOOD IT, FROM THE
        // FIRST FRAME (the thirty-first word, 2026-12-08, at RAN.01:
        // "checkpoint crown shouldnt appears at the end of fight should
        // be on beginig"). CITED, NOT DROPPED: the eleventh word ("after
        // a while, it should stop, and a crown animation should appear")
        // was read as hiding this placement until its stage ended —
        // which made the level's own checkpoint unreachable for the
        // whole fight it was the checkpoint FOR. What the stage's END
        // answers instead is the other half of the thirty-first word, in
        // the picture the seventeenth asked: the part of the level's
        // crown, restored when the bird flies out — "when boss fly out
        // should appears crown but hud element, it should appears after
        // boss fight", the cooked `hud/korona.png` pasted — and
        // `present::hud_sprites` already stands that belt part at the
        // middle of the view, blinking the part just won.
        let his_stage_runs = crown.waits_for.is_some_and(|bird| {
            creatures.iter().any(|creature| {
                creature.src_index == bird
                    && (creature.fight_waits() || (creature.fighting() && !creature.leaving_his_fight()))
            })
        });
        // THE STAGE'S END PAYS ITS PRIZE, ONCE. The bird is in his own
        // leaving states or has finished them — the boss "flies out",
        // his `A_ODLOT` rows ending the stage the record runs at
        // `BOSS_FIGHT_SECONDS` (the mechanic as the player states it:
        // "boss fight mehanic is simpy, lion must avoids bombs by some
        // time and boss fly out"). No meet of any crown is asked for
        // this. A bird that never entered the run never pays: no stage,
        // no prize — the crown stands as the plain checkpoint it is.
        if !crown.prize_paid
            && let Some(bird) =
                crown.waits_for.and_then(|bird| creatures.iter().find(|creature| creature.src_index == bird))
            && (bird.leaving_his_fight() || bird.fight_stage_over())
        {
            crown.prize_paid = true;
            *crown_parts += 1;
            // …and the part paid arms the show that draws it, on the same
            // step, for the length `present::CROWN_SHOW_TICKS` states.
            *crown_won_at = Some(step);
            log::info!(
                "the arena's own fight is over: its crown at ({:.0},{:.0}) restores a part of the level's \
                 crown: the run has won {crown_parts}, which is what the interface stands at the middle of the view",
                crown.centre,
                crown.foot_line
            );
        }
        let Some(lion_box) = lion_body(level, lion, held) else { continue };
        let Some(crown_box) = object_picture_box(&level.manifest, &objects[crown.src_index]) else {
            continue;
        };
        let met = boxes_hit(crown_box, lion_box);
        // The meet signal rings WHILE the boxes meet — it is no edge —
        // and it rings of every record that listens. The crown's own
        // answered it below with `A_TWIST`; the RAN.01 lion answers it
        // from his ground states with `A_MA_KORONE`, puts the turned
        // crown on, and from inside that state the balloon chain opens
        // (his census answer 6). A lion who reached the crown in the
        // air, where no state of his answers it, is not refused: the
        // ask stands while the meet stands, and the chain opens the
        // first tick a ground state can answer — walking away from a
        // turned crown he touched mid-hop is not a lost ride. ZARIA's
        // lions listen to nothing: no chain, no call.
        // …and while the stage that owns this crown runs, the meet asks
        // no ride: the fight holds the ground. The thirty-first word says
        // "lion should go back to baloon and continue track" of the
        // fight's END — and what answers it is the level's OWN ask, the
        // meet of this crown, open again the moment the stage has ended:
        // the walk to the balloon, the inflation, the flight on
        // (`call_balloon`, the cycle the states write — land, walk, fly
        // again, roadmap §ON FILM RAN.01 Q2). The part paid is not itself
        // an ask: a chain that stood open from the stage's end would take
        // him aboard from any ground in the level, at any time after it,
        // and the walk to his crown is the walk the word describes.
        if met
            && !his_stage_runs
            && let (Some(ride), Some(mount)) = (state.ride, state.mount)
            && let Some(mount_box) = object_picture_box(&level.manifest, &objects[mount])
        {
            lion.call_balloon(ride, mount_box, state.roof);
        }
        // A crown he has turned is finished with: `A_TWIST` writes no
        // gate and no transition of its own, so it IS the state the
        // placement is in now — its rows cycle for as long as the level
        // runs — and the spot it marked is marked. Nothing puts it back
        // and nothing re-arms it.
        if crown.turned || !met {
            continue;
        }
        crown.turned = true;
        *checkpoint = (crown.centre, crown.foot_line);
        // THE MEET MARKS THE CHECKPOINT, AND NOTHING MORE — not even for
        // the stage's crown: that prize belongs to the stage's END now
        // (the block above the meet — the thirty-first word superseded
        // this meet as the moment a stage's part was paid, cited there
        // and at `entities::Crown::waits_for`). What a LEVEL asks by its
        // own record stands untouched: ZARIA.02's crocodile writes
        // `AC_SHOW_CROWN` on the first row of its `[A_DEAD]`, and that
        // is the level's own word for a part, never a touch of a crown.
        // And the sound its placement authored: this level's `KORONA`
        // line writes `sample=18`, whose row is `korona.wav` — the file
        // is named for the thing, exactly as the placement is.
        if let Some(sample) = objects[crown.src_index].sound {
            sound.play_index(sample);
        }
        // His state, at its own row clock: the authored rows are ticks
        // of the original's 100-unit clock, not milliseconds (see
        // `TIME_FEED_SCALE`), so one turn is a uniform cycle of exactly
        // the length those rows come to — and `Tempo::Cycle` LOOPS,
        // which is what the record says to do here: the state names no
        // way out of itself, so the crown keeps turning.
        let seconds = crown_twist_seconds(objects, crown.src_index, props.fallback_state_seconds);
        let tl = object_state_timeline(&objects[crown.src_index], "A_TWIST");
        if let (Some(tl), Some(Some(anim))) = (tl.as_ref(), object_anims.get_mut(crown.src_index)) {
            anim.set_timeline(tl, Tempo::Cycle(seconds));
            anim.restart();
        }
        log::info!("the crown at ({:.0},{:.0}) turns: a lost life comes back there", crown.centre, crown.foot_line);
    }
}

/// The level's endings: the departure a held death asks, the two
/// endings for a dead animal, its `AC_XCHG_LEVEL` word, and the
/// removal that follows.
pub(super) fn answer_the_levels_endings(lion: &mut Lion, state: &mut FightState<'_>) {
    let level = state.level;
    let creatures = &mut *state.creatures;
    let departure_ticks = state.departure_ticks;
    let hidden = &mut *state.hidden;
    let level_change_asked = &mut *state.level_change_asked;
    let states_its_own_end = state.states_its_own_end;
    let objects = &level.manifest.objects;
    // The level's ending. An animal whose own death state is a hold is
    // never taken out (see `Creature::death_holds`: its `A_DEAD` waits
    // on a condition that never fires), so beating it is not a kill — it
    // is the last thing the level asks of him. What answers it is the
    // lion's own record, `A_ODLOT` (`seq=end`): the departure, the
    // animal taking him and going off with him. Its frames ARE the two
    // of them together, so the animal's own placement stops being drawn
    // here — one picture of one event.
    if let Some(creature) = creatures.iter().find(|creature| creature.phase() == Phase::Dying && creature.death_holds())
        && lion.start_departure(departure_ticks)
    {
        hidden.push(creature.src_index);
        log::info!(
            "the lion has beaten the level's last {}: it takes him and flies away",
            kind_of(objects, creature.src_index),
        );
    }

    // Two endings for a dead animal, and the level decides which: the
    // body came down and its dying rows are done, or the body is still
    // falling and the bottom edge of the map is what takes it. The
    // second is the bird's: it is beaten over a gap in its own perch,
    // and the player is meant to see it drop out of the picture rather
    // than have it blink out in mid-air (`Creature::dying_finished`,
    // `Creature::left_the_level`).
    let (world_width, world_height) = world_size(level);
    // THE SKY'S FLOCK IS NOT TAKEN OUT OF THE LEVEL. A generator's bird
    // is ended by the meet — its own `AC_ENEMY → A_DEAD` rows play and
    // the body is beaten — but the flow goes on: `keep_the_flock_in_the_view`
    // winds it back at the line the flock enters behind (the user,
    // 2026-12-07: birds come in from behind the screen's right edge).
    // What a generator `GEN_RAN` words is a flow of birds, not five
    // individuals; the level's other animals keep both endings below.
    let taken_out = |creature: &Creature| {
        !creature.flies_the_screen()
            && (creature.dying_finished() || creature.left_the_level(world_height) || creature.fight_stage_over())
    };
    for creature in creatures.iter().filter(|creature| creature.left_the_level(world_height)) {
        log::info!(
            "the {} is out of the level at ({:.0},{:.0}): the map's bottom edge took it",
            kind_of(objects, creature.src_index),
            creature.centre,
            creature.foot_line
        );
    }
    for creature in creatures.iter().filter(|creature| creature.dying_finished() && creature.death_left_the_ground()) {
        log::info!(
            "the {} comes down at ({:.0},{:.0}): its own death record took it off its perch",
            kind_of(objects, creature.src_index),
            creature.centre,
            creature.foot_line
        );
    }
    let gone: Vec<usize> = creatures.iter().filter(|creature| taken_out(creature)).map(|c| c.src_index).collect();
    // The other ending, said by the animal's own record: a death whose
    // rows write `GEN AC_XCHG_LEVEL` is the level's word that beating
    // this animal ENDS the level — no departure, no lion carried off
    // (ZARIA.02's crocodile; the census, docs/roadmap, 2026-12-03). The
    // word is asked at the row it stands on, which is the last of the
    // death's rows — so the door is raised as those rows end (see
    // `Creature::words_of_the_running_state`). This half of the answer is
    // for the case where the rows never finish: a body the level took
    // away, or one that sank out of it, still carries the word, so its
    // ending asks the door too. The run-state mirror and the ending's
    // walk answer this as they answer a departure: one ending state, two
    // ways a level can say it has one.
    if let Some(creature) = creatures.iter().find(|creature| {
        creature.death_asks_level_change() && (creature.dying_finished() || creature.left_the_level(world_height))
    }) {
        if !*level_change_asked {
            log::info!(
                "the lion has beaten the level's last {}: its own death's rows write AC_XCHG_LEVEL — the level's word to change the level",
                kind_of(objects, creature.src_index),
            );
        }
        *level_change_asked = true;
    }
    // THE END THE LION'S OWN ROWS STATE, walked to its end (the v0.4
    // order's C6, ENA.03, 2026-12-12). His finish walk — raised only
    // by the mount ride reaching the mark the level places
    // (`lion/ride.rs`'s `step_mount`) — ends with its change state's
    // rows out; that is the level's own word that it is over, the
    // first clause of the order an end is asked in (census answer 7).
    // The SAME door the animal's word and the edge raise stands here
    // — no new state, no per-level branch — and the `level_end` film
    // and the win chain belong to the flow that already runs
    // (`walk_level_end`).
    if lion.level_finished() && !*level_change_asked {
        log::info!("the lion's stated finish rows are run: the level ends at the end his own records state");
        *level_change_asked = true;
    }
    // The last door in the order an end is asked in — the level's edge.
    // The clause and the whole reason it answers only here are in
    // `answer_the_levels_edge`.
    answer_the_levels_edge(lion, world_width, states_its_own_end, level_change_asked);
    if !gone.is_empty() {
        creatures.retain(|creature| !taken_out(creature));
        hidden.extend(gone);
    }
}

/// The last door in the order an end is asked in: a level's end is what
/// its STATES, then its REGIONS, then its EDGE write (docs/roadmap/
/// v0.3-0.9.md, the RAN.01 census answer 7, which states this law with
/// its why). RAN.01 states neither kind of ending — no `A_CHANGE_LEVEL`
/// in its state table, no `A_ODLOT`, no `AC_XCHG_LEVEL` in any
/// placement, and `regions: []`, measured state by state on 2026-12-06 —
/// but it DOES state where its world ends: `ran.blk`'s last face at
/// x=28880 and its own rectangle, which the cook carries as the bundle's
/// `world_size`. So reaching that face IS this level's word that it is
/// over: the same door the animal's word raises, no new state, no
/// per-level branch, and the level's own `level_end` film asked by the
/// flow that already runs. `states_its_own_end` was read at load from
/// those records, which is what keeps ZARIA.01 and ZARIA.02 ending
/// exactly as their acceptance pinned them; and a lion already carried
/// off by an ending state is not asked to end his level a second time.
pub(super) fn answer_the_levels_edge(
    lion: &Lion,
    world_width: f32,
    states_its_own_end: bool,
    level_change_asked: &mut bool,
) {
    if *level_change_asked || states_its_own_end || lion.departing() || lion.departed() {
        return;
    }
    if !lion.reached_the_levels_far_face(world_width) {
        return;
    }
    log::info!(
        "the lion stands at the level's far face at ({:.0},{:.0}): its own edge ends it",
        lion.centre,
        lion.foot_line
    );
    *level_change_asked = true;
}
