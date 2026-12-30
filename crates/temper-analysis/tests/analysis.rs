//! The editor queries in `analysis`: hover, go to definition,
//! completion, and diagnostics' spans, over one settled library.

use temper_analysis::{Analysis, DeclKind, Position, byte_offset};
use temper_frontend::library::{FileId, Level, Library};
use temper_frontend::project::load_imports;
use temper_frontend::settle::settle;
use temper_frontend::sources::Sources;
use temper_syntax::lex::SourceKind;
use temper_syntax::tree::Span;

const MAIN: FileId = FileId(0);

fn analyze(source: &str) -> Analysis<'_> {
    analyze_files(&[("main.temper", source)])
}

/// A library of the files given, `FileId`s in their order.
fn analyze_files(files: &[(&str, &str)]) -> Analysis<'static> {
    let mut library = Library::new();
    for (path, source) in files {
        library.add_file(path, source, SourceKind::Standalone);
    }
    load_imports(&Sources::memory(&[]), &mut library);
    Analysis::new(settle(library))
}

/// The byte offset of the `nth` (from 0) `needle` in `source`, plus `ahead`.
fn at(source: &str, needle: &str, nth: usize, ahead: u32) -> u32 {
    let (i, _) = source.match_indices(needle).nth(nth).expect(needle);
    i as u32 + ahead
}

const STACK: &str = r#"
/** A last-in, first-out stack. */
export class Stack<T> {
  private items: ListBuilder<T> = new ListBuilder<T>();

  /** Adds an item on top. */
  public push(item: T): Void { items.add(item); }

  public get size(): Int { items.length }
}

/** Doubles `n`. */
export let twice(n: Int, extra: Int = 0): Int { n * 2 + extra }

var count = 0;
let stack = new Stack<String>();
stack.push("a");
count = twice(stack.size);
let label = "n: ${count.toString()}";
"#;

#[test]
fn hover_on_a_local() {
    let a = analyze(STACK);
    let h = a.hover(MAIN, at(STACK, "stack.push", 0, 2)).unwrap();
    assert_eq!(h.name.as_deref(), Some("stack"));
    assert_eq!(h.kind, Some(DeclKind::Let));
    assert_eq!(h.ty.as_deref(), Some("Stack<String>"));
    let start = at(STACK, "stack.push", 0, 0);
    assert_eq!((h.span.start, h.span.end), (start, start + 5));

    let h = a.hover(MAIN, at(STACK, "count =", 1, 1)).unwrap();
    assert_eq!(h.kind, Some(DeclKind::Var));
    assert_eq!(h.ty.as_deref(), Some("Int32"));
}

/// Null has no type of its own (notes/typing.md, "Null"): hover shows
/// the nullable type its place wants, and never a `Null` type.
#[test]
fn hover_on_null_shows_its_place() {
    let source = r#"let a: Int? = null;
let f(s: String?): Void {}
f(null);
let g(): Boolean? { null }
let x: String? = "x";
let c = x == null;
let xs: List<Int?> = [1, null];
class Box(public v: Float64?) {}
let b = new Box(null);
let id<T>(t: T): T { t }
let i = id<String?>(null);
"#;
    let a = analyze(source);
    for (nth, ty) in [
        (0, "Int32?"),
        (1, "String?"),
        (2, "Boolean?"),
        (3, "String?"),
        (4, "Int32?"),
        (5, "Float64?"),
        (6, "String?"),
    ] {
        let h = a.hover(MAIN, at(source, "null", nth, 1)).unwrap();
        assert_eq!(h.name.as_deref(), Some("null"), "null {nth}");
        assert_eq!(h.ty.as_deref(), Some(ty), "null {nth}");
    }
}

/// Hover never shows null's internal type (`Never?`), nor a `Null`,
/// for a null in any place, annotated or not, nor for what's declared
/// with only null (an error), in functions and classes too.
#[test]
fn hover_on_null_never_shows_never() {
    let source = r#"class Box(public v: String?) {}
let take(s: String?): String { s ?? "none" }
let give(c: Boolean): Int? { if (c) { 1 } else { null } }
let back(): String? { return null }
let id<T>(x: T): T { x }
let or<T>(x: T?, d: T): T { x ?? d }
let n: Int? = null;
var m: Int? = 1;
m = null;
let xs: List<Int?> = [1, null];
let ys = [null, 2];
let b = new Box(null);
let g: String? = id<String?>(null);
let h: Int? = give(true) ?? null;
let e = if (n == null) { 1 } else { null };
let k = give(true) ?? null;
let o = or(null, 3);
let a = null;
let f(): Void { let z = null; console.log("${z == null}"); }
class C { public var x = null; }
"#;
    let a = analyze(source);
    // Each null's type is the place's, or none where no place gives one
    // (`?`, as typing has no type, for a declaration of only null).
    let mut shown = Vec::new();
    for nth in 0..source.matches("null").count() {
        let h = a.hover(MAIN, at(source, "null", nth, 1)).unwrap();
        shown.push(h.ty);
    }
    let some = |t: &str| Some(t.to_string());
    let expected = [
        some("Int32?"),  // give's else
        some("String?"), // return
        some("Int32?"),  // n
        some("Int32?"),  // m = null
        some("Int32?"),  // [1, null] for a List<Int?>
        None,            // [null, 2]
        some("String?"), // new Box(null)
        some("String?"), // id<String?>(null)
        None,            // ?? null for an Int?
        some("Int32?"),  // n == null
        None,            // e's else
        None,            // k's ?? null
        some("Int32?"),  // or(null, 3)
        None,            // let a = null
        None,            // let z = null
        None,            // z == null
        None,            // var x = null
    ];
    assert_eq!(shown, expected);
    for (needle, ty) in [
        ("let a ", "?"),
        ("let z ", "?"),
        ("var x ", "?"),
        ("let e ", "Int32?"),
        ("let k ", "Int32?"),
    ] {
        let h = a.hover(MAIN, at(source, needle, 0, 4)).unwrap();
        assert_eq!(h.ty.as_deref(), Some(ty), "{needle}");
    }
}

#[test]
fn hover_on_a_declaration() {
    let a = analyze(STACK);
    let h = a.hover(MAIN, at(STACK, "count", 0, 0)).unwrap();
    assert_eq!(h.name.as_deref(), Some("count"));
    assert_eq!(h.kind, Some(DeclKind::Var));
    let h = a.hover(MAIN, at(STACK, "Stack<T>", 0, 1)).unwrap();
    assert_eq!(h.kind, Some(DeclKind::Class));
    assert_eq!(h.ty.as_deref(), Some("Stack<T>"));
    assert_eq!(h.doc.as_deref(), Some("A last-in, first-out stack."));
}

#[test]
fn hover_on_a_parameter() {
    let a = analyze(STACK);
    let h = a.hover(MAIN, at(STACK, "n * 2", 0, 0)).unwrap();
    assert_eq!(h.name.as_deref(), Some("n"));
    assert_eq!(h.kind, Some(DeclKind::Parameter));
    assert_eq!(h.ty.as_deref(), Some("Int32"));
    let h = a.hover(MAIN, at(STACK, "add(item)", 0, 5)).unwrap();
    assert_eq!(h.kind, Some(DeclKind::Parameter));
    assert_eq!(h.ty.as_deref(), Some("T"));
}

#[test]
fn hover_on_members() {
    let a = analyze(STACK);
    let h = a.hover(MAIN, at(STACK, "push(\"a\")", 0, 1)).unwrap();
    assert_eq!(h.name.as_deref(), Some("push"));
    assert_eq!(h.kind, Some(DeclKind::Method));
    // On a `Stack<String>`, `T` is `String`.
    assert_eq!(h.ty.as_deref(), Some("push(item: String): Void"));
    assert_eq!(h.doc.as_deref(), Some("Adds an item on top."));
    let h = a.hover(MAIN, at(STACK, "stack.size", 0, 7)).unwrap();
    assert_eq!(h.name.as_deref(), Some("size"));
    assert_eq!(h.kind, Some(DeclKind::Getter));
    let h = a.hover(MAIN, at(STACK, "items.add", 0, 1)).unwrap();
    assert_eq!(h.kind, Some(DeclKind::Field));
    assert_eq!(h.ty.as_deref(), Some("ListBuilder<T>"));
    // A builtin type's member, as core declares it.
    let h = a.hover(MAIN, at(STACK, "toString", 0, 2)).unwrap();
    assert_eq!(h.name.as_deref(), Some("toString"));
    assert_eq!(h.kind, Some(DeclKind::Method));
    assert!(
        h.ty.as_deref().is_some_and(|t| t.starts_with("toString(")),
        "{h:?}"
    );
    // In the class, `items` is still a `ListBuilder<T>`; its `add` takes a `T`.
    let h = a.hover(MAIN, at(STACK, "items.add", 0, 7)).unwrap();
    assert_eq!(h.ty.as_deref(), Some("add(newValue: T, at?: Int32): Void"));
}

#[test]
fn hover_on_a_call() {
    let a = analyze(STACK);
    let h = a.hover(MAIN, at(STACK, "twice(stack", 0, 1)).unwrap();
    assert_eq!(h.kind, Some(DeclKind::Function));
    assert_eq!(
        h.ty.as_deref(),
        Some("twice(n: Int32, extra?: Int32): Int32")
    );
    assert_eq!(h.doc.as_deref(), Some("Doubles `n`."));
    // On the call's parenthesis: the call's type.
    let h = a.hover(MAIN, at(STACK, "twice(stack", 0, 5)).unwrap();
    assert_eq!(h.name, None);
    assert_eq!(h.ty.as_deref(), Some("Int32"));
    // A builtin.
    let h = a.hover(MAIN, at(STACK, "ListBuilder<T>()", 0, 1)).unwrap();
    assert_eq!(h.kind, Some(DeclKind::Builtin));
}

#[test]
fn definitions() {
    let a = analyze(STACK);
    let d = a.definition(MAIN, at(STACK, "stack.push", 0, 1)).unwrap();
    let decl = at(STACK, "stack =", 0, 0);
    assert_eq!((d.file, d.span.start, d.span.end), (MAIN, decl, decl + 5));
    let d = a.definition(MAIN, at(STACK, "push(\"a\")", 0, 0)).unwrap();
    assert_eq!(d.span.start, at(STACK, "push(item", 0, 0));
    let d = a.definition(MAIN, at(STACK, "n * 2", 0, 0)).unwrap();
    assert_eq!(d.span.start, at(STACK, "n: Int", 0, 0));
    assert_eq!(
        a.definition(MAIN, at(STACK, "ListBuilder<T>()", 0, 1)),
        None
    );
}

#[test]
fn completions() {
    let a = analyze(STACK);
    let names: Vec<String> = (a.completions(MAIN, at(STACK, "n * 2", 0, 0)).into_iter())
        .map(|c| c.name)
        .collect();
    for name in ["n", "extra", "twice", "Stack", "console"] {
        assert!(names.contains(&name.to_string()), "{name} in {names:?}");
    }
    assert!(names.iter().position(|n| n == "n") < names.iter().position(|n| n == "console"));

    let source = format!("{STACK}stack.");
    let a = analyze(&source);
    let members = a.completions(MAIN, source.len() as u32);
    let names: Vec<&str> = members.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(names, ["push", "size"]);
    assert_eq!(
        members[0].detail.as_deref(),
        Some("push(item: String): Void")
    );
}

/// Diagnostics' spans as the text they cover.
fn problems(source: &str) -> Vec<(Level, String, &str)> {
    let a = analyze(source);
    (a.diagnostics().into_iter())
        .filter(|p| p.file == MAIN)
        .map(|p| {
            let text = &source[p.span.start as usize..p.span.end as usize];
            (p.level, p.message, text)
        })
        .collect()
}

#[test]
fn diagnostics_are_tight_and_all_there() {
    let source = r#"let f(a: Int): Int { a + "x" }
let g(): Void {
  let y = 1 +;
  zzz(2);
}
let h: String = f(1);
let k = f("s");
let later = f(2) + 1;
"#;
    let found = problems(source);
    let texts: Vec<&str> = found.iter().map(|p| p.2).collect();
    assert!(found.iter().all(|p| p.0 == Level::Error));
    // Parse, settle (an undeclared name), and typing errors, each where
    // it is, and later declarations still typed (keep on trucking).
    assert_eq!(
        texts,
        ["let y = 1 +", "zzz", "\"x\"", "f(1)", "\"s\""],
        "{found:?}"
    );
    let a = analyze(source);
    let h = a.hover(MAIN, at(source, "later", 0, 1)).unwrap();
    assert_eq!(h.ty.as_deref(), Some("Int32"));
}

#[test]
fn diagnostics_past_a_broken_bracket() {
    let source = "export let f(): Int { (1 + 2; }\nlet x: Int = \"s\";\nlet y = f() + 1;\n";
    let found = problems(source);
    assert!(found.len() >= 2, "{found:?}");
    assert!(found.iter().any(|p| p.2 == "\"s\""), "{found:?}");
    let a = analyze(source);
    let h = a.hover(MAIN, at(source, "y =", 0, 0)).unwrap();
    assert_eq!(h.ty.as_deref(), Some("Int32"));
}

#[test]
fn utf16_at_the_boundary() {
    let source = "let s = \"é😀\"; let t = s;";
    let t = at(source, "t =", 0, 0) as usize;
    let p = Position::of(source, t);
    assert_eq!(p.utf16, t - 3);
    assert_eq!(byte_offset(source, p.utf16), t);
    // Inside the surrogate pair: the emoji's start.
    let emoji = source.find('😀').unwrap();
    let pair = Position::of(source, emoji).utf16;
    assert_eq!(byte_offset(source, pair + 1), emoji);
    assert_eq!(byte_offset(source, 10_000), source.len());
}

#[test]
fn getters_show_their_type() {
    let a = analyze(STACK);
    let h = a.hover(MAIN, at(STACK, "stack.size", 0, 7)).unwrap();
    assert_eq!(h.ty.as_deref(), Some("Int32"));
}

/// Completion's names at the end of `STACK` plus `tail`.
fn completed(tail: &str) -> Vec<(String, Option<String>)> {
    let source = format!("{STACK}{tail}");
    let a = analyze(&source);
    (a.completions(MAIN, source.len() as u32).into_iter())
        .map(|c| (c.name, c.detail))
        .collect()
}

fn names_of(found: &[(String, Option<String>)]) -> Vec<&str> {
    found.iter().map(|(n, _)| n.as_str()).collect()
}

#[test]
fn builtin_members_complete() {
    // Builtin types' members, with their type arguments.
    let found = completed("let b = new ListBuilder<String>();\nb.");
    let add = found.iter().find(|(n, _)| n == "add").expect("add");
    assert_eq!(
        add.1.as_deref(),
        Some("add(newValue: String, at?: Int32): Void")
    );
    assert!(names_of(&found).contains(&"length"), "{found:?}");
    let found = completed("let m = new Map<String, Int>([]);\nm.");
    assert!(names_of(&found).contains(&"get"), "{found:?}");
    let found = completed("let t = \"abc\";\nt.");
    assert!(names_of(&found).contains(&"split"), "{found:?}");
    // A builtin type's statics after its name.
    let found = completed("String.");
    assert!(names_of(&found).contains(&"fromCodePoint"), "{found:?}");
    // `console`'s, which core declares a `Console`, alone or before more.
    let log = ("log".to_string(), Some("log(message: String): Void".into()));
    assert_eq!(completed("console."), std::slice::from_ref(&log));
    assert_eq!(completed("console.l"), std::slice::from_ref(&log));
    let source = "console.
let after = 1;
";
    let a = analyze(source);
    let found: Vec<String> = (a.completions(MAIN, 8).into_iter())
        .map(|c| c.name)
        .collect();
    assert_eq!(found, ["log"]);
}

#[test]
fn completion_after_any_expression() {
    // A call's result, a member's, `this`, and a prefix typed.
    let found = completed("let make(): Stack<Int> { new Stack<Int>() }\nmake().");
    assert_eq!(names_of(&found), ["push", "size"]);
    assert_eq!(found[0].1.as_deref(), Some("push(item: Int32): Void"));
    let found = completed("let label2 = label.toString().spl");
    assert!(names_of(&found).contains(&"split"), "{found:?}");
    let source = "class Box(public item: String) {\n  public get size(): Int { this.item.";
    let a = analyze(source);
    let names: Vec<String> = (a.completions(MAIN, source.len() as u32).into_iter())
        .map(|c| c.name)
        .collect();
    assert!(names.iter().any(|n| n == "split"), "{names:?}");
    let source = "class Box(public item: String) {\n  public get size(): Int { this.";
    let a = analyze(source);
    let names: Vec<String> = (a.completions(MAIN, source.len() as u32).into_iter())
        .map(|c| c.name)
        .collect();
    assert!(names.iter().any(|n| n == "item"), "{names:?}");
}

#[test]
fn no_member_spans_just_the_name() {
    // Kotlin spans `s.lenght`; editors underline `lenght`.
    let found = problems("let s = \"abc\";\nlet n = s.lenght;\n");
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].2, "lenght");
}

const SHAPES: &str = r#"let { Regex } = import("std/regex");
class Point(public x: Int, public y: Int) {}
let origin: Point = { x: 0, y: 0 };
let make(x: Int): Point { { x, y: 1 } }
let far = new Point(10, origin.x);
let pattern = new Regex("a");
"#;

#[test]
fn definition_into_std() {
    // std's declarations are in the library's files.
    let a = analyze(SHAPES);
    let d = a.definition(MAIN, at(SHAPES, "Regex(", 0, 1)).unwrap();
    assert!(a.is_std(d.file), "{d:?}");
    let path = &a.settled.library.files[d.file.0 as usize].path;
    assert!(path.starts_with("-std-/regex/"), "{path}");
}

const SHADOWS: &str = "class String(public text: Int) {}
let s = new String(3);
let t = s.text;
";

/// A module's own declaration of a name core declares too, as `String`,
/// is what the name means there, to editors as to typing.
#[test]
fn own_names_shadow_cores() {
    let a = analyze(SHADOWS);
    assert!(a.diagnostics().is_empty(), "{:?}", a.diagnostics());
    let d = a.definition(MAIN, at(SHADOWS, "String(3", 0, 1)).unwrap();
    assert_eq!(
        (d.file, d.span.start),
        (MAIN, at(SHADOWS, "String(public", 0, 0))
    );
    let d = a.definition(MAIN, at(SHADOWS, "s.text", 0, 3)).unwrap();
    assert_eq!(d.span.start, at(SHADOWS, "text: Int", 0, 0));
    let h = a.hover(MAIN, at(SHADOWS, "String(3", 0, 1)).unwrap();
    assert_eq!(h.kind, Some(DeclKind::Class));
    let h = a.hover(MAIN, at(SHADOWS, "t =", 0, 0)).unwrap();
    assert_eq!(h.headline(), "let t: Int32");
}

const CORE_NS: &str = "let core = import(\"core\");
class String(public n: Int) {}
let s: core.String = \"a\";
let m: String = new String(1);
";

/// Core imported as a namespace: `core.String` is core's, which go to
/// definition finds in core, where the module's own `String` is its
/// class; and the namespace goes nowhere, as core is no module.
#[test]
fn core_namespace() {
    let a = analyze(CORE_NS);
    assert!(a.diagnostics().is_empty(), "{:?}", a.diagnostics());
    let d = a
        .core_definition(MAIN, at(CORE_NS, "core.String", 0, 6))
        .unwrap();
    assert_eq!(
        &d.source[d.span.start as usize..d.span.end as usize],
        "String"
    );
    assert_eq!(a.definition(MAIN, at(CORE_NS, "core.String", 0, 6)), None);
    let h = a.hover(MAIN, at(CORE_NS, "core.String", 0, 6)).unwrap();
    assert_eq!(h.kind, Some(DeclKind::Builtin));
    let h = a.hover(MAIN, at(CORE_NS, "core.String", 0, 1)).unwrap();
    assert_eq!(h.headline(), "let core = import(\"core\")");
    assert_eq!(a.definition(MAIN, at(CORE_NS, "core.String", 0, 1)), None);
    let d = a.definition(MAIN, at(CORE_NS, "String(1", 0, 1)).unwrap();
    assert_eq!(d.span.start, at(CORE_NS, "String(public", 0, 0));
    assert_eq!(a.core_definition(MAIN, at(CORE_NS, "String(1", 0, 1)), None);
}

const SPACES: &str = r#"let rx = import("std/regex");
let pattern: rx.Regex = new rx.Regex(rx.Dot);
let found = pattern.found("a");
"#;

/// A module namespace: hover shows its import, at its declaration and
/// its uses; its members are their exports; go to definition opens its
/// module, or a member's declaration; and completion after `rx.` lists
/// its exports.
#[test]
fn namespaces() {
    let a = analyze(SPACES);
    let text = |span: Span| &SPACES[span.start as usize..span.end as usize];
    for offset in [at(SPACES, "rx =", 0, 0), at(SPACES, "rx.Regex", 0, 1)] {
        let h = a.hover(MAIN, offset).unwrap();
        assert_eq!(h.headline(), "let rx = import(\"std/regex\")");
        assert_eq!(h.kind, Some(DeclKind::Namespace));
        assert_eq!(text(h.span), "rx");
    }
    let h = a.hover(MAIN, at(SPACES, "rx.Regex", 0, 4)).unwrap();
    assert_eq!(h.headline(), "class Regex");
    assert_eq!(text(h.span), "Regex");
    let file_path =
        |d: &temper_analysis::Location| a.settled.library.files[d.file.0 as usize].path.clone();
    let d = a.definition(MAIN, at(SPACES, "rx.Dot", 0, 0)).unwrap();
    assert!(file_path(&d).starts_with("-std-/regex/"), "{d:?}");
    assert_eq!(d.span.start, 0);
    let d = a.definition(MAIN, at(SPACES, "rx.Dot", 0, 4)).unwrap();
    assert!(file_path(&d).starts_with("-std-/regex/"), "{d:?}");
    let std_text = a.settled.library.files[d.file.0 as usize].parsed.source();
    assert_eq!(&std_text[d.span.start as usize..d.span.end as usize], "Dot");

    let source = format!("{SPACES}rx.");
    let a = analyze(&source);
    let found = a.completions(MAIN, source.len() as u32);
    let names: Vec<&str> = found.iter().map(|c| c.name.as_str()).collect();
    for name in ["Regex", "Dot", "oneOrMore", "CodePoints"] {
        assert!(names.contains(&name), "{name} in {names:?}");
    }
    assert!(!names.contains(&"regexRefs"), "{names:?}");

    // After `core.`, core's names, as `core.` reads them: its types and
    // values, not its macros or internals.
    let source = "let core = import(\"core\");\ncore.";
    let a = analyze(source);
    let found = a.completions(MAIN, source.len() as u32);
    let names: Vec<&str> = found.iter().map(|c| c.name.as_str()).collect();
    for name in ["String", "List", "console", "Int"] {
        assert!(names.contains(&name), "{name} in {names:?}");
    }
    for name in ["if", "_listify", "class", "."] {
        assert!(!names.contains(&name), "{name} in {names:?}");
    }
}

#[test]
fn references_across_uses() {
    let a = analyze(STACK);
    let refs = a.references(MAIN, at(STACK, "stack.push", 0, 1), true);
    let starts: Vec<u32> = refs.iter().map(|r| r.span.start).collect();
    assert_eq!(
        starts,
        [
            at(STACK, "stack =", 0, 0),
            at(STACK, "stack.push", 0, 0),
            at(STACK, "stack.size", 0, 0)
        ]
    );
    // Without the declaration; and a method, by its uses after `.`.
    assert_eq!(
        a.references(MAIN, at(STACK, "stack.push", 0, 1), false)
            .len(),
        2
    );
    let refs = a.references(MAIN, at(STACK, "push(item", 0, 1), true);
    let texts: Vec<&str> = (refs.iter())
        .map(|r| &STACK[r.span.start as usize..r.span.end as usize])
        .collect();
    assert_eq!(texts, ["push", "push"]);
    // A field, used bare in its class.
    assert_eq!(a.references(MAIN, at(STACK, "items:", 0, 1), true).len(), 3);
}

#[test]
fn references_across_files() {
    let a = analyze_files(&[
        ("a.temper", "export let shared = 1;\n"),
        ("b.temper", "let b = shared + shared;\n"),
    ]);
    let refs = a.references(FileId(1), 9, true);
    let files: Vec<u32> = refs.iter().map(|r| r.file.0).collect();
    assert_eq!(files, [0, 1, 1]);
    let edits = a.rename(FileId(1), 9, "common").unwrap();
    assert_eq!(edits.len(), 3);
    assert!(edits.iter().all(|e| e.text == "common"));
}

/// The source with the edits made.
fn edited(source: &str, mut edits: Vec<temper_analysis::Edit>) -> String {
    edits.sort_by_key(|e| std::cmp::Reverse(e.span.start));
    let mut out = source.to_string();
    for e in edits {
        out.replace_range(e.span.start as usize..e.span.end as usize, &e.text);
    }
    out
}

#[test]
fn rename() {
    let a = analyze(STACK);
    let (span, name) = a
        .prepare_rename(MAIN, at(STACK, "items.add", 0, 1))
        .unwrap();
    assert_eq!((name.as_str(), span.end - span.start), ("items", 5));
    let edits = a
        .rename(MAIN, at(STACK, "items.add", 0, 1), "elements")
        .unwrap();
    let renamed = edited(STACK, edits);
    assert!(
        renamed.contains("private elements: ListBuilder<T>"),
        "{renamed}"
    );
    assert!(renamed.contains("elements.add(item)") && renamed.contains("{ elements.length }"));
    // Builtins, std, keywords, and what isn't a name are refused.
    assert!(
        a.prepare_rename(MAIN, at(STACK, "ListBuilder<T>()", 0, 1))
            .is_err()
    );
    assert!(a.rename(MAIN, at(STACK, "count", 0, 0), "if").is_err());
    assert!(a.rename(MAIN, at(STACK, "count", 0, 0), "a b").is_err());
    let a = analyze(SHAPES);
    let why = a
        .prepare_rename(MAIN, at(SHAPES, "Regex(", 0, 1))
        .unwrap_err();
    assert!(why.contains("std"), "{why}");
}

#[test]
fn rename_reaches_object_literals() {
    let a = analyze(SHAPES);
    let edits = a
        .rename(MAIN, at(SHAPES, "origin.x", 0, 7), "left")
        .unwrap();
    let renamed = edited(SHAPES, edits);
    assert!(renamed.contains("public left: Int"), "{renamed}");
    assert!(renamed.contains("{ left: 0, y: 0 }"), "{renamed}");
    // Shorthand keeps its value, the parameter `x`.
    assert!(renamed.contains("{ left: x, y: 1 }"), "{renamed}");
    assert!(renamed.contains("origin.left"), "{renamed}");
    assert!(renamed.contains("make(x: Int)"), "{renamed}");
}

/// A spread's `old`, `{ ...p }`, is a use of `p` once, whether its
/// copies read it directly, it's held in a temporary (a `var`), or
/// nothing is copied.
#[test]
fn spreads_reference_old_once() {
    let source = r#"@data class P(public n: Int, public m: Int, public k: Int) {}
let p = new P(1, 2, 3);
var v = p;
let q = { ...p, n: 0 };
let r = { ...p, n: 1, m: 2, k: 3 };
let s = { ...v, n: 4 };
"#;
    let a = analyze(source);
    for (needle, name) in [("...p, n: 0", "p"), ("...p, n: 1", "p"), ("...v", "v")] {
        let h = a.hover(MAIN, at(source, needle, 0, 3)).unwrap();
        assert_eq!(h.name.as_deref(), Some(name), "{needle}");
        assert_eq!(h.ty.as_deref(), Some("P"), "{needle}");
    }
    let refs = a.references(MAIN, at(source, "...p", 0, 3), true);
    let starts: Vec<u32> = refs.iter().map(|r| r.span.start).collect();
    assert_eq!(
        starts,
        [
            at(source, "p =", 0, 0),
            at(source, "p;", 0, 0),
            at(source, "...p", 0, 3),
            at(source, "...p", 1, 3)
        ]
    );
    let refs = a.references(MAIN, at(source, "...v", 0, 3), true);
    assert_eq!(refs.len(), 2);
    let edits = a.rename(MAIN, at(source, "...p", 1, 3), "old").unwrap();
    let renamed = edited(source, edits);
    assert!(renamed.contains("let old = new P"), "{renamed}");
    assert!(renamed.contains("var v = old;"), "{renamed}");
    assert!(renamed.contains("{ ...old, n: 0 }"), "{renamed}");
    assert!(
        renamed.contains("{ ...old, n: 1, m: 2, k: 3 }"),
        "{renamed}"
    );
}

#[test]
fn document_symbols() {
    let a = analyze(STACK);
    let symbols = a.document_symbols(MAIN);
    let names: Vec<&str> = symbols.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["Stack", "twice", "count", "stack", "label"]);
    let stack = &symbols[0];
    assert_eq!(stack.kind, DeclKind::Class);
    let members: Vec<(&str, DeclKind)> = (stack.children.iter())
        .map(|s| (s.name.as_str(), s.kind))
        .collect();
    assert_eq!(
        members,
        [
            ("items", DeclKind::Field),
            ("push", DeclKind::Method),
            ("size", DeclKind::Getter)
        ]
    );
    let twice = &symbols[1];
    assert_eq!(
        twice.detail.as_deref(),
        Some("twice(n: Int32, extra?: Int32): Int32")
    );
    let name = at(STACK, "twice(n", 0, 0);
    assert_eq!(
        twice.selection,
        Span {
            start: name,
            end: name + 5
        }
    );
    assert!(
        twice.span.start < name && twice.span.end > name + 20,
        "{twice:?}"
    );
}

#[test]
fn signature_help() {
    let source = format!("{STACK}let z = twice(1, ");
    let a = analyze(&source);
    let help = a.signature_help(MAIN, source.len() as u32).unwrap();
    assert_eq!(help.label, "twice(n: Int32, extra?: Int32): Int32");
    assert_eq!(help.params, ["n: Int32", "extra?: Int32"]);
    assert_eq!(help.active, 1);
    assert_eq!(help.doc.as_deref(), Some("Doubles `n`."));
    // A method on a generic receiver, inside nested brackets.
    let source = format!("{STACK}stack.push([1, 2].length.toString(");
    let a = analyze(&source);
    let help = a.signature_help(
        MAIN,
        (source.len() - "[1, 2].length.toString(".len()) as u32,
    );
    assert_eq!(help.unwrap().label, "push(item: String): Void");
    // A builtin's, and a constructor's.
    let source = format!("{STACK}let b = new ListBuilder<Int>();\nb.add(1, ");
    let a = analyze(&source);
    let help = a.signature_help(MAIN, source.len() as u32).unwrap();
    assert_eq!(help.params, ["newValue: Int32", "at?: Int32"]);
    assert_eq!(help.active, 1);
    let a = analyze(SHAPES);
    let help = a
        .signature_help(MAIN, at(SHAPES, "10, origin", 0, 4))
        .unwrap();
    assert_eq!(help.label, "Point(x: Int32, y: Int32)");
    assert_eq!(help.active, 1);
    // Not in a call, or in a string.
    assert_eq!(a.signature_help(MAIN, at(SHAPES, "far", 0, 0)), None);
    assert_eq!(a.signature_help(MAIN, at(SHAPES, "\"a\"", 0, 1)), None);
}

/// A module's own `hello` and `Foo` beat those a wildcard import
/// brings, before or after it, for editors as for the compiler: signature
/// help, members after `Foo.`, and completion's kinds and types all see
/// the module's own.
#[test]
fn own_names_beat_wildcard_imports() {
    let m = "export let hello(fromM: Int): String { \"m\" }\n\
             export class Foo() { public static mStatic(): Int { 1 } }\n";
    let own = "let hello(own: String): String { own }\n\
               class Foo() { public static ownStatic(): Int { 2 } }\n";
    let wild = "let { ... } = import(\"../m\");\n";
    let uses = "let x = hello(\"a\");\nlet y = Foo.ownStatic();\nconsole.log(x);\n";
    for n in [format!("{own}{wild}{uses}"), format!("{wild}{own}{uses}")] {
        let a = analyze_files(&[("m/m.temper", m), ("n/n.temper", &n)]);
        let errors: Vec<String> = (a.settled.library.diagnostics.iter())
            .filter(|d| d.level == Level::Error)
            .map(|d| d.message.text())
            .collect();
        assert_eq!(errors, Vec::<String>::new(), "{n}");
        let file = FileId(1);
        let help = a.signature_help(file, at(&n, "hello(\"a", 0, 6));
        assert_eq!(
            help.map(|h| h.label),
            Some("hello(own: String): String".to_string()),
            "{n}"
        );
        let members = a.completions(file, at(&n, "Foo.ownStatic", 0, 4));
        let members: Vec<&str> = members.iter().map(|c| c.name.as_str()).collect();
        assert!(members.contains(&"ownStatic"), "{members:?} {n}");
        assert!(!members.contains(&"mStatic"), "{members:?} {n}");
        let found = a.completions(file, at(&n, "console.log(x)", 0, 12));
        let of = |name: &str| {
            let c = found.iter().find(|c| c.name == name).expect(name);
            (c.kind, c.detail.clone())
        };
        assert_eq!(
            of("hello"),
            (
                DeclKind::Function,
                Some("hello(own: String): String".to_string())
            ),
            "{n}"
        );
        assert_eq!(of("Foo").0, DeclKind::Class, "{n}");
    }
}

#[test]
fn object_literal_keys_complete() {
    let names = |source: &str| -> Vec<String> {
        let a = analyze(source);
        let offset = source.find('|').unwrap();
        let source = source.replace('|', "");
        let a2 = analyze(&source);
        drop(a);
        (a2.completions(MAIN, offset as u32).into_iter())
            .map(|c| c.name)
            .collect()
    };
    let class = "class Person(public name: String, public age: Int) {}\n";
    assert_eq!(
        names(&format!("{class}let p: Person = {{ na| }};\n")),
        ["name", "age"]
    );
    assert_eq!(
        names(&format!("{class}let p: Person = {{ name: \"a\", | }};\n")),
        ["age"]
    );
    let call = format!("{class}let greet(p: Person): String {{ p.name }}\nlet s = greet({{ |");
    assert_eq!(names(&call), ["name", "age"]);
    // A value's place, not a key's: names in scope.
    let value = names(&format!("{class}let p: Person = {{ name: | }};\n"));
    assert!(value.contains(&"console".to_string()), "{value:?}");
}

const BUILTINS: &str = r#"
let names: ListBuilder<String> = new ListBuilder<String>();
names.add("a");
let frozen: List<String> = names.toList();
let empty = frozen.isEmpty;
let count = frozen.length;
let blank = "".isEmpty;
let letter = String.fromCodePoint(97);
ignore(count);
console.log("hi");
if (blank) { panic(); }
"#;

/// Where core declares a builtin at the `nth` `needle` in [`BUILTINS`],
/// `ahead` bytes in, as the line in core and the name there.
fn core_at(a: &Analysis, needle: &str, nth: usize, ahead: u32) -> Option<(String, String)> {
    let d = a.core_definition(MAIN, at(BUILTINS, needle, nth, ahead))?;
    let source = temper_frontend::corelib::SOURCES
        .iter()
        .find(|(p, _)| *p == d.path);
    assert_eq!(source.map(|(_, text)| *text), Some(d.source));
    let name = &d.source[d.span.start as usize..d.span.end as usize];
    let line_start = d.source[..d.span.start as usize]
        .rfind('\n')
        .map_or(0, |i| i + 1);
    let line_end = d.source[line_start..]
        .find('\n')
        .map_or(d.source.len(), |i| line_start + i);
    Some((
        d.source[line_start..line_end].trim().to_string(),
        name.to_string(),
    ))
}

#[test]
fn definition_into_core() {
    let a = analyze(BUILTINS);
    let found = |needle, nth, ahead| core_at(&a, needle, nth, ahead).unwrap();
    // A builtin type.
    let (line, name) = found("ListBuilder<String>", 0, 1);
    assert_eq!(name, "ListBuilder");
    assert!(line.starts_with("export class ListBuilder<T>"), "{line}");
    // A method, through a generic receiver.
    let (line, name) = found("add(\"a\")", 0, 0);
    assert_eq!(name, "add");
    assert!(line.starts_with("public add(newValue: T"), "{line}");
    // A getter on List<String>, its own, and one its supertype declares.
    let (line, _) = found("length;", 0, 0);
    assert_eq!(line, "public get length(): Int;");
    let isempty_list = core_at(&a, "isEmpty;", 0, 0).unwrap().0;
    assert_eq!(
        isempty_list,
        "public get isEmpty(): Boolean { length == 0 }"
    );
    // String's own, and a static after the type's name.
    let (line, _) = found("isEmpty;", 1, 0);
    assert!(
        line.starts_with("public get isEmpty(): Boolean { this"),
        "{line}"
    );
    let (line, _) = found("fromCodePoint", 0, 0);
    assert!(line.starts_with("public static fromCodePoint("), "{line}");
    // Builtin functions and values, and a member of `console`.
    let (line, _) = found("ignore(", 0, 0);
    assert!(
        line.starts_with("export let ignore(value: AnyValue)"),
        "{line}"
    );
    let (line, _) = found("log(", 0, 0);
    assert_eq!(line, "public log(message: String): Void;");
    let (line, _) = found("console.", 0, 0);
    assert!(line.starts_with("export let console: Console"), "{line}");
    // What only a bodiless `@connected` declaration documents, as `panic`.
    let (line, _) = found("panic", 0, 0);
    assert_eq!(line, "export let panic;");
    // Nothing for what's not a builtin.
    assert_eq!(core_at(&a, "count);", 0, 0), None);
    assert_eq!(a.definition(MAIN, at(BUILTINS, "add(\"a\")", 0, 0)), None);
}

#[test]
fn hover_core_docs() {
    let a = analyze(BUILTINS);
    let doc = |needle, nth, ahead| a.hover(MAIN, at(BUILTINS, needle, nth, ahead)).unwrap().doc;
    let length = doc("length;", 0, 0).unwrap();
    assert!(length.starts_with("The *length* of a listed"), "{length}");
    assert_eq!(
        doc("add(\"a\")", 0, 0).as_deref(),
        Some("Panics for `at` less than 0 or greater than `length`.")
    );
    let list = doc("List<String>", 0, 0).unwrap();
    assert!(list.contains("immutable"), "{list}");
    assert_eq!(
        doc("log(", 0, 0).as_deref(),
        Some("Log a message at default informational level to this console.")
    );
    let log = a.hover(MAIN, at(BUILTINS, "log(", 0, 0)).unwrap();
    assert_eq!(log.headline(), "method log(message: String): Void");
    assert!(doc("ignore(", 0, 0).is_some());
    assert!(doc("fromCodePoint", 0, 0).is_some());
    assert_eq!(
        doc("isEmpty;", 0, 0).as_deref(),
        Some("True if this contains no elements.")
    );
    // Doc lines lose their leading `*`, as user declarations' do.
    let console = doc("console.", 0, 0).unwrap();
    assert!(
        console.starts_with("`console` is the global default `Console` instance."),
        "{console}"
    );
    assert!(!console.contains("\n*"), "{console}");
    // Core's docs-site directives go: included snippets, and links to
    // them keep their text.
    let typed = analyze(TYPED);
    let string = typed
        .hover(MAIN, at(TYPED, "String, box", 0, 0))
        .unwrap()
        .doc;
    let string = string.unwrap();
    assert!(
        string.starts_with("*String* is a chunk of textual content.\n\nTo"),
        "{string}"
    );
    assert!(
        !string.contains('⎀') && !string.contains("snippet/"),
        "{string}"
    );
    assert!(
        string.contains("documentation for string indices to see"),
        "{string}"
    );
    assert!(!string.contains("\n\n\n"), "{string}");
    let int = typed
        .hover(MAIN, at(TYPED, "Int { 1", 0, 0))
        .unwrap()
        .doc
        .unwrap();
    assert!(!int.contains('⎀') && !int.ends_with('\n'), "{int}");
    // A bare link names what it links to.
    let source = "let e = empty();\nlet f(g: Generator<Int>): Void {}\n";
    let a = analyze(source);
    let doc = |needle| a.hover(MAIN, at(source, needle, 0, 0)).unwrap().doc;
    assert_eq!(
        doc("empty").as_deref(),
        Some("`empty` gives the *Empty* value.")
    );
    let generator = doc("Generator").unwrap();
    assert!(
        generator.contains("\n`Generator.next` method."),
        "{generator}"
    );
}

const TYPED: &str = r#"
class Box<T> {
  public value: T;
  public put(item: T): Void { value = item; }
  public get size(): Int { 1 }
}
let greet(name: String, box: Box<String>): String { name }
let each(f: Consumer<Int>): Void { f(1) }
each { (n: Int): Void => console.log(n.toString()) }
let keyed(m: Map<String, Int>): Boolean { m.isEmpty }
"#;

/// Hover's headline at the `nth` `needle` in [`TYPED`], `ahead` bytes in.
fn typed_headline(a: &Analysis, needle: &str, nth: usize, ahead: u32) -> String {
    let h = a.hover(MAIN, at(TYPED, needle, nth, ahead));
    h.map(|h| h.headline()).unwrap_or_default()
}

#[test]
fn hover_on_types_in_signatures() {
    let a = analyze(TYPED);
    let shown = |needle, nth, ahead| typed_headline(&a, needle, nth, ahead);
    // Parameters' and results' types, builtin or declared.
    assert_eq!(shown("String, box", 0, 0), "builtin String");
    assert_eq!(shown("String { name", 0, 2), "builtin String");
    assert_eq!(shown("Box<String>)", 0, 1), "class Box<T>");
    assert_eq!(shown("T): Void", 0, 0), "type parameter T");
    assert_eq!(shown("Void { value", 0, 0), "builtin Void");
    // An alias shows what it aliases, and its doc.
    assert_eq!(shown("Int { 1", 0, 0), "builtin Int: Int32");
    let int = a.hover(MAIN, at(TYPED, "Int { 1", 0, 0)).unwrap();
    assert!(int.doc.is_some_and(|d| d.contains("*Int32*")));
    // A `@fun` interface's type and its argument, and a block's
    // parameters and result.
    assert_eq!(shown("Consumer<Int>", 0, 0), "builtin Consumer<T>");
    assert_eq!(shown("Int>): Void", 0, 0), "builtin Int: Int32");
    assert_eq!(shown("Int): Void =>", 0, 0), "builtin Int: Int32");
    assert_eq!(shown("Void =>", 0, 0), "builtin Void");
    // A generic builtin, with core's type parameters.
    assert_eq!(shown("Map<", 0, 0), "builtin Map<K, V>");
    assert_eq!(shown("Boolean", 0, 0), "builtin Boolean");
}

#[test]
fn definitions_and_references_from_signatures() {
    let a = analyze(TYPED);
    let d = a.definition(MAIN, at(TYPED, "Box<String>)", 0, 0)).unwrap();
    assert_eq!(d.span.start, at(TYPED, "Box<T>", 0, 0));
    let d = a.definition(MAIN, at(TYPED, "T): Void", 0, 0)).unwrap();
    assert_eq!(d.span.start, at(TYPED, "T>", 0, 0));
    let core = a
        .core_definition(MAIN, at(TYPED, "String { name", 0, 2))
        .unwrap();
    assert_eq!(&core.source[core.span.start as usize..][..6], "String");
    // `T`'s uses: the field's type and the parameter's.
    let uses = a.references(MAIN, at(TYPED, "T>", 0, 0), false);
    let starts: Vec<u32> = uses.iter().map(|l| l.span.start).collect();
    assert_eq!(starts, [at(TYPED, "T;", 0, 0), at(TYPED, "T): Void", 0, 0)]);
}

/// Each builtin but the types, by name, used: a source, and the text
/// whose start hover and go to definition ask about. Those core leaves
/// undeclared, [`UNDECLARED`], too, for hover's fallback.
const BUILTIN_USES: &[(&str, &str, &str)] = &[
    ("let", "let x = 1;", "let"),
    ("@", "@connected let f(): Int { 1 }", "@"),
    ("fn", "let f = fn (x: Int): Int { x };", "fn"),
    ("if", "if (true) { ignore(1); }", "if"),
    ("while", "while (false) { ignore(1); }", "while"),
    ("for", "for (let x of [1]) { ignore(x); }", "for"),
    ("do", "do { ignore(1); }", "do"),
    ("return", "let f(): Int { return 1; }", "return"),
    ("break", "while (true) { break; }", "break"),
    ("continue", "while (false) { continue; }", "continue"),
    (
        "bubble",
        "let f(): Int throws Bubble { bubble() }",
        "bubble",
    ),
    ("=", "var x = 1; x = 2;", "= 2"),
    ("&&", "let b = true && false;", "&&"),
    ("||", "let b = true || false;", "||"),
    (
        "orelse",
        "let f(): Int throws Bubble { bubble() }\nlet y = f() orelse 0;",
        "orelse",
    ),
    (
        "when",
        "let w = when (1) { 1 -> \"a\"; else -> \"b\" };",
        "when",
    ),
    ("??", "let n: Int? = null; let m = n ?? 1;", "??"),
    ("?.", "let s: String? = null; let l = s?.isEmpty;", "?."),
    ("class", "class C {}", "class"),
    ("interface", "interface I {}", "interface"),
    ("import", "let { x } = import(\"./nope\");", "import"),
    ("test", "test(\"t\") { assert(true); }", "test"),
    ("assert", "test(\"t\") { assert(true); }", "assert"),
    (
        "yield",
        "let g = fn (): GeneratorResult<Int> extends GeneratorFn { yield(1); };",
        "yield",
    ),
    (
        "await",
        "let a = new PromiseBuilder<Int>();\nasync { (): GeneratorResult<Empty> extends GeneratorFn =>\n  let x = await a.promise orelse -1;\n}",
        "await",
    ),
    ("+", "let a = 1 + 2;", "+"),
    ("-", "let a = 1 - 2;", "-"),
    ("*", "let a = 1 * 2;", "*"),
    ("/", "let a = 1 / 2 orelse 0;", "/"),
    ("%", "let a = 1 % 2 orelse 0;", "%"),
    ("**", "let a = 1.0 ** 2.0;", "**"),
    ("<", "let a = 1 < 2;", "<"),
    ("<=", "let a = 1 <= 2;", "<="),
    (">", "let a = 1 > 2;", ">"),
    (">=", "let a = 1 >= 2;", ">="),
    ("==", "let a = 1 == 2;", "=="),
    ("!=", "let a = 1 != 2;", "!="),
    ("===", "let a = 1 === 2;", "==="),
    ("!==", "let a = 1 !== 2;", "!=="),
    ("!", "let a = !true;", "!"),
    ("&", "let a = 1 & 2;", "&"),
    ("|", "let a = 1 | 2;", "|"),
    ("^", "let a = 1 ^ 2;", "^"),
    ("<<", "let a = 1 << 2;", "<<"),
    (">>", "let a = 1 >> 2;", ">>"),
    (">>>", "let a = 1 >>> 2;", ">>>"),
    ("~", "let a = ~1;", "~"),
    ("panic", "let f(): Int { panic() }", "panic"),
    (".", "let a = \"x\".isEmpty;", "."),
    ("[]", "let a = [1][0];", "[0"),
    ("throws", "let f(): Int throws Bubble { 1 }", "throws"),
    ("?", "let a: Int? = null;", "?"),
    ("new", "let a = new ListBuilder<Int>();", "new"),
    ("as", "let a = (1 as Int) orelse 0;", "as"),
    ("is", "let a = 1 is Int;", "is"),
    ("<=>", "let a = 1 <=> 2;", "<=>"),
    ("ignore", "ignore(1);", "ignore"),
    ("char", "let a = char'a';", "char"),
    ("raw", "let a = raw\"a\\b\";", "raw"),
    ("empty", "let a = empty();", "empty"),
    ("doPure", "let a = doPure { (): Int => 1 };", "doPure"),
    ("doneResult", "let a = doneResult<Int>();", "doneResult"),
    ("getConsole", "let a = getConsole(\"mine\");", "getConsole"),
    (
        "async",
        "async { (): GeneratorResult<Empty> extends GeneratorFn => ignore(1); }",
        "async",
    ),
    ("rgx", "let a = rgx\"a\";", "rgx"),
    (
        "provideService",
        "interface I {} class C extends I {} provideService(I) { new C() }",
        "provideService",
    ),
    ("cat", "let n = 1; let a = \"a${n}\";", "${"),
    ("list", "let a = [1, 2];", "["),
    ("<>", "let a = new ListBuilder<Int>();", "<"),
    ("true", "let a = true;", "true"),
    ("false", "let a = false;", "false"),
    ("null", "let a: Int? = null;", "null"),
    ("void", "let f(): Void { void }", "void"),
    ("console", "console.log(\"a\");", "console"),
    ("NaN", "let a = NaN;", "NaN"),
    ("Infinity", "let a = Infinity;", "Infinity"),
];

/// The builtins core leaves undeclared, and why: operators wait on the
/// operator design, and jumps are syntax, neither values nor macros.
const UNDECLARED: &[(&str, &str)] = &[
    ("=", "operator"),
    ("&&", "operator"),
    ("||", "operator"),
    ("??", "operator"),
    ("?.", "operator"),
    ("@", "operator"),
    ("+", "operator"),
    ("-", "operator"),
    ("*", "operator"),
    ("/", "operator"),
    ("%", "operator"),
    ("**", "operator"),
    ("<", "operator"),
    ("<=", "operator"),
    (">", "operator"),
    (">=", "operator"),
    ("==", "operator"),
    ("!=", "operator"),
    ("===", "operator"),
    ("!==", "operator"),
    ("!", "operator"),
    ("&", "operator"),
    ("|", "operator"),
    ("^", "operator"),
    ("<<", "operator"),
    (">>", "operator"),
    (">>>", "operator"),
    ("~", "operator"),
    ("<=>", "operator"),
    (".", "operator"),
    ("[]", "operator"),
    ("?", "operator"),
    ("<>", "operator"),
    ("new", "operator"),
    ("as", "operator"),
    ("is", "operator"),
    ("throws", "operator"),
    ("list", "operator: `[a, b]`, with no name to write"),
    ("cat", "operator: interpolation, with no name to write"),
    ("return", "jump"),
    ("break", "jump"),
    ("continue", "jump"),
];

/// Each builtin core declares has docs and a definition there; the
/// others, [`UNDECLARED`], have neither, and hover still shows no `: ?`.
#[test]
fn every_builtin_has_core_docs() {
    use temper_frontend::builtins::{BUILTINS, TYPES};
    use temper_frontend::typing::core_declaration;
    // Builtins that aren't in `BUILTINS` by name, as the tree names them:
    // `"${a}"`'s `cat`, `[a]`'s `list`, and `List<T>`'s `<>`.
    let mut names: Vec<&str> = BUILTINS.iter().map(|(n, _)| *n).collect();
    names.extend(["cat", "list", "<>"]);
    let mut missing = Vec::new();
    for name in names {
        let Some(&(_, source, needle)) = BUILTIN_USES.iter().find(|(n, _, _)| *n == name) else {
            missing.push(format!("{name}: no use"));
            continue;
        };
        let a = analyze(source);
        let offset = at(source, needle, 0, 0);
        let h = a.hover(MAIN, offset);
        let undeclared = UNDECLARED.iter().any(|(n, _)| *n == name);
        if undeclared {
            if core_declaration(name).is_some() || a.core_definition(MAIN, offset).is_some() {
                missing.push(format!("{name}: declared, but listed as undeclared"));
            }
            if let Some(h) = h.filter(|h| h.headline().ends_with(": ?")) {
                missing.push(format!("{name}: {}", h.headline()));
            }
            continue;
        }
        let h = h.as_ref().filter(|h| h.name.as_deref() == Some(name));
        match h {
            None => missing.push(format!("{name}: hover names something else")),
            Some(h) if h.doc.is_none() || h.headline().ends_with(": ?") => {
                missing.push(format!("{name}: {}", h.headline()))
            }
            Some(_) => {}
        }
        if a.core_definition(MAIN, offset).is_none() {
            missing.push(format!("{name}: no definition"));
        }
    }
    for &t in TYPES {
        let source = format!("let f(x: {t}): Void {{}}");
        let h = analyze(&source).hover(MAIN, at(&source, t, 0, 0));
        if core_declaration(t).is_none() || h.is_none_or(|h| h.doc.is_none()) {
            missing.push(t.to_string());
        }
    }
    assert_eq!(missing, Vec::<String>::new());
}

/// Core's declarations documented in prose, as std's are: hover,
/// signature help, and so the REPL's help show the paragraphs from the
/// one that starts with the declared name; a member's doc comment still
/// wins.
#[test]
fn core_prose_docs() {
    let typed = analyze(TYPED);
    let doc = |source: &str, needle| {
        let a = analyze(source);
        a.hover(MAIN, at(source, needle, 0, 0))
            .unwrap()
            .doc
            .unwrap()
    };
    let list_builder = doc(BUILTINS, "ListBuilder<String>");
    assert!(
        list_builder.starts_with("*ListBuilder* is a random-access, mutable, growable"),
        "{list_builder}"
    );
    // `Int` aliases `Int32`, which documents it.
    let int = typed
        .hover(MAIN, at(TYPED, "Int { 1", 0, 0))
        .unwrap()
        .doc
        .unwrap();
    assert!(int.starts_with("*Int32* is the default"), "{int}");
    assert_eq!(doc(BUILTINS, "ignore("), "Ignore any value.");
    // An extension method's, documented by its function's name.
    let source = "let n = [1, 2].reduceFrom(0, ";
    let help = analyze(source)
        .signature_help(MAIN, source.len() as u32)
        .unwrap();
    let reduce = help.doc.unwrap();
    assert!(
        reduce.starts_with("`listedReduceFrom` (`listed.reduceFrom(…)`) reduces"),
        "{reduce}"
    );
    // A member's doc comment, inside its class's code.
    assert_eq!(
        doc(BUILTINS, "isEmpty;"),
        "True if this contains no elements."
    );
}

/// Core's prose docs carry what follows their naming paragraph up to the
/// declaration: examples as written, with their ✅ and `//!outputs`
/// lines, and link definitions, but no raw HTML.
#[test]
fn hover_core_prose_blocks() {
    let source = r#"let e: Empty? = null;
let { Queue } = import("std/collections");
let d = new Queue<String>();
let b = new StringBuilder();
let f: Float64 = 1.0;
let n: Never<String>? = null;
let i: StringIndex = String.begin;
"#;
    let a = analyze(source);
    let doc = |needle| {
        a.hover(MAIN, at(source, needle, 0, 0))
            .unwrap()
            .doc
            .unwrap()
    };
    for (needle, example) in [
        ("Empty?", "```temper inert\nlet e: Empty? = empty();"),
        (
            "Queue<",
            "```temper inert\nlet { Queue } = import(\"std/collections\");",
        ),
        (
            "StringBuilder(",
            "```temper inert\nlet stringBuilder = new StringBuilder();",
        ),
    ] {
        let doc = doc(needle);
        assert!(doc.contains(example), "{doc}");
        assert!(
            doc.contains("//!outputs") && doc.contains("// ✅\n```"),
            "{doc}"
        );
    }
    let float = doc("Float64 =");
    assert!(float.contains("\n[FP64]: https://"), "{float}");
    let never = doc("Never<");
    assert!(never.contains("\n[bottom type]: https://"), "{never}");
    let index = doc("StringIndex =");
    assert!(
        index.contains("| Glyph | UTF-8") && !index.contains("<t"),
        "{index}"
    );
}

/// A literate library documented in prose, as Kotlin Temper's
/// `.temper.md` convention has it: a paragraph whose first word is a
/// declaration's name, ignoring case, `` ` `` and `*`, documents it,
/// with the paragraphs after it, up to the declaration.
const PROSE: &str = r#"# Squares

Here's how squares work.

`area` is the area of a square.

It's side times side.

```temper
export let area(side: Int): Int { side * side }
```

This paragraph mentions perimeter, but doesn't start with its name.

```temper
export let perimeter(side: Int): Int { side * 4 }
```

Square holds a side.

```temper
export class Square(public side: Int) {
```

**Scaled** makes a bigger square.

```temper
  public scaled(by: Int): Square { new Square(side * by) }
```

`rotated` is documented in prose, but a doc comment wins.

```temper
  /** Turns it. */
  public rotated(): Square { this }
}
let a = area(2);
let s = new Square(3).scaled(2);
let r = s.rotated();
let p = perimeter(1);
```
"#;

fn analyze_md(source: &str) -> Analysis<'_> {
    let mut library = Library::new();
    library.add_file("main.temper.md", source, SourceKind::Markdown);
    load_imports(&Sources::memory(&[]), &mut library);
    Analysis::new(settle(library))
}

#[test]
fn hover_on_prose_docs() {
    let a = analyze_md(PROSE);
    let doc = |needle, nth| {
        let h = a.hover(MAIN, at(PROSE, needle, nth, 0)).unwrap();
        assert_eq!(h.name.as_deref(), Some(needle), "{h:?}");
        h.doc
    };
    let area = Some("`area` is the area of a square.\n\nIt's side times side.");
    // At the declaration and at a use.
    assert_eq!(doc("area", 2).as_deref(), area);
    assert_eq!(doc("area", 3).as_deref(), area);
    // A paragraph that doesn't start with the name isn't its doc.
    assert_eq!(doc("perimeter", 1), None);
    assert_eq!(doc("perimeter", 2), None);
    // A class, and its members, across code blocks.
    assert_eq!(doc("Square", 2).as_deref(), Some("Square holds a side."));
    let scaled = Some("**Scaled** makes a bigger square.");
    assert_eq!(doc("scaled", 0).as_deref(), scaled);
    assert_eq!(doc("scaled", 1).as_deref(), scaled);
    // A doc comment wins over prose.
    assert_eq!(doc("rotated", 1).as_deref(), Some("Turns it."));
    assert_eq!(doc("rotated", 2).as_deref(), Some("Turns it."));
}

#[test]
fn signature_help_shows_prose_docs() {
    let source = PROSE.replace("let p = perimeter(1);", "let z = area(");
    let a = analyze_md(&source);
    let offset = at(&source, "area(\n", 0, 5);
    let help = a.signature_help(MAIN, offset).unwrap();
    assert_eq!(help.label, "area(side: Int32): Int32");
    assert_eq!(
        help.doc.as_deref(),
        Some("`area` is the area of a square.\n\nIt's side times side.")
    );
}

const FUNS: &str = r#"
@fun interface IntOp(x: Int): Int;
let twice(f: IntOp, keep: Predicate<Int>): Int { if (keep(1)) { f(f(1)) } else { 0 } }
"#;

/// Hovering a `@fun` interface's name, a library's or core's, or a value
/// of one shows its `apply`'s shape too, with its parameters' names:
/// `IntOp = fn (x: Int32): Int32`, `Predicate<Int32> = fn (item: Int32):
/// Boolean`.
#[test]
fn hover_shows_fun_interface_shapes() {
    let a = analyze(FUNS);
    let shape = |needle: &str, nth: usize| {
        let h = a.hover(MAIN, at(FUNS, needle, nth, 1)).unwrap();
        (h.headline(), h.shape)
    };
    let (headline, s) = shape("IntOp", 0);
    assert_eq!(
        s.as_deref(),
        Some("IntOp = fn (x: Int32): Int32"),
        "{headline}"
    );
    let (headline, s) = shape("IntOp", 1);
    assert_eq!(
        s.as_deref(),
        Some("IntOp = fn (x: Int32): Int32"),
        "{headline}"
    );
    let (headline, s) = shape("(f: IntOp", 0);
    assert_eq!(
        s.as_deref(),
        Some("IntOp = fn (x: Int32): Int32"),
        "{headline}"
    );
    let (headline, s) = shape("keep:", 0);
    assert_eq!(
        s.as_deref(),
        Some("Predicate<Int32> = fn (item: Int32): Boolean"),
        "{headline}"
    );
    let (headline, s) = shape("Predicate", 0);
    assert_eq!(
        s.as_deref(),
        Some("Predicate<T> = fn (item: T): Boolean"),
        "{headline}"
    );
    // Another type has none.
    let (_, s) = shape("twice", 0);
    assert_eq!(s, None);
}

/// A `let` whose value is a function literal, with a `@fun` interface's
/// type, is a value of that type, not a function: `let inc: IntOp`.
#[test]
fn hover_on_a_fun_interface_valued_let() {
    const INC: &str = r#"
@fun interface IntOp(x: Int): Int;
let inc: IntOp = fn (x: Int): Int { x + 1 };
let two = inc(1);
"#;
    let a = analyze(INC);
    for nth in [0, 1] {
        let h = a.hover(MAIN, at(INC, "inc", nth, 1)).unwrap();
        assert_eq!(h.headline(), "let inc: IntOp", "{nth}");
        assert_eq!(h.shape.as_deref(), Some("IntOp = fn (x: Int32): Int32"));
    }
}

/// A method's parameter has its declared type, even in an interface
/// that nothing uses.
#[test]
fn hover_on_a_parameter_of_an_unused_interface() {
    const UNUSED: &str = r#"
interface Shape { area(z: Int): Int; }
"#;
    let a = analyze(UNUSED);
    let h = a.hover(MAIN, at(UNUSED, "z:", 0, 0)).unwrap();
    assert_eq!(h.headline(), "parameter z: Int32");
}

/// Every client shows a hover from one place: the LSP its Markdown, a
/// code block with the headline and the shape, then the doc; the
/// playground its JSON, every field, with the span the client counts.
#[test]
fn hover_renders_markdown_and_json() {
    const DOCUMENTED: &str =
        "/** Ops on \"ints\". */\n@fun interface IntOp(x: Int): Int;\nlet n: Int = 1;\n";
    let a = analyze(DOCUMENTED);
    let h = a.hover(MAIN, at(DOCUMENTED, "IntOp", 0, 1)).unwrap();
    assert_eq!(
        h.markdown(),
        "```temper\ninterface IntOp\nIntOp = fn (x: Int32): Int32\n```\n\nOps on \"ints\"."
    );
    assert_eq!(
        h.json(3, 8),
        "{\"from\":3,\"to\":8,\"name\":\"IntOp\",\"kind\":\"interface\",\"type\":\"IntOp\",\
         \"doc\":\"Ops on \\\"ints\\\".\",\"shape\":\"IntOp = fn (x: Int32): Int32\"}"
    );
    // Without a shape or a doc, just the headline, and nulls.
    let h = a.hover(MAIN, at(DOCUMENTED, "n:", 0, 0)).unwrap();
    assert_eq!(h.markdown(), "```temper\nlet n: Int32\n```");
    assert_eq!(
        h.json(0, 1),
        "{\"from\":0,\"to\":1,\"name\":\"n\",\"kind\":\"let\",\"type\":\"Int32\",\
         \"doc\":null,\"shape\":null}"
    );
}
