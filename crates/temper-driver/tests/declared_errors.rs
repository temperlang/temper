//! A program with only core's `Error` isn't one that uses declared
//! errors (RFC 164). Each backend's own functional tests translate and
//! run the testkit's declared-error programs.

use temper_tmpl::{Profile, text, validate};

/// A program with only core's `Error`, which it never throws, isn't one
/// that uses declared errors.
#[test]
fn core_error_alone_is_not_declared_errors() {
    let p = text::read(
        "tmpl 1 model 1 library plain 0.1.0

uses `temper-core`#2 0.1.0 {
  interface Error#3 {
    connected get message#4(): String;
    connected get cause#5(): Error#3?;
  }
}

module plain#0 {
  fn f#1(): Int32 {
    return 1;
  }

  init {}
}
",
    )
    .unwrap();
    assert_eq!(validate(&p, &Profile::full()), []);
    assert_eq!(temper_tmpl::declared_errors::first_use(&p), None);
}
