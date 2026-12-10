//! Host code using `temper-core` directly (`tests/host/builder_panic.rs`):
//! a `BytesBuilder`'s range panics, caught, leave it usable, since the
//! runtime checks the span, then the value, under the builder's write lock
//! but panics only after releasing it, as a panic holding it would poison
//! it; with both bad, the span's panic is the one. Built offline, as
//! `runs_and_lints` builds, in a workspace under `CARGO_TARGET_TMPDIR`.

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use temper_be_rust::runtime;
use temper_be_testkit as kit;

const WORKSPACE: &str = "[workspace]\nmembers = [\"host\"]\nresolver = \"2\"\n";

const HOST: &str = "[package]
name = \"host\"
version = \"0.0.0\"
edition = \"2021\"
publish = false

[dependencies]
temper-core = { path = \"../temper-core\" }
";

#[test]
fn builder_usable_after_a_caught_range_panic() {
    let Some(cargo) = kit::tool("CARGO", "cargo") else {
        kit::missing("cargo");
        return;
    };
    let out = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("rust-runtime-host");
    let core = temper_tmpl::version::fill_runtime(
        runtime::FILES,
        &runtime::VERSION,
        temper_tmpl::version::current(),
    );
    let core_dir = out.join("temper-core");
    kit::write_files(
        &core_dir,
        core.iter().map(|(p, t)| (p.as_str(), t.as_str())),
    );
    kit::write_if_changed(&out.join("Cargo.toml"), WORKSPACE);
    kit::write_if_changed(&out.join("host/Cargo.toml"), HOST);
    let source = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/host/builder_panic.rs");
    kit::write_if_changed(
        &out.join("host/src/main.rs"),
        &fs::read_to_string(source).unwrap(),
    );
    let run = Command::new(cargo)
        .args(["run", "--offline", "-q", "-p", "host"])
        .current_dir(&out)
        .env_remove("CARGO_TARGET_DIR")
        .output()
        .unwrap();
    assert_eq!(
        String::from_utf8_lossy(&run.stdout),
        "value 300 out of range for u8\n\
         index 1 out of bounds for length 1\n\
         index 5 out of bounds for length 1\n\
         value -1 out of range for u16\n\
         [3, 2]\n",
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
}
