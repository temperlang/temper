# Errors

Declared errors: the root `Error`, core's own root `CoreError`, and core's
error types. A function that may fail says what it throws; a bug, which no
caller should handle, is a [snippet/builtin/panic] instead.

## Error

*Error* is the root of declared error types: a function that declares
[*throws*][snippet/builtin/throws] an error type may `throw` a value of
it, and its callers handle it with `catch` or [snippet/builtin/orelse],
or pass it on.

Each error type is under one root: a sealed interface of its own
library that extends *Error* itself, as `sealed interface LookupError
extends Error {}`. A library may declare several. Classes extend a
root, or a sealed interface under one, whose classes are its variants,
never *Error* itself. An error type has no type parameters, and
extends one error type. *Error* itself isn't one a function may
throw.

An error is a value, whose fields say what went wrong. A bug, which
no caller should handle, is a [snippet/builtin/panic] instead.

    export interface Error {
      /**
       * What went wrong, for people, as a report of an error nothing
       * handles shows it. An error type may declare its own getter;
       * otherwise it's the type's name in lowercase words, then its public
       * fields' names and values, as `not found (key: y)` for
       * `class NotFound(public key: String) extends LookupError {}`.
       * A type's own `toString()` leaves the message as it is: it's how
       * Temper shows the error, as in `"${e}"`, and how C#, Java, and
       * JavaScript show it too, while Python's `str(e)`, Rust's
       * `Display`, C++'s `what()`, and Lua's `tostring(e)` stay the
       * message, and the `toString()` is a plain method there.
       */
      @connected
      public get message(): String;
      /**
       * The error that was being handled where this one was made and
       * thrown, by a `throw new` in a `catch` block or an
       * [snippet/builtin/orelse] fallback, or [snippet/builtin/null]:
       * none. Throwing an error that already exists never changes its
       * cause. Where a runtime throws an error for a host's own
       * exception, that may be its cause, as for std's *InvalidDate* on
       * C#, Java, and Python.
       */
      @connected
      public get cause(): Error?;
    }

## CoreError

*CoreError* is the root of core's own error types,
[snippet/type/MissingKey], [snippet/type/ParseError],
[snippet/type/InvalidCodePoint], [snippet/type/BrokenPromise], and
[snippet/type/BrokenGenerator]. They're for core's own operations: a
library declares its own error roots for its own conditions.

    export sealed interface CoreError extends Error {}

## MissingKey

*MissingKey* is what [snippet/type/Mapped/method/get] and
[snippet/type/MapBuilder/method/remove] throw when the key they're
given has no value: which keys a map holds depends on data, and
checking first costs a second lookup, so callers handle it, unlike a
list's index out of range, a bug, which panics. Like core's other
errors, it has no fields: its message, `missing key`, doesn't repeat
the key, which may be large or secret, and the caller has it.

    export class MissingKey extends CoreError {
      @connected
      public constructor() {}
    }

## ParseError

*ParseError* is what a conversion throws for a value it can't convert:
text that isn't a number of the type wanted, as `"x".toInt32()`, or a
number out of the type's range, as `1.0e300.toInt32()`. Its message
says what's wrong without repeating the input, as `invalid Int32` or
`out of Int32 range`. Callers that want a default write
`s.toInt32() orelse 0`, or `orelse null`.

    export class ParseError extends CoreError {
      @connected
      public constructor(message: String) {}
    }

## InvalidCodePoint

*InvalidCodePoint* is what [snippet/type/String/method/fromCodePoint],
[snippet/type/String/method/fromCodePoints], and
[snippet/type/StringBuilder/method/appendCodePoint] throw for a number
that isn't a Unicode scalar value: below 0, above 0x10FFFF, or a
surrogate, 0xD800 through 0xDFFF. Code points often come from decoded
data, as character references and escapes. Its message is
`invalid code point`.

    export class InvalidCodePoint extends CoreError {
      @connected
      public constructor() {}
    }

## BrokenPromise

*BrokenPromise* is what [snippet/builtin/await] throws for a promise
that's broken, by [snippet/type/PromiseBuilder/method/breakPromise] or
by the host, as for a network request that gets no response. It has
no fields: a broken promise doesn't say why.

    export class BrokenPromise extends CoreError {
      @connected
      public constructor() {}
    }

## BrokenGenerator

*BrokenGenerator* is what [snippet/type/Generator/method/next] throws
when the generator's body throws: its [snippet/type/Error/property/cause]
is the error the body threw, and the generator is done. It has no
other fields.

    export class BrokenGenerator extends CoreError {
      @connected
      public constructor() {}
    }
