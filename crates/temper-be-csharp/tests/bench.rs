//! RFC 663's `Bytes` benchmarks in C#: `benchmarks/bytes/bytes.temper.md`
//! translated, with std and `TemperLang.Core` beside it, and
//! `benchmarks/bytes/Bench.cs`, a console program for .NET 8 (which runs
//! the libraries' `net6.0` builds) that times it against hand-written C#
//! doing the same work and prints the raw numbers. Ignored, since timings
//! take a while and say nothing pass or fail:
//! `cargo test -p temper-be-csharp --test bench -- --ignored --nocapture`.

use std::path::PathBuf;
use std::process::Command;
use temper_be_csharp::{CSHARP, translate};
use temper_be_testkit as kit;

#[test]
#[ignore]
fn bytes_benchmarks() {
    kit::with_stack(|| {
        let Some(dotnet) = kit::tool("DOTNET", "dotnet") else {
            kit::missing("dotnet");
            return;
        };
        let benchmarks = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../benchmarks/bytes");
        let case = kit::bench_case(&benchmarks);
        let out = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("bench-csharp");
        let library = translate(&kit::program_for(&case, &CSHARP.rules), &CSHARP).unwrap();
        let std = translate(&kit::std_program(), &CSHARP).unwrap();
        for files in [&library, &std] {
            kit::write_files(
                &out,
                files.iter().map(|f| (f.path.as_str(), f.text.as_str())),
            );
        }
        let runtime = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("runtime/temper-core");
        kit::copy_dir(&runtime, &out.join("temper-core"), &["bin", "obj"]);
        let project = (library.iter())
            .map(|f| f.path.as_str())
            .find(|p| p.ends_with(".csproj") && !p.contains("program") && !p.contains("tests"))
            .unwrap();
        let bench = format!(
            "<Project Sdk=\"Microsoft.NET.Sdk\">
  <PropertyGroup>
    <OutputType>Exe</OutputType>
    <TargetFramework>net8.0</TargetFramework>
    <Nullable>enable</Nullable>
    <ImplicitUsings>disable</ImplicitUsings>
  </PropertyGroup>
  <ItemGroup>
    <Compile Include=\"{}\"/>
    <ProjectReference Include=\"../{project}\"/>
  </ItemGroup>
</Project>
",
            benchmarks.join("Bench.cs").display()
        );
        kit::write_if_changed(&out.join("bench/Bench.csproj"), &bench);
        let run = Command::new(dotnet)
            .args(["run", "-c", "Release", "--project"])
            .arg(out.join("bench/Bench.csproj"))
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
