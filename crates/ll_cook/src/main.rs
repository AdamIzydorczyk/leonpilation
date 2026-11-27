//! Asset pipeline for the Lew Leon vertical slice.
//!
//! `ll-cook dump …` — inspect any shipped container/record (Phase 1 tool).
//! `ll-cook cook …`  — convert a level to the modern friendly form:
//! PNG layer images, per-animation sprite-sheet PNGs, and RON manifests for
//! level wiring, ground and animation timings (Phase 2).
fn main() {
    env_logger::init();
    std::process::exit(ll_cook::cli::run());
}
