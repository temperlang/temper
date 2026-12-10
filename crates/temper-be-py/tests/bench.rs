//! RFC 663's `Bytes` benchmarks on CPython: `benchmarks/bytes/bytes.temper.md`
//! translated, with std beside it, and `benchmarks/bytes/bench.py`, which
//! times it against hand-written Python doing the same work and prints
//! the raw numbers. Ignored, since timings take a while and say nothing
//! pass or fail: `cargo test -p temper-be-py --test bench -- --ignored --nocapture`.

use std::env;
use std::path::PathBuf;
use std::process::Command;
use temper_be_py::{PY, translate};
use temper_be_testkit as kit;

#[test]
#[ignore]
fn bytes_benchmarks() {
    kit::with_stack(|| {
        let Some(python) = kit::tool("PYTHON", "python3") else {
            kit::missing("python3");
            return;
        };
        let benchmarks = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../benchmarks/bytes");
        let case = kit::bench_case(&benchmarks);
        let out = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("bench-py");
        let files = translate(&kit::program_for(&case, &PY.rules), &PY).unwrap();
        kit::write_files(
            &out,
            files.iter().map(|f| (f.path.as_str(), f.text.as_str())),
        );
        let std = translate(&kit::std_program(), &PY).unwrap();
        kit::write_files(&out, std.iter().map(|f| (f.path.as_str(), f.text.as_str())));
        let runtime = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("runtime/temper-core");
        let path = env::join_paths([runtime, out.join("bytesbench"), out.join("temper-std")]);
        let run = Command::new(python)
            .arg("-B")
            .arg(benchmarks.join("bench.py"))
            .env("PYTHONPATH", path.unwrap())
            .env("PYTHONUTF8", "1")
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
