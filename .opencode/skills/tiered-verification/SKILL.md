---
name: tiered-verification
description: >
  Fast, low-cost verification ladder for leonpilation using .cargo/config.toml test aliases,
  compiler-enforced lints, size ratchet checks, and citation checks.
---

# Tiered Verification Workflow

Always run the narrowest verification tier covering your change first, then escalate only as needed:

1. **Fast local gate (~3–5 s, also enforced by `.githooks/pre-commit`):**
   ```sh
   bash scripts/verify.sh --fast
   ```
   Runs `cargo fmt --all --check`, `scripts/arch-check.sh`, `scripts/size.sh check`, `cargo lint`, and `cargo test-fast` (`ll_format`).
2. **Engine physics, combat, items, or level simulation edits (~0.2–2 s):**
   ```sh
   cargo test-sim              # all ll_game unit tests
   cargo test-sim <filter>     # narrow to one level or subsystem (e.g. zaria, ran, ena_)
   bash scripts/verify.sh --sim [filter]
   ```
3. **Full verification gate (enforced on GitHub CI for every push & PR):**
   ```sh
   bash scripts/verify.sh --full
   ```
   Runs `--fast` plus `scripts/refs-check.sh` and `cargo test-full`.
4. **Structural or file-size changes:**
   If you intentionally added or resized a `.rs` file within policy, update the ratchet with `./scripts/size.sh record` and re-run `bash scripts/verify.sh --fast`.

## Headless & Direct Level Launching

- List cataloged levels: `cargo run -q -p ll_game -- --list-levels`
- Launch a specific level directly: `cargo run -q -p ll_game -- --level <slug>` (or `--assets assets_cooked/<slug>`)
- Deterministic scripted probe (headless, no GPU/window): `cargo run -q -p ll_game -- --headless --level <slug> --script <dsl> --steps <N>`
- Deterministic scripted probe (windowed): `cargo run -q -p ll_game -- --level <slug> --script <dsl> --steps <N>`

## Notes on Gated Tests

- Windowed tests skip cleanly without a display (`WAYLAND_DISPLAY`/`DISPLAY`) and serialize behind `GAME_RUN`.
- Original-CD integration tests require `$LL_CD` or local `data/`; never delete or weaken them when proprietary media is absent.
