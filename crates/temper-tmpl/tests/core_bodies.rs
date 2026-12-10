use std::sync::Arc;
use temper_tmpl::core_bodies::{CoreBodies, apply};
use temper_tmpl::{DeclId, Node, Profile, Program, text, validate};

const BODIES: &str = "tmpl 1 model 1 library bodies 0.0.0

uses `temper-core`#1 0.1.0 {
  class Float64#2 {
    connected method toFloat32Bits#3(): Int32;
    connected method roundToFloat32#4(): Float64;
  }
  class Int32#5 {
    connected method min#6(other: Int32): Int32;
  }
}

module bodies#0 {
  fn helper#7(x#8: Int32): Int32 {
    return %Int32.add(x#8, 1);
  }

  fn toFloat32Bits#9(float64#10: Float64): Int32 {
    return helper#7(2);
  }

  fn roundToFloat32#11(float64#12: Float64): Float64 {
    return float64#12;
  }

  fn min#13(int32#14: Int32, other#15: Int32): Int32 {
    return other#15;
  }

  init {
  }
}
";

const USER: &str = "tmpl 1 model 1 library user 0.0.0

uses `temper-core`#1 0.1.0 {
  class Float64#2 {
    connected method toFloat32Bits#3(): Int32;
    connected method roundToFloat32#4(): Float64;
  }
  class Int32#5 {
    connected method min#6(other: Int32): Int32;
  }
}

module user#0 {
  export fn f#7(x#8: Float64): Int32 {
    return x#8.toFloat32Bits#3();
  }

  export fn g#9(n#10: Int32): Int32 {
    return n#10.min#6(1);
  }

  init {
  }
}
";

const TWO_MODULES: &str = "tmpl 1 model 1 library user 0.0.0

uses `temper-core`#1 0.1.0 {
  class Float64#2 {
    connected method toFloat32Bits#3(): Int32;
    connected method roundToFloat32#4(): Float64;
  }
  class Int32#5 {
    connected method min#6(other: Int32): Int32;
  }
}

module user#0 {
  export fn f#7(x#8: Float64): Int32 {
    return x#8.toFloat32Bits#3();
  }

  init {
  }
}

module other#9 in \"other\" {
  export fn g#10(x#11: Float64): Int32 {
    return x#11.toFloat32Bits#3();
  }

  init {
  }
}
";

fn user(forced: &[&str]) -> Program {
    with_bodies(USER, forced)
}

fn bodies() -> Arc<CoreBodies> {
    let bodies = text::read(BODIES).unwrap();
    let pairs = [(3, 9), (4, 11), (6, 13)].map(|(m, f)| (DeclId(m), DeclId(f)));
    Arc::new(CoreBodies::new(bodies, &pairs))
}

fn with_bodies(text: &str, forced: &[&str]) -> Program {
    let mut p = text::read(text).unwrap();
    p.core_bodies = Some(bodies);
    p.host.core_bodies = forced.iter().map(|q| q.to_string()).collect();
    p
}

fn connects(qname: &str) -> bool {
    qname == "core.type Int32.min()"
}

fn functions(p: &Program) -> Vec<&str> {
    functions_of(p, 0)
}

fn functions_of(p: &Program, module: usize) -> Vec<&str> {
    (p.modules[module].items.iter())
        .filter_map(|&item| match p.nodes.get(item) {
            Node::Function { decl, .. } => Some(p.name(decl)),
            _ => None,
        })
        .collect()
}

#[test]
fn only_reachable_unconnected_bodies_are_copied() {
    let p = apply(&user(&[]), connects).unwrap();
    assert_eq!(validate(&p, &Profile::full()), []);
    assert_eq!(functions(&p), ["helper", "toFloat32Bits", "f", "g"]);
    let written = text::write(&p);
    assert!(
        written.contains("return ~toFloat32Bits#12(x#8);"),
        "{written}"
    );
    assert!(written.contains(".min#6(1)"), "{written}");
}

#[test]
fn a_build_may_ask_for_bodies_in_place_of_connections() {
    let p = apply(&user(&["core.type Int32.min()"]), connects).unwrap();
    assert_eq!(validate(&p, &Profile::full()), []);
    assert_eq!(functions(&p), ["helper", "toFloat32Bits", "min", "f", "g"]);
}

/// Two modules calling one body each get their own copies of it and of
/// what it calls, with parameters of their own.
#[test]
fn each_module_has_copies_of_its_own() {
    let p = apply(&with_bodies(TWO_MODULES, &[]), connects).unwrap();
    assert_eq!(validate(&p, &Profile::full()), []);
    assert_eq!(functions_of(&p, 0), ["helper", "toFloat32Bits", "f"]);
    assert_eq!(functions_of(&p, 1), ["helper", "toFloat32Bits", "g"]);
}

/// Core's bodies aren't made for a program whose calls of core's members
/// all go to the backend's connections.
#[test]
fn bodies_are_made_only_where_needed() {
    let mut p = text::read(USER).unwrap();
    p.core_bodies = Some(|| panic!("core's bodies made"));
    assert!(apply(&p, |_| true).is_none());
}

#[test]
fn nothing_changes_where_every_body_called_is_connected() {
    let p = user(&[]);
    assert!(apply(&p, |q| q != "core.type Float64.roundToFloat32()").is_none());
}
