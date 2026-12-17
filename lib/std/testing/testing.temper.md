# Temper test framework

## Test instance

We currently convert assert and check macro calls into method calls on a `Test`
instance.

    export class Test {

Recommended default Temper assert is soft, meaning that it records failures for
reporting but doesn't immediately end test execution on a false value. This lets
you check multiple conditions more easily.

      @connected
      public assert(success: Boolean, message: Supplier<String>): Void {
        if (!success) {
          _passing = false;
          _messages.add(message());
        }
      }

A test can also fail outright: `fail` records its message and ends the test
there, as a failure. Nothing in Temper can stop it, no `orelse` in the test or
in the code under test, so only the test runner sees it. Since `fail` never
returns, `if (n == null) { test.fail("no n") }` narrows `n` after the `if`.

      @connected
      public fail(message: String): Never<Void> {
        _passing = false;
        _messages.add(message);
        _failedOnAssert = true;
        bail()
      }

Typical hard asserts that end the test on false condition also are available,
failing as `fail` does.

      @connected
      public assertHard(
        success: Boolean,
        message: Supplier<String>,
      ): Void {
        if (!success) {
          fail(message());
        }
      }

To check that something panics, as reading past a list's end does, put it in
a block: `test.assertPanics { ls[5]; }` passes if the block panics. If the
block returns, the test fails, saying "expected a panic", or the message given
before the block, as in `test.assertPanics("past the end") { ls[5]; }` (a
trailing block goes to the last function parameter, so the message can be
last among the parameters, and left out). The block can't throw an error, so
it handles any itself, maybe by panicking: `parse("x") orelse panic()`. Like
`assert`, a failing `assertPanics` lets the test go on.

Only a panic in the block is caught, never one before or after it. As the
block can't throw an error, anything else that leaves it is a panic, so a
host's own exception counts as one, but a `test.fail` in the block, or a host
test framework's failed assertion, still ends the test (on Rust, a host's
`assert!` is a panic). This is for tests alone: what the block changed before
it panicked stays changed, maybe half done.

      @connected
      public assertPanics(
        block: PanicBlock,
        message: String = "expected a panic",
      ): Void {
        let panicked = panics(block);
        // The block ended the test, by `fail` or a hard assertion, which some
        // backends end the test by panicking.
        if (_failedOnAssert) { bail() }
        if (!panicked) {
          _passing = false;
          _messages.add(message);
        }
      }

Run a block, giving whether it panicked: whether anything but a test's failure
left it, which passes through, except where a test failure is a panic, as
`bail` ends a test by panicking on some.

      @connected
      private panics(block: PanicBlock): Boolean;

Harden and end current test on any pending failure if not previously hardened.
Backends typically insert calls to this if needed, but you can also call it
manually at any desired point in your test.

      @connected
      public softFailToHard(): Void {
        if (hasUnhandledFail) {
          _failedOnAssert = true;
          bail();
        }
      }

End the test with its failures. Backends customize how: each throws, or
panics, with the test's messages, as their test frameworks report failures,
in a way no `orelse` catches. The interpreter reports the messages as the
test's failure.

      @connected
      private bail(): Never<Void>;

You can check the current passing state of the test at any time. A test is
currently passing if all soft checks and hard asserts have been successful.

TODO Does this need to be function call syntax for macro purposes?

      @connected
      public get passing(): Boolean { _passing }

Messages access is presented as a function because it likely allocates. Also,
messages might be automatically constructed in some cases, so it's possibly
unwise to depend on their exact formatting.

      @connected
      public messages(): List<String> { _messages.toList() }

### Backend helper methods

Avoid using backend helper methods in user code. Their behavior might be
unreliable on some backends and/or have high risk of changing in future releases
of Temper.

      @connected
      public get failedOnAssert(): Boolean { _failedOnAssert }

Additional helper methods to simplify backend code generation in some contexts.

      public get hasUnhandledFail(): Boolean { !(_failedOnAssert || _passing) }

Simple helper to get multiple messages combined for now. We probably want to do
fancier things in the future, but this can simplify backends for now.

      public messagesCombined(): String? {
        if (_messages.isEmpty) {
          // Unexpected, but most backends can do something with null.
          null
        } else {
          _messages.join(", ") { it => it }
        }
      }

      private var _failedOnAssert: Boolean = false;
      private var _passing: Boolean = true;
      private _messages: ListBuilder<String> = new ListBuilder<String>();
    }

A *PanicBlock* is the block `assertPanics` runs, which can't throw an
error.

    @fun export interface PanicBlock(): Void;

## Running tests

Each target runs a module's tests with its own test framework, and the
interpreter with its own runner: each test gets a new *Test*, runs, and
then the async work it started runs as far as it can (no block is ready
to run and no I/O is in flight), so a soft `assert` in an `async` block
counts, and what ends a block abruptly (`fail`, a hard assertion, a
panic) fails the test that started it. Blocks still waiting for a
promise that nothing settles stay waiting. A test fails for its
failures, then what it threw, if anything: a test may throw any error,
whatever its body throws, which fails it saying the error's message.
