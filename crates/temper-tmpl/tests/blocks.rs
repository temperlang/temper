//! Denesting blocks ([`temper_tmpl::blocks::denest`]), text in, text
//! out: each rule, explicit scopes (`do { … }`), a `void` block's value
//! standing alone, a block's value's statements, spans kept, a second
//! run changing nothing, no two locals of one name in nesting scopes
//! after (checked on every output, and on generated programs), and work
//! linear in the program's size.

use std::collections::HashMap;

use temper_tmpl::blocks::{Rules, denest};
use temper_tmpl::naming::{Case, NameMap, NamingRules, assign};
use temper_tmpl::{DeclId, DeclKind, Node, NodeId, Profile, Program, text, validate};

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

const JOINED: Rules = Rules::UniqueNames;

const REDECLARES: Rules = Rules::Redeclares;

const KEEP_LETS: Rules = Rules::KeepLets;

/// A library of one module holding `items`, with an empty init.
fn library(items: &str) -> String {
    format!("tmpl 1 model 1 library denest 0.1.0\n\nmodule denest#0 {{\n{items}\n  init {{}}\n}}\n")
}

/// The program denested by `rules`, as text, checking that it and the
/// input validate, and that denesting it again changes nothing.
fn denested(items: &str, rules: Rules) -> String {
    denested_text(&library(items), rules)
}

/// [`denested`], by a backend whose scopes free their locals' values
/// where `frees`.
fn denested_freeing(items: &str, rules: Rules, frees: bool) -> String {
    denested_by(&library(items), rules, frees)
}

/// [`denested`], of a whole program's text; checking too that the
/// declarations are the same after, so the names naming gave still
/// apply, and that, under them, no two locals or parameters of one name
/// are in nesting scopes, where the backend may not declare a name again
/// ([`clashes`]).
fn denested_text(input: &str, rules: Rules) -> String {
    denested_by(input, rules, false)
}

/// [`denested_text`], by a backend whose scopes free where `frees`.
fn denested_by(input: &str, rules: Rules, frees: bool) -> String {
    let program = text::read(input).unwrap();
    let problems = validate(&program, &Profile::full());
    assert!(problems.is_empty(), "{problems:#?}");
    let names = assign(&program, &NAMES);
    if rules != REDECLARES {
        assert_eq!(clashes(&program, &names), Vec::<String>::new(), "before");
    }
    let out = denest(program.clone(), &names, rules, frees);
    if text::write(&out) == input {
        return input.to_string();
    }
    let problems = validate(&out, &Profile::full());
    assert!(problems.is_empty(), "{problems:#?}");
    assert_eq!(format!("{:?}", out.decls), format!("{:?}", program.decls));
    if rules != REDECLARES {
        let found = clashes(&out, &names);
        assert_eq!(found, Vec::<String>::new(), "\n{}", text::write(&out));
    }
    // A second run, by the same names, as naming gave them before the
    // first. (Naming the output afresh may number fewer names apart, so
    // that more could join.)
    let out = text::write(&out);
    let again = text::write(&denest(text::read(&out).unwrap(), &names, rules, frees));
    assert_eq!(again, out, "a second run changed");
    out
}

/// The locals and parameters that share an output name (by `names`) with
/// another in the same scope or one nesting it: a block's, a function's
/// (its parameters, around its body), or a function literal's (its
/// parameters; its own name is in the scope around it, as JS, C#, and C++
/// write a named local function). A block's
/// value's `let`s are in the scope around it, as naming sees them, and
/// the test init continues the init's scope.
fn clashes(p: &Program, names: &NameMap) -> Vec<String> {
    // Each scope's parent, and each declaration's scope.
    let mut parents: Vec<Option<usize>> = Vec::new();
    let mut decls: Vec<(DeclId, usize)> = Vec::new();
    fn visit(
        p: &Program,
        id: NodeId,
        scope: usize,
        parents: &mut Vec<Option<usize>>,
        decls: &mut Vec<(DeclId, usize)>,
    ) {
        let node = p.nodes.get(id);
        if let Node::FunctionLiteral { decl, .. } = node {
            decls.push((decl, scope));
        }
        let scope = match node {
            Node::Block { .. }
            | Node::Function { .. }
            | Node::Method { .. }
            | Node::Test { .. }
            | Node::FunctionLiteral { .. } => {
                parents.push(Some(scope));
                parents.len() - 1
            }
            _ => scope,
        };
        if let Node::Let { local: d, .. } | Node::Param { decl: d } = node {
            decls.push((d, scope));
        }
        for &kid in p.nodes.kids(id) {
            visit(p, kid, scope, parents, decls);
        }
    }
    for m in &p.modules {
        // Each item is a scope of its own, under none.
        for &root in m.items.iter().chain(&m.test_items).chain(&m.tests) {
            parents.push(None);
            let top = parents.len() - 1;
            visit(p, root, top, &mut parents, &mut decls);
        }
        parents.push(None);
        let init = parents.len() - 1;
        for root in [m.init].into_iter().chain(m.test_init) {
            for &s in p.nodes.kids(root) {
                visit(p, s, init, &mut parents, &mut decls);
            }
        }
    }
    let nests = |inner: usize, outer: usize| {
        let mut at = Some(inner);
        while let Some(s) = at {
            if s == outer {
                return true;
            }
            at = parents[s];
        }
        false
    };
    let mut by_name: HashMap<&str, Vec<(DeclId, usize)>> = HashMap::new();
    for &(d, s) in &decls {
        by_name.entry(names.get(d)).or_default().push((d, s));
    }
    let mut found = Vec::new();
    for (name, ds) in by_name {
        for (i, &(a, sa)) in ds.iter().enumerate() {
            for &(b, sb) in &ds[i + 1..] {
                if nests(sa, sb) || nests(sb, sa) {
                    found.push(format!("{name}: {a:?} and {b:?}"));
                }
            }
        }
    }
    found.sort();
    found
}

/// The program denested by `rules`, where that changes it.
fn run(p: &Program, rules: Rules) -> Option<Program> {
    let out = denest(p.clone(), &assign(p, &NAMES), rules, false);
    (text::write(&out) != text::write(p)).then_some(out)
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
/// in their parents', under every rule.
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
fn rules_join_all_or_keep_locals() {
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
/// loop's body, and a case's body; under `KeepLets` too.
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

/// A block in a block's value joins its statements by the rules a
/// block's do, but not as an only child (`only_children_of_values_stay`):
/// `z` is its function's alone, so where names may not be declared again
/// its block joins too, but not where locals keep their blocks.
#[test]
fn blocks_in_values_join() {
    let want = library(
        "  fn values#1(): Int32 {
    var n#2: Int32 = 0;
    return (value { n#2 = 4; { let z#3: Int32 = 5; n#2 = z#3; } n#2 }): Int32;
  }
",
    );
    assert_eq!(denested(VALUES, KEEP_LETS), want);
    let all = library(
        "  fn values#1(): Int32 {
    var n#2: Int32 = 0;
    return (value { n#2 = 4; let z#3: Int32 = 5; n#2 = z#3; n#2 }): Int32;
  }
",
    );
    for rules in [JOINED, REDECLARES] {
        assert_eq!(denested(VALUES, rules), all, "{rules:?}");
    }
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

const NAMED: &str = "  fn named#1(): Int32 {
    {
      let k#2: Int32 = 1;
    }
    {
      let f#3: fn (): Int32 = (fn ~k#4(): Int32 {
        return 2;
      }): fn (): Int32;
      return f#3();
    }
  }
";

/// A function literal's own name counts among its function's, as JS, C#,
/// and C++ write a named local function: `k#2` shares `k` with the
/// literal `k#4` in a sibling block, so both blocks stay.
#[test]
fn literals_own_names_count() {
    assert_eq!(denested(NAMED, JOINED), library(NAMED));
}

const PARAM: &str = "  fn param#1(): Int32 {
    {
      let k#2: Int32 = 1;
    }
    {
      let f#3: fn (Int32): Int32 = (fn ~fn#4(k#5: Int32): Int32 {
        return k#5;
      }): fn (Int32): Int32;
      return f#3(1);
    }
  }
";

/// A function literal's parameters count among its function's names:
/// `k#2` shares `k` with the parameter `k#5` of a literal in a sibling
/// block, so its block stays; that block, whose own `let`s' names are
/// its function's alone, joins.
#[test]
fn literals_parameters_count() {
    let want = library(
        "  fn param#1(): Int32 {
    {
      let k#2: Int32 = 1;
    }
    let f#3: fn (Int32): Int32 = (fn ~fn#4(k#5: Int32): Int32 {
      return k#5;
    }): fn (Int32): Int32;
    return f#3(1);
  }
",
    );
    assert_eq!(denested(PARAM, JOINED), want);
}

const IN_VALUE: &str = "  fn in_value#1(): Int32 {
    var t#2: Int32 = 0;
    {
      t#2 = (value { let z#3: Int32 = 1; z#3 }): Int32;
    }
    {
      let z#4: Int32 = 2;
      t#2 = %Int32.add(t#2, z#4);
    }
    return t#2;
  }
";

/// A block whose one `let` is in a block's value in one of its
/// statements declares it, as the value shares the block's scope: with
/// `z` declared again in a sibling, both blocks stay.
#[test]
fn values_lets_are_their_blocks() {
    for rules in [JOINED, KEEP_LETS] {
        assert_eq!(denested(IN_VALUE, rules), library(IN_VALUE), "{rules:?}");
    }
}

const LONE_IN_VALUE: &str = "  fn lone#1(): Int32 {
    var n#2: Int32 = 0;
    {
      let z#3: Int32 = 1;
      n#2 = z#3;
    }
    return (value { { let z#4: Int32 = 5; n#2 = z#4; } n#2 }): Int32;
  }
";

/// A block that's a block's value's only statement doesn't join it as an
/// only child: the value's statements share the scope around it, where
/// `z` is another's too.
#[test]
fn only_children_of_values_stay() {
    for rules in [JOINED, KEEP_LETS] {
        let got = denested(LONE_IN_VALUE, rules);
        assert_eq!(got, library(LONE_IN_VALUE), "{rules:?}");
    }
    let all = library(
        "  fn lone#1(): Int32 {
    var n#2: Int32 = 0;
    let z#3: Int32 = 1;
    n#2 = z#3;
    return (value { let z#4: Int32 = 5; n#2 = z#4; n#2 }): Int32;
  }
",
    );
    assert_eq!(denested(LONE_IN_VALUE, REDECLARES), all);
}

/// Each method's names are counted apart: both `x`s' blocks join.
#[test]
fn methods_count_names_apart() {
    let items = "  class Two#1 {
    method one#2(): Int32 {
      {
        let x#3: Int32 = 1;
      }
      return 1;
    }
    method two#4(): Int32 {
      {
        let x#5: Int32 = 2;
      }
      return 2;
    }
  }
";
    let want = library(
        "  class Two#1 {
    method one#2(): Int32 {
      let x#3: Int32 = 1;
      return 1;
    }
    method two#4(): Int32 {
      let x#5: Int32 = 2;
      return 2;
    }
  }
",
    );
    assert_eq!(denested(items, JOINED), want);
}

/// A block's value with a value standing as a statement stays, under
/// every rule: only a `void` one is a block.
#[test]
fn valued_statements_stay() {
    let items = "  fn valued#1(): Int32 {
    var n#2: Int32 = 0;
    (value { n#2 = 1; n#2 }): Int32;
    return n#2;
  }
";
    for rules in [JOINED, REDECLARES, KEEP_LETS] {
        assert_eq!(denested(items, rules), library(items), "{rules:?}");
    }
}

/// The test init continues the init's scope, where naming numbers the
/// second `a` apart (`a2`): each block joins as all its parent holds,
/// with no two `a`s in one scope after ([`clashes`] sees the two inits'
/// statements as one scope's).
#[test]
fn test_init_continues_the_init() {
    let text = "tmpl 1 model 1 library denest 0.1.0

module denest#0 {
  init {
    {
      let a#1: Int32 = 1;
    }
  }

  for tests {
    init {
      {
        let a#2: Int32 = 2;
      }
    }
  }
}
";
    let want = "tmpl 1 model 1 library denest 0.1.0

module denest#0 {
  init {
    let a#1: Int32 = 1;
  }

  for tests {
    init {
      let a#2: Int32 = 2;
    }
  }
}
";
    for rules in [JOINED, KEEP_LETS] {
        assert_eq!(denested_text(text, rules), want, "{rules:?}");
    }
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
    let want = "tmpl 1 model 1 library denest 0.1.0

module denest#0 {
  let total#1: Int32;

  init {
    let a#2: Int32 = 1;
    init total#1 = a#2;
  }
}
";
    assert_eq!(denested_text(text, JOINED), want);
    assert_eq!(denested_text(want, KEEP_LETS), want);
    assert!(run(&text::read(&library("")).unwrap(), JOINED).is_none());
}

const EXPLICIT: &str = "  fn explicit#1(n#2: Int32): Int32 {
    var t#3: Int32 = 0;
    do {
      let doubled#4: Int32 = %Int32.mul(n#2, 2);
      t#3 = %Int32.add(t#3, doubled#4);
    }
    {
      let i#5: Int32 = n#2;
      t#3 = %Int32.add(t#3, i#5);
    }
    do {
      t#3 = %Int32.add(t#3, 1);
    }
    do {
      {
        let k#6: Int32 = 1;
        t#3 = %Int32.add(t#3, k#6);
      }
    }
    t#3 = (value {
      do {
        let v#7: Int32 = t#3;
        t#3 = %Int32.add(v#7, 1);
      }
      t#3
    }): Int32;
    return t#3;
  }
";

/// A block written as `do { … }`, an explicit scope, stays where it
/// declares something, under every rule, so Rust and C++ free its
/// locals where it ends, and a block it holds alone joins it, which
/// stays `do`; one declaring nothing joins, as do blocks lowerings
/// make.
#[test]
fn explicit_scopes_with_locals_stay() {
    let want = |made: &str| {
        library(&format!(
            "  fn explicit#1(n#2: Int32): Int32 {{
    var t#3: Int32 = 0;
    do {{
      let doubled#4: Int32 = %Int32.mul(n#2, 2);
      t#3 = %Int32.add(t#3, doubled#4);
    }}
{made}    t#3 = %Int32.add(t#3, 1);
    do {{
      let k#6: Int32 = 1;
      t#3 = %Int32.add(t#3, k#6);
    }}
    t#3 = (value {{ do {{ let v#7: Int32 = t#3; t#3 = %Int32.add(v#7, 1); }} t#3 }}): Int32;
    return t#3;
  }}
"
        ))
    };
    let joined = "    let i#5: Int32 = n#2;
    t#3 = %Int32.add(t#3, i#5);
";
    let kept = "    {
      let i#5: Int32 = n#2;
      t#3 = %Int32.add(t#3, i#5);
    }
";
    assert_eq!(denested(EXPLICIT, JOINED), want(joined));
    assert_eq!(denested(EXPLICIT, REDECLARES), want(joined));
    assert_eq!(denested(EXPLICIT, KEEP_LETS), want(kept));
}

const FREEING: &str = "  fn freeing#1(n#2: Int32): Int32 {
    var t#3: Int32 = 0;
    do free {
      let b#4: Int32 = n#2;
      t#3 = %Int32.add(t#3, b#4);
    }
    do free {
      t#3 = %Int32.add(t#3, 1);
    }
    return t#3;
  }
";

/// A block lowerings keep so its locals are freed where it ends
/// (`do free { … }`), as a `for` loop's, stays where it declares
/// something by a backend whose scopes free (C++, Rust), as an explicit
/// scope does, and joins by its rules elsewhere.
#[test]
fn freeing_scopes_stay_where_scopes_free() {
    let want = |made: &str| {
        library(&format!(
            "  fn freeing#1(n#2: Int32): Int32 {{
    var t#3: Int32 = 0;
{made}    t#3 = %Int32.add(t#3, 1);
    return t#3;
  }}
"
        ))
    };
    let kept = |word: &str| {
        format!(
            "    {word}{{
      let b#4: Int32 = n#2;
      t#3 = %Int32.add(t#3, b#4);
    }}
"
        )
    };
    let joined = "    let b#4: Int32 = n#2;
    t#3 = %Int32.add(t#3, b#4);
";
    for rules in [JOINED, REDECLARES] {
        let freed = want(&kept("do free "));
        assert_eq!(denested_freeing(FREEING, rules, true), freed, "{rules:?}");
        assert_eq!(
            denested_freeing(FREEING, rules, false),
            want(joined),
            "{rules:?}"
        );
    }
    for frees in [true, false] {
        let got = denested_freeing(FREEING, KEEP_LETS, frees);
        assert_eq!(got, want(&kept("do free ")), "{frees}");
    }
}

/// An explicit scope that's all its parent holds joins it, as its
/// locals live as long either way.
#[test]
fn explicit_only_children_join() {
    let text = "  fn lone#1(n#2: Int32): Int32 {
    do {
      let a#3: Int32 = n#2;
      return a#3;
    }
  }
";
    let want = library(
        "  fn lone#1(n#2: Int32): Int32 {
    let a#3: Int32 = n#2;
    return a#3;
  }
",
    );
    for rules in [JOINED, REDECLARES, KEEP_LETS] {
        assert_eq!(denested(text, rules), want, "{rules:?}");
    }
}

/// A scope stays where the block around it joins its own parent: an
/// explicit scope a lowering's block holds alone, which leaves that
/// block its mark, and one inside a freeing scope that joins, or a
/// loop's body; nothing it declares moves out of it.
#[test]
fn scopes_inside_joining_blocks_stay() {
    let text = "  fn inside#1(n#2: Int32): Int32 {
    var t#3: Int32 = 0;
    {
      do {
        let a#4: Int32 = n#2;
        t#3 = %Int32.add(t#3, a#4);
      }
    }
    do free {
      let b#5: Int32 = n#2;
      do {
        let c#6: Int32 = b#5;
        t#3 = %Int32.add(t#3, c#6);
      }
    }
    ~l#7: while (%Int32.lt(t#3, 10)) {
      do {
        let d#8: Int32 = t#3;
        t#3 = %Int32.add(d#8, 1);
      }
      continue ~l#7;
    }
    return t#3;
  }
";
    let want = library(
        "  fn inside#1(n#2: Int32): Int32 {
    var t#3: Int32 = 0;
    do {
      let a#4: Int32 = n#2;
      t#3 = %Int32.add(t#3, a#4);
    }
    let b#5: Int32 = n#2;
    do {
      let c#6: Int32 = b#5;
      t#3 = %Int32.add(t#3, c#6);
    }
    ~l#7: while (%Int32.lt(t#3, 10)) {
      do {
        let d#8: Int32 = t#3;
        t#3 = %Int32.add(d#8, 1);
      }
      continue ~l#7;
    }
    return t#3;
  }
",
    );
    for rules in [JOINED, REDECLARES] {
        assert_eq!(denested(text, rules), want, "{rules:?}");
    }
}

/// Every node that stays keeps its span, under every rule: each node of
/// the input given a span of its own, each node of the output has the
/// span of an input node of its kind, but a voided statement now a block
/// (`void_block_values_join`), each once, and the input nodes without
/// one are just those that go: blocks joined into their parents, and
/// voided statements with their values' parts.
#[test]
fn spans_are_kept() {
    use temper_tmpl::{Kind, Span, analysis::walk};
    let items = [
        DEEP,
        SIBLINGS,
        ONLY,
        VOIDED,
        VALUES,
        LITERAL,
        NAMED,
        PARAM,
        IN_VALUE,
        LONE_IN_VALUE,
    ];
    for (items, rules) in
        (items.iter()).flat_map(|i| [JOINED, REDECLARES, KEEP_LETS].map(|r| (i, r)))
    {
        let mut b = temper_tmpl::Builder::from_program(text::read(&library(items)).unwrap());
        let file = b.add_file("denest.temper", [0; 16]);
        let n = b.program().nodes.len();
        for i in 0..n {
            let span = Span {
                file,
                start: i as u32,
                end: i as u32 + 1,
            };
            b.set_span(NodeId(i as u32), span, false);
        }
        b.program_mut().has_spans = true;
        let program = b.finish();
        let Some(out) = run(&program, rules) else {
            continue;
        };
        let at = format!("{rules:?}\n{items}");
        // The input's nodes, each with its parent.
        let mut parent: HashMap<NodeId, NodeId> = HashMap::new();
        let mut input = Vec::new();
        for m in &program.modules {
            for root in m.roots() {
                walk(&program, root, &mut |id| {
                    input.push(id);
                    for &kid in program.nodes.kids(id) {
                        parent.insert(kid, id);
                    }
                });
            }
        }
        let mut kept: HashMap<NodeId, NodeId> = HashMap::new();
        for m in &out.modules {
            for root in m.roots() {
                walk(&out, root, &mut |id| {
                    let was = NodeId(out.nodes.span(id).start);
                    let (now, before) = (out.nodes.kind(id), program.nodes.kind(was));
                    let voided = before == Kind::ExprStatement && now == Kind::Block;
                    assert!(
                        now == before || voided,
                        "{at}: {was:?} {before:?} is {now:?}"
                    );
                    assert_eq!(kept.insert(was, id), None, "{at}: {was:?} twice");
                });
            }
        }
        // A `void` block's value standing as a statement.
        let voided = |s: NodeId| match program.nodes.get(s) {
            Node::ExprStatement { expr } => match program.nodes.get(expr) {
                Node::BlockValue { value, .. } => program.nodes.kind(value) == Kind::VoidLit,
                _ => false,
            },
            _ => false,
        };
        for id in input.into_iter().filter(|id| !kept.contains_key(id)) {
            let up = parent.get(&id).copied();
            let stmt_of_block =
                up.is_some_and(|u| matches!(program.nodes.kind(u), Kind::Block | Kind::BlockValue));
            let goes = match program.nodes.kind(id) {
                Kind::Block => stmt_of_block,
                Kind::ExprStatement => voided(id),
                Kind::BlockValue => up.is_some_and(voided),
                Kind::VoidLit => (up.and_then(|u| parent.get(&u).copied())).is_some_and(voided),
                _ => false,
            };
            assert!(
                goes,
                "{at}: {id:?} {:?} lost its span",
                program.nodes.kind(id)
            );
        }
    }
}

/// The check that no two names nest finds two locals of one name in one
/// scope, as where names may be declared again.
#[test]
fn clashes_are_found() {
    let program = text::read(&library(SIBLINGS)).unwrap();
    let names = assign(&program, &NAMES);
    let out = denest(program.clone(), &names, REDECLARES, false);
    assert_eq!(clashes(&out, &names).len(), 1);
    assert_eq!(clashes(&program, &names), Vec::<String>::new());
}

/// Programs made at random (seeded, so the same each run): blocks nested
/// in blocks, in branches, in blocks' values, `void` ones standing alone,
/// and in function literals, declaring a few names again and again. Each
/// denests to valid tmpl, the same declarations, no two names nesting
/// where the backend may not declare one again, and nothing more on a
/// second run ([`denested`]), under every rule.
#[test]
fn generated_programs_keep_names_apart() {
    for seed in 1..=100 {
        let items = Gen::new(seed).items();
        for rules in [JOINED, REDECLARES, KEEP_LETS] {
            let result = std::panic::catch_unwind(|| denested(&items, rules));
            assert!(result.is_ok(), "seed {seed}, {rules:?}:\n{items}");
        }
    }
}

/// A generator of functions for [`generated_programs_keep_names_apart`].
struct Gen {
    state: u64,
    next: u32,
    out: String,
}

/// What statements may read and write where they're made: the locals in
/// scope, and the one they add to.
struct Here {
    visible: Vec<String>,
    total: String,
}

impl Gen {
    fn new(seed: u64) -> Gen {
        Gen {
            state: seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1,
            next: 1,
            out: String::new(),
        }
    }

    /// A number below `n` (xorshift).
    fn below(&mut self, n: u64) -> u64 {
        self.state ^= self.state << 13;
        self.state ^= self.state >> 7;
        self.state ^= self.state << 17;
        self.state % n
    }

    /// A fresh declaration's name: one of a few, with a fresh id.
    fn fresh(&mut self, base: &str) -> String {
        self.next += 1;
        format!("{base}#{}", self.next)
    }

    fn items(mut self) -> String {
        for _ in 0..3 {
            let f = self.fresh("g");
            let t = self.fresh("t");
            self.out
                .push_str(&format!("  fn {f}(): Int32 {{\n    var {t}: Int32 = 0;\n"));
            let mut here = Here {
                visible: vec![t.clone()],
                total: t.clone(),
            };
            self.stmts(&mut here, 0, 5);
            self.out.push_str(&format!("    return {t};\n  }}\n"));
        }
        self.out
    }

    /// A read of a local in scope, or a number.
    fn value(&mut self, here: &Here) -> String {
        match self.below(3) {
            0 => format!("{}", self.below(9)),
            _ => here.visible[self.below(here.visible.len() as u64) as usize].clone(),
        }
    }

    fn line(&mut self, depth: usize, text: &str) {
        self.out.push_str(&"  ".repeat(depth + 2));
        self.out.push_str(text);
        self.out.push('\n');
    }

    /// Some statements, each at `depth`, nesting up to `depth + 4`.
    fn stmts(&mut self, here: &mut Here, depth: usize, count: u64) {
        let names = ["x", "y", "z"];
        let n = 1 + self.below(count + 1);
        let deeper = depth < 4;
        for _ in 0..n {
            match self.below(8) {
                0 | 1 => {
                    let base = names[self.below(3) as usize];
                    let x = self.fresh(base);
                    let v = self.value(here);
                    self.line(depth, &format!("let {x}: Int32 = {v};"));
                    here.visible.push(x);
                }
                2 => {
                    let (t, v) = (here.total.clone(), self.value(here));
                    self.line(depth, &format!("{t} = %Int32.add({t}, {v});"));
                }
                3 if deeper => {
                    // A block lowering made, or one written `do { … }`.
                    let open = ["{", "do {"][self.below(2) as usize];
                    self.line(depth, open);
                    self.nested(here, depth + 1);
                    self.line(depth, "}");
                }
                4 if deeper => {
                    let v = self.value(here);
                    self.line(depth, &format!("if (%Int32.gt({v}, 3)) {{"));
                    self.nested(here, depth + 1);
                    self.line(depth, "} else {");
                    self.nested(here, depth + 1);
                    self.line(depth, "}");
                }
                5 if deeper => {
                    // A block's value, `void` standing alone or giving
                    // a number.
                    let void = self.below(2) == 0;
                    let t = here.total.clone();
                    match void {
                        true => self.line(depth, "(value {"),
                        false => self.line(depth, &format!("{t} = (value {{")),
                    }
                    let seen = here.visible.len();
                    self.stmts(here, depth + 1, 2);
                    let v = self.value(here);
                    here.visible.truncate(seen);
                    match void {
                        true => self.line(depth + 1, "void"),
                        false => self.line(depth + 1, &v),
                    }
                    match void {
                        true => self.line(depth, "}): Void;"),
                        false => self.line(depth, "}): Int32;"),
                    }
                }
                6 if deeper => {
                    // A function literal, capturing nothing, its own
                    // parameter named as the others.
                    let f = self.fresh("f");
                    let lambda = self.fresh("~fn");
                    let base = names[self.below(3) as usize];
                    let param = self.fresh(base);
                    let acc = self.fresh("acc");
                    let ty = "fn (Int32): Int32";
                    self.line(
                        depth,
                        &format!("let {f}: {ty} = (fn {lambda}({param}: Int32): Int32 {{"),
                    );
                    self.line(depth + 1, &format!("var {acc}: Int32 = {param};"));
                    let mut inner = Here {
                        visible: vec![param, acc.clone()],
                        total: acc.clone(),
                    };
                    self.stmts(&mut inner, depth + 1, 2);
                    self.line(depth + 1, &format!("return {acc};"));
                    self.line(depth, &format!("}}): {ty};"));
                    let t = here.total.clone();
                    self.line(depth, &format!("{t} = %Int32.add({t}, {f}(1));"));
                }
                _ => {
                    let (t, v) = (here.total.clone(), self.value(here));
                    self.line(depth, &format!("{t} = %Int32.sub({t}, {v});"));
                }
            }
        }
    }

    /// A block's statements, whose locals are its own.
    fn nested(&mut self, here: &mut Here, depth: usize) {
        let seen = here.visible.len();
        self.stmts(here, depth, 3);
        here.visible.truncate(seen);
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
            denest(program, &names, JOINED, false);
            temper_tmpl::kids_read() - before
        };
        let (a, b, c) = (work(250), work(500), work(1000));
        (c - b) as f64 / (b - a) as f64
    });
    assert!(growth < 3.0, "work grew {growth:.2} times per doubling");
}
