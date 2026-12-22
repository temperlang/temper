//! Null checks folded and the conditions they decide reduced
//! ([`temper_tmpl::null_checks`]): a check of a value the target writes
//! as a value type is `false` after what of the value must run, and an
//! `if`, `if` value, `while`, `!`, `&&`, or `||` on it what it always
//! does, and for every type, the `let`s those folds make never null
//! narrowed; and calls passing a nullable value for a defaulted parameter
//! that isn't nullable ([`temper_tmpl::defaults`]) as a choice of calls.
//! Each result validates.

use temper_tmpl::{Profile, TypeId, text, validate};

const CHECKS: &str = "tmpl 1 model 1 library checks 0.1.0

module checks#0 {
  fn tick#1(): Int32 {
    return 1;
  }

  fn checks#2(i#3: Int32, s#4: String): Int32 {
    var n#5: Int32 = 0;
    if (isNull((asNullable(i#3)): Int32?)) {
      n#5 = 1;
    } else {
      n#5 = 2;
    }
    if (%Boolean.not(isNull((asNullable(tick#1())): Int32?))) {
      n#5 = %Int32.add(n#5, 3);
    }
    loop#6: while (isNull((asNullable(tick#1())): Int32?)) {
      n#5 = 4;
    }
    n#5 = (if (isNull((asNullable(i#3)): Int32?)) 5 else n#5): Int32;
    if (isNull((asNullable(i#3)): Int32?) || isNull((asNullable(s#4)): String?)) {
      n#5 = 6;
    }
    return n#5;
  }

  fn chained#10(i#11: Int32): Int32 {
    var n#12: Int32 = 0;
    loop#13: while (%Boolean.not(isNull((asNullable(i#11)): Int32?)) && isNull((asNullable(i#11)): Int32?)) {
      n#12 = 7;
    }
    if (isNull((asNullable(i#11)): Int32?) || isNull((asNullable(i#11)): Int32?)) {
      n#12 = 8;
    }
    loop#14: while (%Int32.lt(n#12, 3) && %Boolean.not(isNull((asNullable(i#11)): Int32?))) {
      n#12 = %Int32.add(n#12, 1);
    }
    return n#12;
  }

  init {}
}
";

#[test]
fn folds_checks_and_reduces_what_they_decide() {
    let program = text::read(CHECKS).unwrap();
    assert!(validate(&program, &Profile::full()).is_empty());
    let folded =
        temper_tmpl::null_checks::fold_where(&program, &|p, n| p.nodes.ty(n) == TypeId::INT32)
            .expect("checks to fold");
    let problems = validate(&folded, &Profile::full());
    assert!(problems.is_empty(), "{problems:#?}");
    let written = text::write(&folded);
    // The branches taken, `tick()` still run where it was checked, and
    // the loop on `false` gone; in `chained`, `true && false` and `false
    // || false` decide their loop and `if`, which Java rejects as
    // unreachable where left as `while (false)`, and `b && true` is `b`.
    for want in [
        "n#5 = 2;",
        "tick#1();",
        "n#5 = %Int32.add(n#5, 3);",
        "n#5 = n#5;",
        "while (%Int32.lt(n#12, 3))",
    ] {
        assert!(written.contains(want), "{want} in {written}");
    }
    for gone in [
        "n#5 = 1;",
        "n#5 = 4;",
        "n#12 = 7;",
        "n#12 = 8;",
        "Int32?",
        "true",
        "false",
        "!",
        "&&",
    ] {
        assert!(!written.contains(gone), "{gone} in {written}");
    }
    assert_eq!(written.matches("while").count(), 1, "{written}");
    assert_eq!(written.matches("tick#1();").count(), 2, "{written}");
    // A `String` isn't picked, so `||` keeps its check.
    assert!(
        written.contains("if (isNull((asNullable(s#4)): String?))"),
        "{written}"
    );
    // Nothing picked, nothing new.
    assert!(temper_tmpl::null_checks::fold_where(&program, &|_, _| false).is_none());
}

const DEFAULTS: &str = "tmpl 1 model 1 library defaults 0.1.0

uses `temper-core`#10 0.1.0 {
  connected fn shown#1(a: Int32, at?: Int32): Int32;
  connected fn put#6(at?: Int32): Void;
}

module defaults#0 {
  fn maybe#4(): Int32? {
    return (null): Int32?;
  }

  fn tick#5(): Int32 {
    return 1;
  }

  fn calls#8(m#9: Int32?): Int32 {
    put#6(maybe#4());
    put#6(omitted);
    shown#1(2, m#9);
    return shown#1(tick#5(), m#9);
  }

  init {}
}
";

#[test]
fn chooses_calls_for_nullable_defaulted_args() {
    let program = text::read(DEFAULTS).unwrap();
    let problems = validate(&program, &Profile::full());
    assert!(problems.is_empty(), "{problems:#?}");
    let lowered = temper_tmpl::defaults::lower(&program, &|_, _, _| true).expect("calls to lower");
    let problems = validate(&lowered, &Profile::full());
    assert!(problems.is_empty(), "{problems:#?}");
    let written = text::write(&lowered);
    // `tick()` held first, then the call chosen on `m`, a local that
    // nothing changes meanwhile, as it is.
    assert!(
        written.contains("= tick#5(); (if (isNull(m#9)) shown#1(~tick"),
        "{written}"
    );
    assert!(
        written.contains(", omitted) else shown#1(~tick"),
        "{written}"
    );
    assert!(written.contains("(nonNull(m#9)): Int32)"), "{written}");
    // The `Void` call's statement an `if` on the held value, which runs
    // once.
    assert_eq!(written.matches("= maybe#4();").count(), 1, "{written}");
    assert_eq!(written.matches("put#6(omitted);").count(), 2, "{written}");
    assert!(!written.contains("put#6(maybe"), "{written}");
    // So is any call whose value a statement drops, as hosts write no
    // conditional expression as a statement (Java, C#).
    assert!(written.contains("shown#1(2, omitted);"), "{written}");
    assert!(
        written.contains("shown#1(2, (nonNull(m#9)): Int32);"),
        "{written}"
    );
    // Nothing nullable for a defaulted parameter, nothing new.
    let plain = DEFAULTS
        .replace("put#6(maybe#4());", "put#6(1);")
        .replace("shown#1(2, m#9);", "shown#1(2, 3);")
        .replace("shown#1(tick#5(), m#9)", "shown#1(tick#5(), 2)");
    assert!(temper_tmpl::defaults::lower(&text::read(&plain).unwrap(), &|_, _, _| true).is_none());
}

const NARROWS: &str = "tmpl 1 model 1 library narrows 0.1.0

module narrows#0 {
  fn narrows#1(i#2: Int32, f#3: Int32?): Int32 {
    let e#4: Int32? = (if (isNull((asNullable(i#2)): Int32?)) (null): Int32? else (asNullable(i#2)): Int32?): Int32?;
    let g#5: Int32? = f#3;
    return %Int32.add((if (isNull(e#4)) 0 else (nonNull(e#4)): Int32): Int32, (if (isNull(g#5)) 0 else (nonNull(g#5)): Int32): Int32);
  }

  init {}
}
";

#[test]
fn folds_all_and_narrows_lets_folds_made_never_null() {
    let program = text::read(NARROWS).unwrap();
    let problems = validate(&program, &Profile::full());
    assert!(problems.is_empty(), "{problems:#?}");
    let folded = temper_tmpl::null_checks::fold_all(&program).expect("checks to fold");
    let problems = validate(&folded, &Profile::full());
    assert!(problems.is_empty(), "{problems:#?}");
    let written = text::write(&folded);
    // `e`, never null once `i`'s check folds, is an `Int32`, and its own
    // check folds in the next round; `g`, nullable as written, stays so.
    assert!(written.contains("let e#4: Int32 = i#2;"), "{written}");
    assert!(written.contains("let g#5: Int32? = f#3;"), "{written}");
    assert!(written.contains("isNull(g#5)"), "{written}");
    assert!(!written.contains("isNull(e#4)"), "{written}");
    assert!(!written.contains("nonNull(e#4)"), "{written}");
}

/// A chain of `let`s, each never null once the one before is narrowed:
/// [`temper_tmpl::null_checks::fold_all`] folds rounds until nothing
/// changes, however long the chain.
#[test]
fn folds_all_to_a_fixed_point() {
    let mut lets = String::new();
    let mut last = "(asNullable(i#2)): Int32?".to_string();
    for k in 0..8 {
        let id = 10 + k;
        lets += &format!(
            "    let e#{id}: Int32? = (if (isNull({last})) (null): Int32? else {last}): Int32?;\n"
        );
        last = format!("e#{id}");
    }
    let text = format!(
        "tmpl 1 model 1 library chain 0.1.0

module chain#0 {{
  fn chain#1(i#2: Int32): Int32 {{
{lets}    return (if (isNull({last})) 0 else (nonNull({last})): Int32): Int32;
  }}

  init {{}}
}}
"
    );
    let program = text::read(&text).unwrap();
    let problems = validate(&program, &Profile::full());
    assert!(problems.is_empty(), "{problems:#?}");
    let folded = temper_tmpl::null_checks::fold_all(&program).expect("checks to fold");
    let problems = validate(&folded, &Profile::full());
    assert!(problems.is_empty(), "{problems:#?}");
    let written = text::write(&folded);
    assert!(!written.contains("isNull"), "{written}");
    assert!(!written.contains("Int32?"), "{written}");
}

/// The predicate decides by the checked value, not only its type, as
/// Java's `int` local is a primitive but a generic call's `Integer`
/// result isn't: only the local's check folds here.
#[test]
fn folds_where_the_value_is_picked() {
    let program = text::read(CHECKS).unwrap();
    let local =
        |p: &temper_tmpl::Program, n| matches!(p.nodes.get(n), temper_tmpl::Node::Local { .. });
    let folded = temper_tmpl::null_checks::fold_where(&program, &local).expect("checks to fold");
    let problems = validate(&folded, &Profile::full());
    assert!(problems.is_empty(), "{problems:#?}");
    let written = text::write(&folded);
    assert!(!written.contains("isNull((asNullable(i#3))"), "{written}");
    assert!(!written.contains("isNull((asNullable(i#11))"), "{written}");
    assert!(
        written.contains("isNull((asNullable(tick#1()))"),
        "{written}"
    );
}

const REDUCES: &str = "tmpl 1 model 1 library reduces 0.1.0

module reduces#0 {
  fn tick#1(): Int32 {
    return 1;
  }

  fn spin#2(i#3: Int32): Int32 {
    loop#4: while (%Boolean.not(isNull((asNullable(i#3)): Int32?))) {
      if (%Int32.lt(tick#1(), 3)) {
        return 1;
      }
    }
    return 2;
  }

  fn spinBreak#5(i#6: Int32): Int32 {
    loop#7: while (%Boolean.not(isNull((asNullable(i#6)): Int32?))) {
      if (%Int32.lt(tick#1(), 3)) {
        break loop#7;
      }
    }
    return 3;
  }

  fn absorbs#8(f#9: Boolean, i#10: Int32): Int32 {
    var n#11: Int32 = 0;
    if (f#9 || %Boolean.not(isNull((asNullable(i#10)): Int32?))) {
      n#11 = 4;
    }
    if (%Int32.lt(tick#1(), 2) && isNull((asNullable(i#10)): Int32?)) {
      n#11 = 5;
    }
    loop#12: do {
      n#11 = %Int32.add(n#11, 6);
    } while (isNull((asNullable(i#10)): Int32?));
    return n#11;
  }

  init {}
}
";

/// What a folded check decides, reduced so hosts' linters see no dead
/// code: statements after a `while (true)` that nothing breaks out of
/// dropped (rustc's `unreachable_code`), but kept after one with a
/// `break`; `a || true` and `a && false` their outcome after what of `a`
/// must run (clippy's `needless_bool`); and `do … while (false)` its
/// body.
#[test]
fn reduces_dead_code_after_folds() {
    let program = text::read(REDUCES).unwrap();
    let problems = validate(&program, &Profile::full());
    assert!(problems.is_empty(), "{problems:#?}");
    let folded =
        temper_tmpl::null_checks::fold_where(&program, &|_, _| true).expect("checks to fold");
    let problems = validate(&folded, &Profile::full());
    assert!(problems.is_empty(), "{problems:#?}");
    let written = text::write(&folded);
    assert!(!written.contains("return 2;"), "{written}");
    assert!(written.contains("return 3;"), "{written}");
    assert!(written.contains("n#11 = 4;"), "{written}");
    assert!(!written.contains("n#11 = 5;"), "{written}");
    assert!(!written.contains("||"), "{written}");
    assert!(!written.contains("&&"), "{written}");
    assert!(!written.contains("do {"), "{written}");
    assert!(written.contains("n#11 = %Int32.add(n#11, 6);"), "{written}");
    // `tick()` still runs, once in each loop and once for the `&&`, and
    // is declared.
    assert_eq!(written.matches("tick#1()").count(), 4, "{written}");
}

const PICKED_DEFAULTS: &str = "tmpl 1 model 1 library picked 0.1.0

uses `temper-core`#10 0.1.0 {
  connected fn native#1(a: Int32?, at?: Int32): Int32;
  connected fn helper#2(at?: Int32): Int32;
}

module picked#0 {
  fn calls#8(m#9: Int32?, k#3: Int32): Int32 {
    return %Int32.add(native#1((asNullable(k#3)): Int32?, m#9), helper#2(m#9));
  }

  init {}
}
";

/// Only the calls the target's predicate names are lowered, as one
/// whose host takes null for the defaulted argument passes it through;
/// and a value made nullable or upcast from a settled one is settled too,
/// so read again in each choice, not held.
#[test]
fn lowers_only_picked_defaulted_args() {
    let program = text::read(PICKED_DEFAULTS).unwrap();
    let problems = validate(&program, &Profile::full());
    assert!(problems.is_empty(), "{problems:#?}");
    let native = |p: &temper_tmpl::Program, callee, _: usize| p.name(callee) == "native";
    let lowered = temper_tmpl::defaults::lower(&program, &native).expect("calls to lower");
    let problems = validate(&lowered, &Profile::full());
    assert!(problems.is_empty(), "{problems:#?}");
    let written = text::write(&lowered);
    assert!(written.contains("helper#2(m#9)"), "{written}");
    assert!(
        written.contains("native#1((asNullable(k#3)): Int32?, omitted)"),
        "{written}"
    );
    assert!(!written.contains("let "), "{written}");
    assert!(temper_tmpl::defaults::lower(&program, &|_, _, _| false).is_none());
}

const RUNS_FIRST: &str = "tmpl 1 model 1 library runs 0.1.0

module runs#0 {
  fn tick#1(): Int32 {
    return 1;
  }

  fn spinCall#2(n#3: Int32): Int32 {
    loop#4: while (%Boolean.not(isNull((asNullable(tick#1())): Int32?))) {
      if (%Int32.lt(n#3, 3)) {
        return 1;
      }
    }
    return 7;
  }

  fn orCall#5(f#6: Boolean): Boolean {
    return f#6 || %Boolean.not(isNull((asNullable(tick#1())): Int32?));
  }

  fn andCall#7(f#8: Boolean): Boolean {
    return f#8 && isNull((asNullable(tick#1())): Int32?);
  }

  init {}
}
";

/// A folded check whose value still runs, a call's: a `while` on its
/// `true` is a `while (true)` that runs the call first each time round,
/// so hosts see it as endless, and what follows goes (Java's "missing
/// return statement" for a `while` on `{ tick(); true }`); and `a || it`
/// and `a && it` run the call only where `a` doesn't decide, so they
/// stay.
#[test]
fn keeps_what_checks_that_run_calls_decide() {
    let program = text::read(RUNS_FIRST).unwrap();
    let problems = validate(&program, &Profile::full());
    assert!(problems.is_empty(), "{problems:#?}");
    let folded =
        temper_tmpl::null_checks::fold_where(&program, &|_, _| true).expect("checks to fold");
    let problems = validate(&folded, &Profile::full());
    assert!(problems.is_empty(), "{problems:#?}");
    let written = text::write(&folded);
    assert!(
        written.contains("loop#4: while (true) {\n      tick#1();\n      if"),
        "{written}"
    );
    assert!(!written.contains("return 7;"), "{written}");
    assert!(written.contains("f#6 ||"), "{written}");
    assert!(written.contains("f#8 &&"), "{written}");
    assert_eq!(written.matches("tick#1()").count(), 4, "{written}");
}
