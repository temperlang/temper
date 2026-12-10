//! RFC 663's `Bytes` benchmarks in C++: `benchmarks/bytes/bytes.temper.md`
//! translated, with std beside it, and `benchmarks/bytes/bench.cpp`, which
//! times it against hand-written C++ doing the same work and prints the
//! raw numbers, all built by `g++` (or `CXX`) at `-O2`. Ignored, since
//! timings take a while and say nothing pass or fail:
//! `cargo test -p temper-be-cpp --test bench -- --ignored --nocapture`.

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use temper_be_cpp::{CPP, translate};
use temper_be_testkit as kit;

#[test]
#[ignore]
fn bytes_benchmarks() {
    kit::with_stack(|| {
        let Some(cxx) = kit::tool("CXX", "g++") else {
            kit::missing("g++");
            return;
        };
        let benchmarks = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../benchmarks/bytes");
        let case = kit::bench_case(&benchmarks);
        let out = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("bench-cpp");
        let _ = fs::remove_dir_all(&out);
        let library = translate(&kit::program_for(&case, &CPP.rules), &CPP).unwrap();
        let std = translate(&kit::std_program(), &CPP).unwrap();
        let generated: Vec<_> = library.iter().chain(&std).collect();
        kit::write_files(
            &out,
            generated.iter().map(|f| (f.path.as_str(), f.text.as_str())),
        );
        // std's `net` needs libcurl, which nothing here uses.
        let sources = (generated.iter())
            .filter(|f| f.path.ends_with(".cpp") && !f.path.ends_with("main.cpp"))
            .filter(|f| !f.path.contains("net"))
            .map(|f| out.join(&f.path));
        let runtime = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("runtime");
        let program = out.join("bench");
        let build = Command::new(cxx)
            .args(["-std=c++17", "-O2", "-pthread", "-I"])
            .arg(&runtime)
            .arg("-I")
            .arg(&out)
            .args(sources)
            .arg(benchmarks.join("bench.cpp"))
            .arg("-o")
            .arg(&program)
            .output()
            .unwrap();
        assert!(
            build.status.success(),
            "g++:\n{}",
            String::from_utf8_lossy(&build.stderr)
        );
        let run = Command::new(&program).output().unwrap();
        print!("{}", String::from_utf8_lossy(&run.stdout));
        assert!(
            run.status.success(),
            "{}",
            String::from_utf8_lossy(&run.stderr)
        );
    });
}
