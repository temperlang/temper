//! `temper_tmpl::boundary` on small libraries, each lowered program
//! validated: a library of two modules, an exported function that keeps
//! its `Bytes`, and another module's exported function that passes it what
//! it's given, where each function host code calls copies what it keeps
//! once, in its own wrapper, and the call between the modules goes to the
//! body, copying nothing more, and a function that only reads its `Bytes`
//! gets no wrapper; and what the escape analysis must take as kept: a
//! returned literal, bytes put into a list builder in a field or a module
//! value, given to std, or to a lambda over a list, and kept by an
//! interface's own method; and calls host code may implement, nested, or
//! given a `Bytes?`, which copy their arguments where they are.

use temper_be_testkit::{self as kit, Case};
use temper_tmpl::boundary::{HostMutable, lower};
use temper_tmpl::{Profile, Program, text, validate};

const ROOT: &str = "# Root

    var kept: Bytes = new BytesBuilder().toBytes();

    export let keep(data: Bytes): Void { kept = data; }

    export let size(data: Bytes): Int { data.length }
";

const OTHER: &str = "let { keep } = import(\"..\");

export let pass(data: Bytes): Void { keep(data); }
";

const TABLE: &[HostMutable] = &[HostMutable {
    ty: "core.type Bytes",
    copy_in: "core.bytesFromHost()",
    copy_out: Some("core.bytesToHost()"),
}];

/// `program` lowered, which must change it, validated, as text.
fn lowered(program: &Program) -> String {
    let lowered = lower(program, TABLE).expect("copies to place");
    let written = text::write(&lowered);
    let problems = validate(&lowered, &Profile::full());
    assert!(problems.is_empty(), "{problems:#?}\n{written}");
    written
}

/// How many times lowered text calls `copy`, which its `uses` section
/// declares once.
fn calls(lowered: &str, copy: &str) -> usize {
    lowered
        .matches(&format!("{copy}#"))
        .count()
        .saturating_sub(1)
}

/// A library of one Temper module, lowered ([`lowered`]).
fn lowered_source(name: &str, source: &str) -> String {
    let case = Case::inline(name, &format!("{name}.temper"), source, Vec::new());
    lowered(&kit::program(&case))
}

#[test]
fn calls_between_modules_copy_nothing() {
    kit::with_stack(|| {
        let dir = std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("boundary-modules");
        let case = Case {
            key: "boundary".into(),
            library: "boundary".into(),
            sources: vec![
                (
                    dir.join("boundary.temper.md")
                        .to_string_lossy()
                        .into_owned(),
                    ROOT.into(),
                ),
                (
                    dir.join("other/other.temper")
                        .to_string_lossy()
                        .into_owned(),
                    OTHER.into(),
                ),
            ],
            dir,
            ..Case::inline("boundary", "boundary.temper.md", "", Vec::new())
        };
        let lowered = lowered(&kit::program(&case));
        assert_eq!(calls(&lowered, "bytesFromHost"), 2, "{lowered}");
        assert!(!lowered.contains("bytesToHost#"), "{lowered}");
        assert!(lowered.contains("keepInner#"), "{lowered}");
        assert!(!lowered.contains("sizeInner#"), "{lowered}");
        let other = &lowered[lowered.find("passInner#").expect("pass's body")..];
        let body = &other[..other.find("\n  }\n").unwrap()];
        assert!(body.contains("keepInner#"), "{lowered}");
        assert!(!body.contains("bytesFromHost#"), "{lowered}");
    });
}

/// A bytes literal returned is a constant the module keeps, on backends
/// that hoist it, so it's copied out.
#[test]
fn a_returned_literal_is_copied_out() {
    let program = text::read(
        "tmpl 1 model 1 library magic 0.0.0

uses `temper-core`#1 0.1.0 {
  class Bytes#2 {}
}

module magic#0 {
  export fn magic#3(): Bytes#2 {
    return (bytes(\"8950\")): Bytes#2;
  }

  init {}
}
",
    )
    .unwrap();
    let lowered = lowered(&program);
    assert!(lowered.contains("magicInner#"), "{lowered}");
    assert_eq!(calls(&lowered, "bytesToHost"), 1, "{lowered}");
    // And as the frontend writes it, a module's constant.
    kit::with_stack(|| {
        let lowered = lowered_source("magic", "export let magic(): Bytes { hex\"89 50\" }\n");
        assert_eq!(calls(&lowered, "bytesToHost"), 1, "{lowered}");
    });
}

/// Bytes put into a list builder that a field or a module value holds
/// are kept, so they're copied in.
#[test]
fn what_a_kept_builder_holds_is_copied_in() {
    kit::with_stack(|| {
        let lowered = lowered_source(
            "builders",
            "export class Parts {
  private parts: ListBuilder<Bytes>;
  public constructor() { this.parts = new ListBuilder<Bytes>(); }
  public add(data: Bytes): Void { this.parts.add(data); }
}

let all = new ListBuilder<Bytes>();

export let remember(data: Bytes): Void { all.add(data); }
",
        );
        assert!(lowered.contains("addInner#"), "{lowered}");
        assert!(lowered.contains("rememberInner#"), "{lowered}");
        assert_eq!(calls(&lowered, "bytesFromHost"), 2, "{lowered}");
    });
}

/// Bytes given to another library, std here, may be kept there.
#[test]
fn what_std_is_given_is_copied_in() {
    kit::with_stack(|| {
        let lowered = lowered_source(
            "reading",
            "let { BytesReader } = import(\"std/binary\");

export class Reader {
  private reader: BytesReader;
  public constructor(data: Bytes) { this.reader = new BytesReader(data); }
}
",
        );
        assert_eq!(calls(&lowered, "bytesFromHost"), 1, "{lowered}");
    });
}

/// A lambda that core's `join` runs on a list's elements keeps them, so
/// the list is copied in, element by element.
#[test]
fn what_a_lambda_keeps_of_a_list_is_copied_in() {
    kit::with_stack(|| {
        let lowered = lowered_source(
            "lambdas",
            "var kept: Bytes = new BytesBuilder().toBytes();

export let pick(parts: List<Bytes>): String {
  parts.join(\",\") { (b: Bytes): String => kept = b; \"\" }
}
",
        );
        assert!(lowered.contains(".join#"), "{lowered}");
        assert!(lowered.contains("listedMap#"), "{lowered}");
        assert_eq!(calls(&lowered, "bytesFromHost"), 1, "{lowered}");
    });
}

/// An interface's own method copies in its body, so a class that
/// implements the interface still overrides it, under its name.
#[test]
fn an_interface_method_copies_in_its_body() {
    kit::with_stack(|| {
        let lowered = lowered_source(
            "stores",
            "var kept: Bytes = new BytesBuilder().toBytes();

export interface Store {
  public put(data: Bytes): Void { kept = data; }
}
",
        );
        assert!(!lowered.contains("putInner#"), "{lowered}");
        assert_eq!(calls(&lowered, "bytesFromHost"), 1, "{lowered}");
    });
}

/// A call host code may implement copies out its arguments, one of them
/// another such call's result.
#[test]
fn nested_host_calls_copy_each_argument() {
    kit::with_stack(|| {
        let lowered = lowered_source(
            "shapers",
            "export interface Shaper {
  public take(data: Bytes): Void;
  public transform(data: Bytes): Bytes;
}

export let run(s: Shaper, data: Bytes): Void { s.take(s.transform(data)); }
",
        );
        assert_eq!(calls(&lowered, "bytesToHost"), 2, "{lowered}");
    });
}

/// A `Bytes?` argument is copied where it is, so it runs after the
/// receiver, as written.
#[test]
fn a_nullable_argument_is_copied_in_its_place() {
    kit::with_stack(|| {
        let lowered = lowered_source(
            "order",
            "export interface Sink {
  public take(data: Bytes?): Void;
}

let pick(sink: Sink): Sink { sink }

let data(): Bytes? { null }

export let run(sink: Sink): Void { pick(sink).take(data()); }
",
        );
        let call = (lowered.lines())
            .find(|l| l.contains(".take#"))
            .unwrap_or_else(|| panic!("{lowered}"));
        let (pick, data) = (call.find("pick#"), call.find("= data#"));
        assert!(pick.is_some() && pick < data, "{lowered}");
    });
}
