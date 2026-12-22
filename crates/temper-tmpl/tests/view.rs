//! [`text::view`]: canonical text without declaration ids, for goldens and
//! people. The first declaration of a name, in the order the text
//! defines them, goes bare, and later ones take `~2`, `~3`, …, so they
//! don't renumber when unrelated code changes; a built-in type's name
//! counts as taken. Parameters, locals, labels, function literals, and
//! type parameters number within their declaration, after its enclosing
//! types' and every module-level or member name. The spans section lists
//! them in that order.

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

/// A shadowing local numbers after the one it shadows; another function's
/// parameter of the same name starts over. References follow their
/// declarations.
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

  fn g(n: Int32): Int32 {
    return f(n);
  }

  init {}
}
"#;
    assert_eq!(view(canonical), expected);
}

/// A parameter numbers after members of its name, here both classes'
/// fields, so it's never confused with one.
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
    constructor constructor(x~3: Int32): Point {
      this.x = x~3;
    }
    method moved(by: Int32): Point {
      return new constructor(%Int32.add(this.x, by));
    }
  }

  class Line {
    let x~2: Int32;
    constructor constructor~2(x~3: Int32): Line {
      this.x~2 = x~3;
    }
  }

  init {}
}
"#;
    assert_eq!(view(canonical), expected);
}

/// Compiler-made names (`~loop`, `~fn` with its alternatives) number
/// apart from people's names of the same spelling, and type parameters
/// in types like any other local.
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

  fn first<T>(x: T, loop: Int32): T {
    ~loop: while (true) {
      break ~loop;
    }
    ~loop~2: while (true) {
      break ~loop~2;
    }
    return x;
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
  fn g(`a b`: Int32): Int32 {
    return `a b`;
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
    assert!(one.contains("fn g(n: Int32)"), "{one}");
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
        "spans {\n  file 0 \"spanned.temper\" 000102030405060708090a0b0c0d0e0f;\n  f 0:0-20 name 0:4-5;\n  n 0:30-36;\n  @2 0:15-16;\n}\n"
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
        "spans {\n  file 0 \"spanned.temper\" 000102030405060708090a0b0c0d0e0f;\n  f 0:0-20 name 0:4-5;\n  n 0:6-7;\n  g 0:30-50 name 0:34-35;\n  n 0:36-37;\n}\n"
    );
}

/// Nested scopes continue their enclosing declaration's count, so a
/// method's `T` that shadows its class's reads `T~2`, and a function
/// literal's `x` that shadows its method's reads `x~2`; sibling methods
/// and other functions start over. Canonical text, with ids, still reads
/// back as written.
#[test]
fn nested_generics_and_shadowing() {
    let canonical = r#"tmpl 1 model 1 library nested 0.0.0

module nested#0 {
  fun interface Fn#20<A#21> {
    abstract method apply#22(a#23: A#21): A#21;
  }

  class Box#1<T#2> {
    let value#3: T#2;
    constructor constructor#4(value#5: T#2): Box#1<T#2> {
      this.value#3 = value#5;
    }
    method with#6<T#7>(x#8: T#7): T#7 {
      let f#9: Fn#20<T#7> = (fn ~fn#10(x#11: T#7): T#7 {
        return x#11;
      }): Fn#20<T#7>;
      return f#9.apply#22(x#8);
    }
    method other#12<U#13>(x#14: U#13): U#13 {
      return x#14;
    }
  }

  fn id#15<T#16>(x#17: T#16): T#16 {
    return x#17;
  }

  init {}
}
"#;
    let expected = r#"tmpl 1 model 1 library nested 0.0.0

module nested {
  fun interface Fn<A> {
    abstract method apply(a: A): A;
  }

  class Box<T> {
    let value: T;
    constructor constructor(value~2: T): Box<T> {
      this.value = value~2;
    }
    method with<T~2>(x: T~2): T~2 {
      let f: Fn<T~2> = (fn ~fn(x~2: T~2): T~2 {
        return x~2;
      }): Fn<T~2>;
      return f.apply(x);
    }
    method other<U>(x: U): U {
      return x;
    }
  }

  fn id<T>(x: T): T {
    return x;
  }

  init {}
}
"#;
    let program = text::read(canonical).unwrap_or_else(|e| panic!("{e}\n{canonical}"));
    assert_eq!(text::write(&program), canonical);
    assert_eq!(text::view(&program), expected);
}

/// A new parameter, local, or type parameter in one declaration doesn't
/// renumber another's, even of the same names.
#[test]
fn unrelated_edits_dont_renumber() {
    let program = |extra: &str| {
        format!(
            "tmpl 1 model 1 library edits 0.0.0

module edits#0 {{
  fn f#1<T#2>(n#3: T#2{extra}): T#2 {{
    let x#4: T#2 = n#3;
    return x#4;
  }}

  fn g#5<T#6>(n#7: T#6): T#6 {{
    let x#8: T#6 = n#7;
    return x#8;
  }}

  init {{}}
}}
"
        )
    };
    let g = |shown: &str| shown[shown.find("  fn g").expect("g")..].to_string();
    let before = view(&program(""));
    let after = view(&program(", x#9: Int32, n#10: Int32"));
    assert_ne!(before, after);
    assert_eq!(g(&before), g(&after));
    assert!(
        g(&before).starts_with("  fn g<T>(n: T): T {\n    let x: T = n;"),
        "{before}"
    );
}
