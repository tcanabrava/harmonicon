// SPDX-License-Identifier: MIT

//! Desktop entry point. The app itself is assembled in `lib.rs`'s `run()`,
//! which Android's `android_main` also calls — see `crates/harmonicon-android`.

#[cfg(not(target_arch = "wasm32"))]
use harmonicon_core::instrument::InstrumentKind;

fn main() {
    #[cfg(not(target_arch = "wasm32"))]
    match launch_instrument(std::env::args_os().skip(1)) {
        Ok(Some(kind)) => return harmonicon::run_for_instrument(kind),
        Ok(None) => {}
        Err(message) => {
            eprintln!("{message}");
            std::process::exit(2);
        }
    }

    harmonicon::run();
}

#[cfg(not(target_arch = "wasm32"))]
fn launch_instrument(
    mut args: impl Iterator<Item = std::ffi::OsString>,
) -> Result<Option<InstrumentKind>, String> {
    let mut instrument = None;
    while let Some(arg) = args.next() {
        let kind = if arg == "--harmonica" {
            InstrumentKind::Harmonica
        } else if arg == "--instrument" {
            args.next()
                .as_deref()
                .and_then(std::ffi::OsStr::to_str)
                .and_then(InstrumentKind::from_slug)
                .ok_or_else(|| {
                    let names = InstrumentKind::ALL.map(InstrumentKind::slug).join(", ");
                    format!("Expected --instrument followed by one of: {names}")
                })?
        } else {
            // Preserve the full launcher's handling of unrelated arguments.
            continue;
        };
        if instrument.replace(kind).is_some() {
            return Err("Choose one instrument per launch.".into());
        }
    }
    Ok(instrument)
}

#[cfg(all(test, not(target_arch = "wasm32")))]
#[test]
fn desktop_flags_select_every_registered_instrument() {
    let parse =
        |args: &[&str]| launch_instrument(args.iter().copied().map(std::ffi::OsString::from));
    for kind in InstrumentKind::ALL {
        assert_eq!(parse(&["--instrument", kind.slug()]), Ok(Some(kind)));
    }
    assert_eq!(parse(&["--harmonica"]), Ok(Some(InstrumentKind::Harmonica)));
    assert_eq!(parse(&[]), Ok(None));
    assert!(parse(&["--instrument"]).is_err());
    assert!(parse(&["--instrument", "unknown"]).is_err());
    assert!(parse(&["--harmonica", "--instrument", "piano"]).is_err());
}
