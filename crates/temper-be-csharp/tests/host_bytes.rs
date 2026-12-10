//! `tests/host/BytesHost.cs`, host code that uses the shared `bytes-host`
//! program as C# code does: it changes the arrays it passed and was given,
//! and an implementation of an exported interface changes what it's given,
//! and the library's bytes stay as they were, where an exported function
//! that keeps nothing gives back the very array it got. A console program
//! for .NET 6, as the library's own build is and as CI installs it; built
//! and run by `dotnet` under `CARGO_TARGET_TMPDIR`.

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use temper_be_csharp::{CSHARP, translate};
use temper_be_testkit::{self as kit, Case};

const EXPECTED: &[&str] = &[
    "Keep 010203",
    "KeepMaybe 090203",
    "Box 090903",
    "Held 090203",
    "HeldIf 090203 True",
    "Box.Bytes 090903",
    "Same True",
    "KeepAll 06,07",
    "Packet.Payload 090909",
    "Sink 090203",
];

#[test]
fn bytes_at_the_boundary() {
    kit::with_stack(|| {
        let Some(dotnet) = kit::tool("DOTNET", "dotnet") else {
            kit::missing("dotnet");
            return;
        };
        let source = kit::programs_dir().join("bytes-host.temper.md");
        let text = fs::read_to_string(&source).unwrap();
        let case = Case {
            dir: kit::programs_dir(),
            ..Case::inline("bytes-host", &source.to_string_lossy(), text, Vec::new())
        };
        let out = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("csharp-host-bytes");
        let library = translate(&kit::program_for(&case, &CSHARP.rules), &CSHARP).unwrap();
        kit::write_files(
            &out,
            library.iter().map(|f| (f.path.as_str(), f.text.as_str())),
        );
        let runtime = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("runtime/temper-core");
        kit::copy_dir(&runtime, &out.join("temper-core"), &["bin", "obj"]);
        let project = (library.iter())
            .map(|f| f.path.as_str())
            .find(|p| p.ends_with(".csproj") && !p.contains("program") && !p.contains("tests"))
            .unwrap();
        let host = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/host/BytesHost.cs");
        let csproj = format!(
            "<Project Sdk=\"Microsoft.NET.Sdk\">
  <PropertyGroup>
    <OutputType>Exe</OutputType>
    <TargetFramework>net6.0</TargetFramework>
    <Nullable>enable</Nullable>
    <ImplicitUsings>disable</ImplicitUsings>
  </PropertyGroup>
  <ItemGroup>
    <Compile Include=\"{}\"/>
    <ProjectReference Include=\"../{project}\"/>
  </ItemGroup>
</Project>
",
            host.display()
        );
        kit::write_if_changed(&out.join("host/Host.csproj"), &csproj);
        let run = Command::new(dotnet)
            .args(["run", "--project"])
            .arg(out.join("host/Host.csproj"))
            .output()
            .unwrap();
        let stdout = kit::printed(&run.stdout);
        let lines: Vec<&str> = stdout.lines().collect();
        assert!(
            run.status.success() && lines.ends_with(EXPECTED),
            "expected the log to end {EXPECTED:?}:\n{stdout}{}",
            String::from_utf8_lossy(&run.stderr)
        );
    });
}
