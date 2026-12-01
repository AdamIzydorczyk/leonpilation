# The accept recipe for ZARIA.01 (scripts/accept.sh). Data: the cook
# key, the scripted routes, and the human feel line. Routes share the
# golden anchors' names and files — the P0 opening anchors ARE this
# level's accepted routes; the accept bar adds the clean-cook half.
# Arguments carry no quoted spaces (see accept.sh).
cook_level="ZARIA.01"
log_routes=(
    # Station one: the catapult chain (README journal, 2026-11-30).
    "opening-cat|--mute --spawn 320,560 --steps 1200 --script i4,a1.5,u2.0"
    # Station two: the first rung, through the state its own trigger
    # reaches (--climbs-down, the route the README's law requires).
    "opening-climb|--mute --climbs-down --spawn 185,600 --steps 600 --script i0.2,u1.5"
)
shot_routes=(
    # The opening picture itself: the whole level at rest.
    "opening-rest|--mute"
)
feel_cmd="cargo run -q -p ll_game -- --level zaria-01  # play it: menu to its end"
