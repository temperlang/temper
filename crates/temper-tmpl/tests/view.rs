//! [`text::view`]: canonical text without declaration ids, for goldens and
//! people. A name goes bare when no other declaration in the file, nor a
//! built-in type, has it; same-named declarations take `~2`, `~3`, … in
//! the order the text defines them, so they don't renumber when unrelated
//! code changes, and the spans section lists them in that order.

use temper_tmpl::text;

/// The view of hand-written canonical text.
fn view(canonical: &str) -> String {
    text::view(&text::read(canonical).unwrap_or_else(|e| panic!("{e}\n{canonical}")))
}

#[test]
fn unique_names_and_core_references_go_bare() {
    let canonical = r#"tmpl 1 model 1 library triple 0.0.0

uses `temper-core`#3 0.0.0 {
  interface Console#4 {
    connected method log#5(message: String): Void;
  }
  class Int32#7 {
    connected method toString#8(radix?: Int32): String;
  }
  connected fn getConsole#9(name?: String): Console#4;
}

module triple#0 {
  let ~console#6: Console#4;

  fn triple#1(n#2: Int32): Int32 {
    return %Int32.mul(n#2, 3);
  }

  init {
    init ~console#6 = getConsole#9(omitted);
    ~console#6.log#5(%String.cat("triple(14) = ", triple#1(14).toString#8(omitted)));
  }
}
"#;
    let expected = r#"tmpl 1 model 1 library triple 0.0.0

uses `temper-core` 0.0.0 {
  interface Console {
    connected method log(message: String): Void;
  }
  class Int32 {
    connected method toString(radix?: Int32): String;
  }
  connected fn getConsole(name?: String): Console;
}

module triple {
  let ~console: Console;

  fn triple~2(n: Int32): Int32 {
    return %Int32.mul(n, 3);
  }

  init {
    init ~console = getConsole(omitted);
    ~console.log(%String.cat("triple(14) = ", triple~2(14).toString(omitted)));
  }
}
"#;
    assert_eq!(view(canonical), expected);
}

/// The same names in different functions, and a shadowing local, number
/// in the order they're defined; references follow their declarations.
#[test]
fn same_names_number_in_order_of_definition() {
    let canonical = r#"tmpl 1 model 1 library scopes 0.0.0

module scopes#0 {
  fn f#1(n#2: Int32): Int32 {
    let x#3: Int32 = n#2;
    if (true) {
      let x#4: Int32 = %Int32.add(x#3, 1);
      return x#4;
    }
    return x#3;
  }

  fn g#5(n#6: Int32): Int32 {
    return f#1(n#6);
  }

  init {}
}
"#;
    let expected = r#"tmpl 1 model 1 library scopes 0.0.0

module scopes {
  fn f(n: Int32): Int32 {
    let x: Int32 = n;
    if (true) {
      let x~2: Int32 = %Int32.add(x, 1);
      return x~2;
    }
    return x;
  }

  fn g(n~2: Int32): Int32 {
    return f(n~2);
  }

  init {}
}
"#;
    assert_eq!(view(canonical), expected);
}

/// Members and locals share the rule: a field and the constructor's
/// parameter of the same name are told apart.
#[test]
fn members_and_locals() {
    let canonical = r#"tmpl 1 model 1 library members 0.0.0

module members#0 {
  class Point#1 {
    let x#2: Int32;
    constructor constructor#3(x#4: Int32): Point#1 {
      this.x#2 = x#4;
    }
    method moved#5(by#6: Int32): Point#1 {
      return new constructor#3(%Int32.add(this.x#2, by#6));
    }
  }

  class Line#7 {
    let x#8: Int32;
    constructor constructor#9(x#10: Int32): Line#7 {
      this.x#8 = x#10;
    }
  }

  init {}
}
"#;
    let expected = r#"tmpl 1 model 1 library members 0.0.0

module members {
  class Point {
    let x: Int32;
    constructor constructor(x~2: Int32): Point {
      this.x = x~2;
    }
    method moved(by: Int32): Point {
      return new constructor(%Int32.add(this.x, by));
    }
  }

  class Line {
    let x~3: Int32;
    constructor constructor~2(x~4: Int32): Line {
      this.x~3 = x~4;
    }
  }

  init {}
}
"#;
    assert_eq!(view(canonical), expected);
}

/// Compiler-made names (`~loop`, `~fn` with its alternatives) number
/// apart from people's names of the same spelling, and type parameters
/// in types like any other declaration.
#[test]
fn generated_names_and_type_parameters() {
    let canonical = r#"tmpl 1 model 1 library made 0.0.0

module made#0 {
  fn id#1<T#2>(x#3: T#2): T#2 {
    return x#3;
  }

  fn first#4<T#5>(x#6: T#5, loop#7: Int32): T#5 {
    ~loop#8: while (true) {
      break ~loop#8;
    }
    ~loop#9: while (true) {
      break ~loop#9;
    }
    return x#6;
  }

  fun interface Thunk#16 {
    abstract method apply#17(): Int32;
  }

  fn twice#10(f#11: Int32): Thunk#16 {
    let g#12: Thunk#16 = (fn ~fn|twiced#13(): Int32 [f#11] {
      return f#11;
    }): Thunk#16;
    return (fn ~fn#15(): Int32 [g#12] {
      return g#12();
    }): Thunk#16;
  }

  init {}
}
"#;
    let expected = r#"tmpl 1 model 1 library made 0.0.0

module made {
  fn id<T>(x: T): T {
    return x;
  }

  fn first<T~2>(x~2: T~2, loop: Int32): T~2 {
    ~loop: while (true) {
      break ~loop;
    }
    ~loop~2: while (true) {
      break ~loop~2;
    }
    return x~2;
  }

  fun interface Thunk {
    abstract method apply(): Int32;
  }

  fn twice(f: Int32): Thunk {
    let g: Thunk = (fn ~fn|twiced(): Int32 [f] {
      return f;
    }): Thunk;
    return (fn ~fn~2(): Int32 [g] {
      return g();
    }): Thunk;
  }

  init {}
}
"#;
    assert_eq!(view(canonical), expected);
}

/// Backquoted names keep their quotes, with the suffix outside them, so
/// no real name, plain or quoted, can look like a numbered one.
#[test]
fn quoted_names() {
    let canonical = r#"tmpl 1 model 1 library quoted 0.0.0

module ``#0 {
  fn `x~2`#1(`a b`#2: Int32, x#3: Int32): Int32 {
    return `a b`#2;
  }

  init {}
}

module ``#4 in "inner" {
  fn g#5(`a b`#6: Int32): Int32 {
    return `a b`#6;
  }

  init {}
}
"#;
    let expected = r#"tmpl 1 model 1 library quoted 0.0.0

module `` {
  fn `x~2`(`a b`: Int32, x: Int32): Int32 {
    return `a b`;
  }

  init {}
}

module ``~2 in "inner" {
  fn g(`a b`~2: Int32): Int32 {
    return `a b`~2;
  }

  init {}
}
"#;
    assert_eq!(view(canonical), expected);
}

/// The view depends on the program, not on its ids: the same program
/// numbered differently looks the same, and writing twice gives the same.
#[test]
fn ids_dont_show() {
    let numbered = |ids: [u32; 6]| {
        let [module, f, n, g, m, x] = ids;
        format!(
            "tmpl 1 model 1 library ids 0.0.0

module ids#{module} {{
  fn f#{f}(n#{n}: Int32): Int32 {{
    return n#{n};
  }}

  fn g#{g}(n#{m}: Int32): Int32 {{
    let x#{x}: Int32 = f#{f}(n#{m});
    return x#{x};
  }}

  init {{}}
}}
"
        )
    };
    let one = view(&numbered([0, 1, 2, 3, 4, 5]));
    let other = view(&numbered([9, 4, 30, 2, 1, 7]));
    assert_eq!(one, other);
    assert_eq!(view(&numbered([0, 1, 2, 3, 4, 5])), one);
    assert!(one.contains("fn g(n~2: Int32)"), "{one}");
    assert!(!one.contains('#'), "{one}");
}

/// A spans section names declarations as the view does.
#[test]
fn spans_name_declarations_by_label() {
    let canonical = r#"tmpl 1 model 1 library spanned 0.0.0

module spanned#0 {
  fn f#1(n#2: Int32): Int32 {
    return n#2;
  }

  fn g#3(n#4: Int32): Int32 {
    return n#4;
  }

  init {}
}

spans {
  file 0 "spanned.temper" 000102030405060708090a0b0c0d0e0f;
  #1 0:0-20 name 0:4-5;
  #4 0:30-36;
  @2 0:15-16;
}
"#;
    let shown = view(canonical);
    let spans = &shown[shown.find("spans {").expect("a spans section")..];
    assert_eq!(
        spans,
        "spans {\n  file 0 \"spanned.temper\" 000102030405060708090a0b0c0d0e0f;\n  f 0:0-20 name 0:4-5;\n  n~2 0:30-36;\n  @2 0:15-16;\n}\n"
    );
}

/// A declaration named as a built-in type is told apart from it: it
/// counts after the built-in, as `Int32~2`, with or without core's class
/// that stands for the built-in, which goes bare, as the built-in does.
#[test]
fn builtin_type_names_count_as_taken() {
    let core = "uses `temper-core`#7 0.0.0 {
  class Int32#8 {
    connected method toString#9(radix?: Int32): String;
  }
}
";
    for uses in ["", core] {
        let canonical = format!(
            "tmpl 1 model 1 library clash 0.0.0
{}
module clash#0 {{
  class Int32#1 {{
    let v#2: String;
    constructor constructor#3(v#4: String): Int32#1 {{
      this.v#2 = v#4;
    }}
  }}

  fn f#5(a#6: Int32, b#10: Int32#1): Int32#1 {{
    return b#10;
  }}

  init {{}}
}}
",
            if uses.is_empty() {
                String::new()
            } else {
                format!("\n{uses}")
            }
        );
        let shown = view(&canonical);
        if !uses.is_empty() {
            assert!(shown.contains("  class Int32 {\n    connected"), "{shown}");
        }
        assert!(shown.contains("  class Int32~2 {\n    let v"), "{shown}");
        assert!(
            shown.contains("fn f(a: Int32, b: Int32~2): Int32~2"),
            "{shown}"
        );
    }
}

/// A spans section lists declarations in the order the text defines
/// them, as the view numbers them, not by id.
#[test]
fn spans_list_declarations_in_writing_order() {
    let canonical = r#"tmpl 1 model 1 library spanned 0.0.0

module spanned#0 {
  fn f#3(n#4: Int32): Int32 {
    return n#4;
  }

  fn g#1(n#2: Int32): Int32 {
    return n#2;
  }

  init {}
}

spans {
  file 0 "spanned.temper" 000102030405060708090a0b0c0d0e0f;
  #1 0:30-50 name 0:34-35;
  #2 0:36-37;
  #3 0:0-20 name 0:4-5;
  #4 0:6-7;
}
"#;
    let shown = view(canonical);
    let spans = &shown[shown.find("spans {").expect("a spans section")..];
    assert_eq!(
        spans,
        "spans {\n  file 0 \"spanned.temper\" 000102030405060708090a0b0c0d0e0f;\n  f 0:0-20 name 0:4-5;\n  n 0:6-7;\n  g 0:30-50 name 0:34-35;\n  n~2 0:36-37;\n}\n"
    );
}
