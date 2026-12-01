# The accept recipe for ZARIA.02 (scripts/accept.sh), the seam proof of
# docs/archive/REFACTOR-PLAN.md P6: the level is COOKED and accepted
# through its data and this recipe only — one catalog entry away from
# playable, which is deliberately not taken yet (its new animals —
# snake, crocodile, lichen, parrot — are v0.3's gameplay, and the menu
# lists only what it can play). Routes run against the bundle this
# harness cooks ($COOKED_BUNDLE, substituted by the harness); the
# route walks from the level's OWN spawn (described `pozycja=50,550`)
# a short way right, nothing the unimplemented animals stand in.
cook_level="ZARIA.02"
needs_bundle=1
log_routes=(
    'zaria-02-open|--mute --assets $COOKED_BUNDLE --spawn 50,550 --steps 300 --script i1,w2'
)
shot_routes=(
    'zaria-02-rest|--mute --assets $COOKED_BUNDLE'
)
feel_cmd="cargo run -q -p ll_game -- --assets <the cooked zaria-02>  # walk it; the new animals wait for v0.3"
