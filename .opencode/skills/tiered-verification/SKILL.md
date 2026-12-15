---
name: tiered-verification
description: >
  Fast, low-cost verification ladder for leonpilation using .cargo/config.toml test aliases,
  compiler-enforced lints, size ratchet checks, and citation checks.
---

# Tiered Verification Workflow

Always run the narrowest verification tier covering your change first, then escalate only as needed:

1. **Format parser / manifest schema edits (< 0.5 s):**
   ```sh
   cargo test-fast
   ```
2. **ENA.03 mechanics edits (< 0.2 s):**
   ```sh
   cargo test-ena
   ```
3. **Engine physics, combat, items, or level simulation edits (~2 s):**
   ```sh
   cargo test-sim
   ```
4. **Pre-commit full non-CD/non-GPU verification (~5 s):**
   ```sh
   cargo lint
   cargo test-full
   ```
5. **Structural, file-size, or documentation edits:**
   ```sh
   ./scripts/size.sh check
   ./scripts/refs-check.sh
   ```
   If you intentionally added or resized a `.rs` file within policy, update the ratchet with `./scripts/size.sh record` and re-run `./scripts/size.sh check`.

## Headless & Direct Level Launching

- List cataloged levels: `cargo run -q -p ll_game -- --list-levels`
- Launch a specific level directly: `cargo run -q -p ll_game -- --level <slug>` (or `--assets assets_cooked/<slug>`)
- Deterministic scripted probe (headless, no GPU/window): `cargo run -q -p ll_game -- --headless --level <slug> --script <dsl> --steps <N>`
- Deterministic scripted probe (windowed): `cargo run -q -p ll_game -- --level <slug> --script <dsl> --steps <N>`

## Notes on Gated Tests

- Windowed tests skip cleanly without a display (`WAYLAND_DISPLAY`/`DISPLAY`) and serialize behind `GAME_RUN`.
- Original-CD integration tests require `$LL_CD` or local `data/`; never delete or weaken them when proprietary media is absent.
