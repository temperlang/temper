//! RFC 663's `Bytes` benchmarks on the JVM: `benchmarks/bytes/bytes.temper.md`
//! translated, with std's main sources and the runtime beside it, and
//! `benchmarks/bytes/Bench.java`, which times it against hand-written
//! Java doing the same work and prints the raw numbers. Ignored, since
//! timings take a while and say nothing pass or fail:
//! `cargo test -p temper-be-java --test bench -- --ignored --nocapture`.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, fs};
use temper_be_java::{JAVA, OutFile, translate};
use temper_be_testkit as kit;

fn javac(javac: &str, release: &str, classpath: Option<&Path>, out: &Path, files: &[PathBuf]) {
    let mut command = Command::new(javac);
    command.args(["--release", release, "-encoding", "UTF-8", "-nowarn", "-d"]);
    command.arg(out);
    if let Some(cp) = classpath {
        command.arg("-cp").arg(cp);
    }
    let build = command.args(files).output().unwrap();
    assert!(
        build.status.success(),
        "javac:\n{}",
        String::from_utf8_lossy(&build.stderr)
    );
}

/// The `.java` files among generated ones, written under `root`, but
/// tests'.
fn written(root: &Path, files: &[OutFile]) -> Vec<PathBuf> {
    kit::write_files(
        root,
        files.iter().map(|f| (f.path.as_str(), f.text.as_str())),
    );
    (files.iter())
        .filter(|f| f.path.ends_with(".java") && !f.path.contains("/src/test/"))
        .map(|f| root.join(&f.path))
        .collect()
}

#[test]
#[ignore]
fn bytes_benchmarks() {
    kit::with_stack(|| {
        let (Some(javac_tool), Some(java)) =
            (kit::tool("JAVAC", "javac"), kit::tool("JAVA", "java"))
        else {
            kit::missing("javac or java");
            return;
        };
        let benchmarks = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../benchmarks/bytes");
        let case = kit::bench_case(&benchmarks);
        let out = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("bench-java");
        let _ = fs::remove_dir_all(&out);
        let mut runtime_sources = Vec::new();
        let runtime_dir =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("runtime/temper-core/src/main/java");
        kit::files_with(&runtime_dir, "java", &mut runtime_sources);
        let runtime = out.join("runtime");
        javac(&javac_tool, "8", None, &runtime, &runtime_sources);
        let library = translate(&kit::program_for(&case, &JAVA.rules), &JAVA).unwrap();
        let std = translate(&kit::std_program(), &JAVA).unwrap();
        let mut sources = written(&out.join("src"), &library);
        sources.extend(written(&out.join("std"), &std));
        sources.push(benchmarks.join("Bench.java"));
        let classes = out.join("classes");
        javac(&javac_tool, "17", Some(&runtime), &classes, &sources);
        let run = Command::new(java)
            .arg("-cp")
            .arg(env::join_paths([&classes, &runtime]).unwrap())
            .arg("bench.Bench")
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
