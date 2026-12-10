//! RFC 663's `Bytes` benchmarks in Rust: `benchmarks/bytes/bytes.temper.md`
//! translated, with std's crate and `temper-core` beside it, and
//! `benchmarks/bytes/bench.rs`, a binary that times it against
//! hand-written Rust doing the same work and prints the raw numbers,
//! built offline in release mode. Ignored, since timings take a while
//! and say nothing pass or fail:
//! `cargo test -p temper-be-rust --test bench -- --ignored --nocapture`.

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use temper_be_rust::{RUST, runtime, translate};
use temper_be_testkit as kit;

/// A workspace of the bench and, as its path dependencies, the crates it
/// builds on.
const WORKSPACE: &str = "[workspace]\nmembers = [\"bench\"]\nresolver = \"2\"\n";

const BENCH: &str = "[package]
name = \"bench\"
version = \"0.0.0\"
edition = \"2021\"
publish = false

[dependencies]
bytesbench = { path = \"../bytesbench\" }

[profile.release]
debug = false
";

#[test]
#[ignore]
fn bytes_benchmarks() {
    kit::with_stack(|| {
        let Some(cargo) = kit::tool("CARGO", "cargo") else {
            kit::missing("cargo");
            return;
        };
        let benchmarks = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../benchmarks/bytes");
        let case = kit::bench_case(&benchmarks);
        let out = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("bench-rust");
        let library = translate(&kit::program_for(&case, &RUST.rules), &RUST).unwrap();
        let std = translate(&kit::std_program(), &RUST).unwrap();
        for files in [&library, &std] {
            kit::write_files(
                &out,
                files.iter().map(|f| (f.path.as_str(), f.text.as_str())),
            );
        }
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
        fs::copy(core_dir.join("Cargo.lock"), out.join("Cargo.lock")).unwrap();
        kit::write_if_changed(&out.join("Cargo.toml"), WORKSPACE);
        kit::write_if_changed(&out.join("bench/Cargo.toml"), BENCH);
        kit::write_if_changed(
            &out.join("bench/src/main.rs"),
            &fs::read_to_string(benchmarks.join("bench.rs")).unwrap(),
        );
        let build = Command::new(cargo)
            .args(["run", "--release", "--offline", "-q", "-p", "bench"])
            .current_dir(&out)
            .env_remove("CARGO_TARGET_DIR")
            .output()
            .unwrap();
        print!("{}", String::from_utf8_lossy(&build.stdout));
        assert!(
            build.status.success(),
            "{}",
            String::from_utf8_lossy(&build.stderr)
        );
    });
}
