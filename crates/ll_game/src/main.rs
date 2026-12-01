//! ll-game: the launcher binary. The engine is the library target
//! beside this file — `src/lib.rs` and the modules it declares — and
//! what lives here is the entry point only: the call to
//! `ll_game::run()`, which parses the command line through `Args`
//! and runs.

fn main() -> std::process::ExitCode {
    ll_game::run()
}
