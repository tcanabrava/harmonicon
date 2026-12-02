// SPDX-License-Identifier: MIT

//! Desktop entry point. The app itself is assembled in `lib.rs`'s `run()`,
//! which Android's `android_main` also calls — see `crates/harmonicon-android`.

fn main() {
    #[cfg(not(target_arch = "wasm32"))]
    if std::env::args_os().skip(1).any(|arg| arg == "--harmonica") {
        harmonicon::run_harmonica();
        return;
    }
    harmonicon::run();
}
