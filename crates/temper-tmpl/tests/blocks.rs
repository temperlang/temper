//! Denesting blocks ([`temper_tmpl::blocks::denest`]), text in, text
//! out: each rule and flag, a `void` block's value standing alone, a
//! block's value's statements, spans kept, a second run changing
//! nothing, and work linear in the program's size.

use temper_tmpl::blocks::{Rules, denest};
use temper_tmpl::naming::{Case, NamingRules, assign};
use temper_tmpl::{DeclKind, Profile, Program, text, validate};

fn case(_: DeclKind, _: bool) -> Case {
    Case::Keep
}

fn identifier(c: char, first: bool) -> bool {
    c == '_' || c.is_alphabetic() || (!first && c.is_alphanumeric())
}

/// Block-scoped names, as JS's: two locals share one only in blocks that
/// don't nest.
const NAMES: NamingRules = NamingRules {
    reserved: &[],
    member_reserved: &[],
    local_reserved: None,
    case,
    private_prefix: "",
    escape_suffix: "_",
    raw_keywords: &[],
    raw_prefix: "",
    identifier,
    block_scoped: true,
    same_type_shares: false,
    hoists_block_values: false,
    init_literals_avoid_module: false,
    members_prefixed: false,
    fields_apart: false,
    types_apart: false,
    modules_share_names: false,
};

const JOINED: Rules = Rules {
    redeclares: false,
    keep_lets: false,
};

const REDECLARES: Rules = Rules {
    redeclares: true,
    keep_lets: false,
};

const KEEP_LETS: Rules = Rules {
    redeclares: false,
    keep_lets: true,
};

/// A library of one module holding `items`, with an empty init.
fn library(items: &str) -> String {
    format!("tmpl 1 model 1 library denest 0.1.0\n\nmodule denest#0 {{\n{items}\n  init {{}}\n}}\n")
}

/// The program denested by `rules`, as text, checking that it and the
/// input validate, and that denesting it again changes nothing.
fn denested(items: &str, rules: Rules) -> String {
    let program = text::read(&library(items)).unwrap();
    let problems = validate(&program, &Profile::full());
    assert!(problems.is_empty(), "{problems:#?}");
    let Some(out) = run(&program, rules) else {
        return library(items);
    };
    let problems = validate(&out, &Profile::full());
    assert!(problems.is_empty(), "{problems:#?}");
    let again = run(&out, rules);
    assert!(
        again.is_none(),
        "a second run changed\n{}",
        text::write(&again.unwrap())
    );
    text::write(&out)
}

fn run(p: &Program, rules: Rules) -> Option<Program> {
    denest(p, &assign(p, &NAMES), rules)
}

const DEEP: &str = "  fn deep#1(): Int32 {
    var i#2: Int32 = 0;
    {
      i#2 = %Int32.add(i#2, 1);
      {
        i#2 = %Int32.add(i#2, 2);
        {
          i#2 = %Int32.add(i#2, 3);
        }
      }
    }
    {}
    return i#2;
  }
";

/// Blocks without locals, three deep, and an empty one: their statements
/// in their parents', under every flag.
#[test]
fn blocks_without_locals_join() {
    let want = library(
        "  fn deep#1(): Int32 {
    var i#2: Int32 = 0;
    i#2 = %Int32.add(i#2, 1);
    i#2 = %Int32.add(i#2, 2);
    i#2 = %Int32.add(i#2, 3);
    return i#2;
  }
",
    );
    for rules in [JOINED, REDECLARES, KEEP_LETS] {
        assert_eq!(denested(DEEP, rules), want, "{rules:?}");
    }
}

const SIBLINGS: &str = "  fn siblings#1(): Int32 {
    var total#2: Int32 = 0;
    {
      let x#3: Int32 = 1;
      total#2 = %Int32.add(total#2, x#3);
    }
    {
      let x#4: Int32 = 2;
      total#2 = %Int32.add(total#2, x#4);
    }
    {
      let y#5: Int32 = 3;
      total#2 = %Int32.add(total#2, y#5);
    }
    return total#2;
  }
";

/// Sibling blocks whose locals share a name keep their braces; one
/// whose local's name is its function's alone doesn't.
#[test]
fn blocks_with_unique_names_join() {
    let want = library(
        "  fn siblings#1(): Int32 {
    var total#2: Int32 = 0;
    {
      let x#3: Int32 = 1;
      total#2 = %Int32.add(total#2, x#3);
    }
    {
      let x#4: Int32 = 2;
      total#2 = %Int32.add(total#2, x#4);
    }
    let y#5: Int32 = 3;
    total#2 = %Int32.add(total#2, y#5);
    return total#2;
  }
",
    );
    assert_eq!(denested(SIBLINGS, JOINED), want);
}

/// Where names may be declared again, every block joins; where a block's
/// locals keep their own, none with locals does.
#[test]
fn flags_join_all_or_keep_locals() {
    let all = library(
        "  fn siblings#1(): Int32 {
    var total#2: Int32 = 0;
    let x#3: Int32 = 1;
    total#2 = %Int32.add(total#2, x#3);
    let x#4: Int32 = 2;
    total#2 = %Int32.add(total#2, x#4);
    let y#5: Int32 = 3;
    total#2 = %Int32.add(total#2, y#5);
    return total#2;
  }
",
    );
    assert_eq!(denested(SIBLINGS, REDECLARES), all);
    assert_eq!(denested(SIBLINGS, KEEP_LETS), library(SIBLINGS));
}

const ONLY: &str = "  fn only#1(n#2: Int32): Int32 {
    {
      var r#3: Int32 = 0;
      if (%Int32.gt(n#2, 0)) {
        {
          let a#4: Int32 = n#2;
          r#3 = a#4;
        }
      } else {
        {
          let a#5: Int32 = 1;
          r#3 = a#5;
        }
      }
      loop#6: while (%Int32.lt(r#3, 10)) {
        {
          let b#7: Int32 = 2;
          r#3 = %Int32.add(r#3, b#7);
        }
      }
      switch (n#2) {
        case 1 {
          {
            let c#8: Int32 = 3;
            r#3 = c#8;
          }
        }
        default {}
      }
      return r#3;
    }
  }
";

/// A block that's all its parent holds joins it, whatever it declares:
/// in a function's body, an `if`'s branches (whose `a`s share a name), a
/// loop's body, and a case's body; with `keep_lets` too.
#[test]
fn only_children_join() {
    let want = library(
        "  fn only#1(n#2: Int32): Int32 {
    var r#3: Int32 = 0;
    if (%Int32.gt(n#2, 0)) {
      let a#4: Int32 = n#2;
      r#3 = a#4;
    } else {
      let a#5: Int32 = 1;
      r#3 = a#5;
    }
    loop#6: while (%Int32.lt(r#3, 10)) {
      let b#7: Int32 = 2;
      r#3 = %Int32.add(r#3, b#7);
    }
    switch (n#2) {
      case 1 {
        let c#8: Int32 = 3;
        r#3 = c#8;
      }
      default {}
    }
    return r#3;
  }
",
    );
    for rules in [JOINED, KEEP_LETS] {
        assert_eq!(denested(ONLY, rules), want, "{rules:?}");
    }
}

/// A block that's all its parent holds once the others have joined it,
/// as after an empty block: denested in one run, as a second changes
/// nothing.
#[test]
fn only_children_after_others_join() {
    let items = "  fn after#1(): Void {
    {}
    {
      let x#2: Int32 = 1;
      {
        let x#3: Int32 = 2;
      }
    }
  }
";
    let kept = library(
        "  fn after#1(): Void {
    let x#2: Int32 = 1;
    {
      let x#3: Int32 = 2;
    }
  }
",
    );
    assert_eq!(denested(items, KEEP_LETS), kept);
    // `x#2` and `x#3` nest, so naming numbers one, and each name is its
    // function's alone.
    let joined = library(
        "  fn after#1(): Void {
    let x#2: Int32 = 1;
    let x#3: Int32 = 2;
  }
",
    );
    assert_eq!(denested(items, JOINED), joined);
}

const VOIDED: &str = "  fn voided#1(): Int32 {
    var v#2: Int32 = 0;
    (value { v#2 = 1; void }): Void;
    (value { let w#3: Int32 = 2; v#2 = w#3; void }): Void;
    if (%Int32.gt(v#2, 0)) {
      (value { let w#4: Int32 = 3; v#2 = w#4; void }): Void;
      v#2 = 4;
    }
    return v#2;
  }
";

/// A `void` block's value standing alone is a block, denested as any:
/// `w#3` and `w#4` nest as naming scopes blocks' values, so their names
/// are their own.
#[test]
fn void_block_values_join() {
    let want = library(
        "  fn voided#1(): Int32 {
    var v#2: Int32 = 0;
    v#2 = 1;
    let w#3: Int32 = 2;
    v#2 = w#3;
    if (%Int32.gt(v#2, 0)) {
      let w#4: Int32 = 3;
      v#2 = w#4;
      v#2 = 4;
    }
    return v#2;
  }
",
    );
    assert_eq!(denested(VOIDED, JOINED), want);
    // With locals kept, the two with `let`s are blocks still.
    let kept = library(
        "  fn voided#1(): Int32 {
    var v#2: Int32 = 0;
    v#2 = 1;
    {
      let w#3: Int32 = 2;
      v#2 = w#3;
    }
    if (%Int32.gt(v#2, 0)) {
      {
        let w#4: Int32 = 3;
        v#2 = w#4;
      }
      v#2 = 4;
    }
    return v#2;
  }
",
    );
    assert_eq!(denested(VOIDED, KEEP_LETS), kept);
}

const VALUES: &str = "  fn values#1(): Int32 {
    var n#2: Int32 = 0;
    return (value { { n#2 = 4; } { let z#3: Int32 = 5; n#2 = z#3; } n#2 }): Int32;
  }
";

/// A block in a block's value joins its statements where it declares
/// nothing, or where names may be declared again, but not as an only
/// child, nor by its names: they share the scope around the value.
#[test]
fn blocks_in_values_join_without_locals() {
    let want = library(
        "  fn values#1(): Int32 {
    var n#2: Int32 = 0;
    return (value { n#2 = 4; { let z#3: Int32 = 5; n#2 = z#3; } n#2 }): Int32;
  }
",
    );
    assert_eq!(denested(VALUES, JOINED), want);
    assert_eq!(denested(VALUES, KEEP_LETS), want);
    let all = library(
        "  fn values#1(): Int32 {
    var n#2: Int32 = 0;
    return (value { n#2 = 4; let z#3: Int32 = 5; n#2 = z#3; n#2 }): Int32;
  }
",
    );
    assert_eq!(denested(VALUES, REDECLARES), all);
}

const LITERAL: &str = "  fn closure#1(): Int32 {
    {
      let k#2: Int32 = 1;
    }
    let f#3: fn (): Int32 = (fn ~fn#4(): Int32 {
      let k#5: Int32 = 2;
      return k#5;
    }): fn (): Int32;
    return f#3();
  }
";

/// A function literal's locals count among its function's: `k#2` shares
/// `k` with the literal's `k#5`, so its block stays.
#[test]
fn literals_names_count() {
    assert_eq!(denested(LITERAL, JOINED), library(LITERAL));
    let want = library(
        "  fn closure#1(): Int32 {
    let k#2: Int32 = 1;
    let f#3: fn (): Int32 = (fn ~fn#4(): Int32 {
      let k#5: Int32 = 2;
      return k#5;
    }): fn (): Int32;
    return f#3();
  }
",
    );
    assert_eq!(denested(LITERAL, REDECLARES), want);
}

/// The init block, and nothing to denest.
#[test]
fn init_blocks_join_and_nothing_is_none() {
    let text = "tmpl 1 model 1 library denest 0.1.0

module denest#0 {
  let total#1: Int32;

  init {
    {
      let a#2: Int32 = 1;
      init total#1 = a#2;
    }
  }
}
";
    let program = text::read(text).unwrap();
    let out = run(&program, JOINED).expect("denested");
    let want = "tmpl 1 model 1 library denest 0.1.0

module denest#0 {
  let total#1: Int32;

  init {
    let a#2: Int32 = 1;
    init total#1 = a#2;
  }
}
";
    assert_eq!(text::write(&out), want);
    assert!(run(&out, KEEP_LETS).is_none());
    assert!(run(&text::read(&library("")).unwrap(), JOINED).is_none());
}

/// Every node that stays keeps its span: each node of the input given a
/// span of its own, the spans of the statements and expressions that
/// stay are the same after, kind by kind.
#[test]
fn spans_are_kept() {
    for items in [DEEP, SIBLINGS, ONLY, VOIDED, VALUES] {
        let mut b = temper_tmpl::Builder::from_program(text::read(&library(items)).unwrap());
        let file = b.add_file("denest.temper", [0; 16]);
        let n = b.program().nodes.len();
        for i in 0..n {
            let span = temper_tmpl::Span {
                file,
                start: i as u32,
                end: i as u32 + 1,
            };
            b.set_span(temper_tmpl::NodeId(i as u32), span, false);
        }
        b.program_mut().has_spans = true;
        let program = b.finish();
        let out = run(&program, JOINED).expect("denested");
        // Spans by kind, but those that change kind or go: blocks, a
        // voided statement's, and its value's parts.
        let spans = |p: &Program| {
            let mut found: Vec<(String, u32)> = Vec::new();
            for m in &p.modules {
                for root in m.roots() {
                    temper_tmpl::analysis::walk(p, root, &mut |id| {
                        let kind = format!("{:?}", p.nodes.kind(id));
                        if !matches!(
                            kind.as_str(),
                            "Block" | "BlockValue" | "ExprStatement" | "VoidLit"
                        ) {
                            found.push((kind, p.nodes.span(id).start));
                        }
                    });
                }
            }
            found.sort();
            found
        };
        assert_eq!(spans(&program), spans(&out), "{items}");
    }
}

/// The work denesting does, counted by kids lists read, grows linearly
/// with blocks nested in blocks, each declaring a local and holding
/// statements: placing each statement once, not once a level.
#[cfg(feature = "work-count")]
#[test]
fn work_is_linear() {
    let run = |test: fn() -> f64| {
        std::thread::Builder::new()
            .stack_size(256 << 20)
            .spawn(test)
            .unwrap()
            .join()
            .unwrap()
    };
    let growth = run(|| {
        let work = |n: usize| {
            let mut body = String::new();
            for i in 0..n {
                body.push_str(&format!("{{ let x{i}#{}: Int32 = {i}; ", i + 2));
            }
            body.push_str(&"}".repeat(n));
            let items = format!("  fn deep#1(): Int32 {{\n    {body}\n    return 0;\n  }}\n");
            let program = text::read(&library(&items)).unwrap();
            let names = assign(&program, &NAMES);
            let before = temper_tmpl::kids_read();
            assert!(denest(&program, &names, JOINED).is_some());
            temper_tmpl::kids_read() - before
        };
        let (a, b, c) = (work(250), work(500), work(1000));
        (c - b) as f64 / (b - a) as f64
    });
    assert!(growth < 3.0, "work grew {growth:.2} times per doubling");
}
