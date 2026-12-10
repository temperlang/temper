//! RFC 663's `Bytes` benchmarks on Lua and LuaJIT:
//! `benchmarks/bytes/bytes.temper.md` translated, with std beside it, and
//! `benchmarks/bytes/bench.lua`, which times it against hand-written Lua
//! doing the same work and prints the raw numbers, on each of `lua` (or
//! `LUA`) and `luajit` (or `LUAJIT`) found. Ignored, since timings take
//! a while and say nothing pass or fail:
//! `cargo test -p temper-be-lua --test bench -- --ignored --nocapture`.

use std::path::PathBuf;
use std::process::Command;
use temper_be_lua::{LUA, translate};
use temper_be_testkit as kit;

#[test]
#[ignore]
fn bytes_benchmarks() {
    kit::with_stack(|| {
        let benchmarks = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../benchmarks/bytes");
        let case = kit::bench_case(&benchmarks);
        let out = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("bench-lua");
        let files = translate(&kit::program_for(&case, &LUA.rules), &LUA).unwrap();
        kit::write_files(
            &out,
            files.iter().map(|f| (f.path.as_str(), f.text.as_str())),
        );
        let std = translate(&kit::std_program(), &LUA).unwrap();
        kit::write_files(&out, std.iter().map(|f| (f.path.as_str(), f.text.as_str())));
        let runtime = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("runtime/temper-core");
        kit::copy_dir(&runtime, &out.join("temper-core"), &[]);
        let luas: Vec<(String, String)> = [("LUA", "lua"), ("LUAJIT", "luajit")]
            .into_iter()
            .filter_map(|(var, name)| kit::tool_with(var, name, "-v"))
            .collect();
        if luas.is_empty() {
            kit::missing("lua or luajit");
        }
        for (lua, version) in luas {
            println!("{}", version.trim());
            let run = Command::new(lua)
                .arg(benchmarks.join("bench.lua"))
                .env("LUA_PATH", "?.lua;?/init.lua")
                .current_dir(&out)
                .output()
                .unwrap();
            print!("{}", String::from_utf8_lossy(&run.stdout));
            assert!(
                run.status.success(),
                "{}",
                String::from_utf8_lossy(&run.stderr)
            );
        }
    });
}
