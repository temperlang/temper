//! RFC 663's `Bytes` benchmarks on Node: `benchmarks/bytes/bytes.temper.md`
//! translated, beside `benchmarks/bytes/bench.mjs`, which times it against
//! hand-written JS doing the same work and prints the raw numbers.
//! Ignored, since timings take a while and say nothing pass or fail:
//! `cargo test -p temper-be-js --test bench -- --ignored --nocapture`.

use std::path::PathBuf;
use std::process::Command;
use std::{env, fs};
use temper_be_js::{JS, translate};
use temper_be_testkit as kit;

#[test]
#[ignore]
fn bytes_benchmarks() {
    kit::with_stack(|| {
        let Some((node, _)) = kit::tool_with("NODE", "node", "--version") else {
            kit::missing("node");
            return;
        };
        let benchmarks = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../benchmarks/bytes");
        let case = kit::bench_case(&benchmarks);
        let files = translate(&kit::program_for(&case, &JS.rules), &JS).unwrap();
        let out = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("bench-js");
        kit::write_files(
            &out,
            files.iter().map(|f| (f.path.as_str(), f.text.as_str())),
        );
        // std's package, for `std/binary`, where Node finds packages.
        let modules = out.join("node_modules/@temperlang");
        let std = translate(&kit::std_program(), &JS).unwrap();
        kit::write_files(
            &modules,
            std.iter().map(|f| (f.path.as_str(), f.text.as_str())),
        );
        let core = modules.join("core");
        if !core.exists() {
            let runtime = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("runtime/temper-core");
            std::os::unix::fs::symlink(runtime, &core).unwrap();
        }
        fs::copy(benchmarks.join("bench.mjs"), out.join("bench.mjs")).unwrap();
        let run = Command::new(node)
            .arg(out.join("bench.mjs"))
            .current_dir(&out)
            .output()
            .unwrap();
        print!("{}", String::from_utf8_lossy(&run.stdout));
        assert!(
            run.status.success(),
            "{}",
            String::from_utf8_lossy(&run.stderr)
        );
    });
}
