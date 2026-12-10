//! `tests/host/bytes.cpp`, host code that uses the shared `bytes-host`
//! program as C++ code does: it keeps a non-`const` alias of each vector
//! it passes and changes it, an implementation of an exported interface
//! keeps what it's given, and the library's bytes stay as they were, where
//! an exported function that keeps nothing gives back the very vector it
//! got. Built by `g++` (or `CXX`) with AddressSanitizer and
//! UndefinedBehaviorSanitizer under `CARGO_TARGET_TMPDIR`.

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use temper_be_cpp::{CPP, translate};
use temper_be_testkit::{self as kit, Case};

#[test]
fn bytes_at_the_boundary() {
    kit::with_stack(|| {
        let Some(cxx) = kit::tool("CXX", "g++") else {
            kit::missing("g++");
            return;
        };
        let source = kit::programs_dir().join("bytes-host.temper.md");
        let text = fs::read_to_string(&source).unwrap();
        // What the program logs, its log blocks', before the host's lines.
        let logged: String = (text.split("```log\n").skip(1))
            .filter_map(|block| block.split("```").next())
            .collect();
        let case = Case {
            dir: kit::programs_dir(),
            ..Case::inline("bytes-host", &source.to_string_lossy(), text, Vec::new())
        };
        let out = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("cpp-host-bytes");
        let library = translate(&kit::program_for(&case, &CPP.rules), &CPP).unwrap();
        kit::write_files(
            &out,
            library.iter().map(|f| (f.path.as_str(), f.text.as_str())),
        );
        let sources = (library.iter())
            .filter(|f| f.path.ends_with(".cpp") && !f.path.ends_with("main.cpp"))
            .map(|f| out.join(&f.path));
        let runtime = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("runtime");
        let host = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/host/bytes.cpp");
        let program = out.join("host");
        let build = Command::new(cxx)
            .args(["-std=c++14", "-g", "-pthread"])
            .args([
                "-fsanitize=address,undefined",
                "-fno-sanitize-recover=all",
                "-I",
            ])
            .arg(&runtime)
            .arg("-I")
            .arg(&out)
            .args(sources)
            .arg(host)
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
        assert_eq!(
            kit::printed(&run.stdout),
            format!(
                "{logged}keep 010203\nkeepMaybe 090203\nBox 090903\nsame true\nkeepAll 06,07\nPacket 090909\nSink 090203\n"
            ),
            "{}",
            String::from_utf8_lossy(&run.stderr)
        );
    });
}
