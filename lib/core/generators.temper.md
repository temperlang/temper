# Generators and promises

Generators, which compute results step by step, and promises, placeholders
for values that may not be known yet, as `async` and `await` use them.

## GeneratorResult

*GeneratorResult* is one of a sequence of results from a [snippet/type/Generator].

    @partialImu
    @connected
    export sealed interface GeneratorResult<YIELD extends AnyValue> {}

## Generator

*Generator* is a multi-step computation that may be scheduled for a step by calling the
[snippet/type/Generator/method/next] method.

Block lambdas that extend [snippet/type/GeneratorFn] specify factories
for *Generator*s whose bodies may throw what they declare, or if they
declare nothing, for [snippet/type/SafeGenerator]s.

Terminology note:
Coroutines may be represented as *Generator*s where
[snippet/type/Generator/method/next]
starts or resumes computation and the coroutine pauses itself
when done with the step.
We avoid the term "coroutine" because many programmers associate it
narrowly with a kind of parallelism.

    @connected
    export interface Generator<YIELD extends AnyValue> {
      /**
       * Starts/resumes the computation and runs until it pauses or completes.
       *
       * If the computation was [snippet/type/Generator/property/done] prior
       * to the start of the call or it is done at the end, returns [snippet/type/DoneResult].
       * This is the case for a [snippet/type/GeneratorFn] that
       * [returns][snippet/builtin/return].
       *
       * If the computation pauses, returns the value associated with the
       * decision to pause.
       * For a [snippet/type/GeneratorFn], this is the value passed to
       * [snippet/builtin/yield].  If a *GeneratorFn* throws, the call to
       * next throws a [snippet/type/BrokenGenerator] whose cause is what it
       * threw, and the generator is done.
       */
      @connected
      public next(): GeneratorResult<YIELD> throws BrokenGenerator;
      /**
       * True if subsequent calls to [snippet/type/Generator/method/next]
       * would do no work and return a [snippet/type/DoneResult].
       *
       * That "if" is not an "if and only if" because in the case where a
       * [snippet/type/GeneratorFn] body yielded just before its return,
       * *done* may be [snippet/builtin/false] but a subsequent call to
       * *next* would return a *DoneResult* and reading *done* after that
       * would get [snippet/builtin/true].
       */
      @connected
      public done: Boolean;
      /**
       * Should be called once it is realized that
       * [snippet/type/Generator/method/next] is not going to be called
       * again to release resources needed by *next*.
       *
       * After *close* exits, [snippet/type/Generator/property/done]
       * will be [snippet/builtin/true].
       */
      @connected
      public close(): Void;
    }

## SafeGenerator

*SafeGenerator* is a variant of [snippet/type/Generator] that can't fail
when computing the next result. Its *next* still throws, as
*Generator*'s does; its *nextSafe* doesn't.

    @connected
    export interface SafeGenerator<YIELD extends AnyValue> extends Generator<YIELD> {
      /**
       * Starts/resumes the computation and runs until it pauses or completes.
       *
       * If the computation was [snippet/type/Generator/property/done] prior
       * to the start of the call or it is done at the end, returns [snippet/type/DoneResult].
       * This is the case for a [snippet/type/GeneratorFn] that
       * [returns][snippet/builtin/return].
       *
       * If the computation pauses, returns the value associated with the
       * decision to pause.
       * For a [snippet/type/GeneratorFn], this is the value passed to
       * [snippet/builtin/yield].
       */
      @connected
      public next(): GeneratorResult<YIELD> throws BrokenGenerator {
        nextSafe()
      }

      @connected
      public nextSafe(): GeneratorResult<YIELD>;
    }

## ValueResult

*ValueResult* is a result produced from [snippet/type/Generator/method/next] when there is a value to produce and
[snippet/type/Generator/property/done] is [snippet/builtin/false].

    @partialImu
    @connected
    export class ValueResult<YIELD extends AnyValue> extends GeneratorResult<YIELD> {
      public value: YIELD;
      @connected
      public constructor(value: YIELD): Void {
        this.value = value;
      }
    }

## DoneResult

*DoneResult* is a result produced from [snippet/type/Generator/method/next] when there is no value to produce and
[snippet/type/Generator/property/done] is [snippet/builtin/true].

    @imu
    @connected
    export class DoneResult<YIELD extends AnyValue> extends GeneratorResult<YIELD> {
      private constructor();
    }

`doneResult` gives a [snippet/type/DoneResult], a generator's result once it is done,
the only way to make one.

    @connected
    export let doneResult<YIELD extends AnyValue>(): DoneResult<YIELD> { new DoneResult<YIELD>() }

## GeneratorFnWrapper

*GeneratorStep* is what a *GeneratorFnWrapper* calls for each result:
its generator's body, run to its next pause. A generator literal wraps
what its body throws in a [snippet/type/BrokenGenerator] itself, so its
step throws only that.

    @fun interface GeneratorStep<YIELD extends AnyValue>(): GeneratorResult<YIELD> throws BrokenGenerator;

*GeneratorFnWrapper* wraps a [snippet/type/GeneratorFn] as a [snippet/type/Generator].

    class GeneratorFnWrapper<YIELD extends AnyValue>
        extends Generator<YIELD> {
      private let generatorFn: GeneratorStep<YIELD>;
      private var _done: Boolean = false;

      public constructor(generatorFn: GeneratorStep<YIELD>) {
        this.generatorFn = generatorFn;
      }

      public next(): GeneratorResult<YIELD> throws BrokenGenerator {
        if (this._done) {
          return doneResult<YIELD>();
        }
        this._done = true; // GeneratorFns are not re-entrant.
        let result: GeneratorResult<YIELD> = try generatorFn();
        when (result) {
          is ValueResult<YIELD> -> do { this._done = false }
          is DoneResult<YIELD> -> void
        }
        return result;
      }

      public get done(): Boolean { this._done }

      public close(): Void {
        // TODO: Stop a paused generatorFn at its pause point.
        // For now, closing does nothing.
      }
    }

## SafeGeneratorFnWrapper

*SafeGeneratorFnWrapper* is like *GeneratorFnWrapper* but wraps as a [snippet/type/SafeGenerator].

    class SafeGeneratorFnWrapper<YIELD extends AnyValue>
        extends SafeGenerator<YIELD> {
      private let generatorFn: Supplier<GeneratorResult<YIELD>>;
      private var _done: Boolean = false;

      public constructor(generatorFn: Supplier<GeneratorResult<YIELD>>) {
        this.generatorFn = generatorFn;
      }

      public nextSafe(): GeneratorResult<YIELD> {
        if (this._done) {
          return doneResult<YIELD>();
        }
        this._done = true; // GeneratorFns are not re-entrant.
        let result: GeneratorResult<YIELD> = generatorFn();
        when (result) {
          is ValueResult<YIELD> -> do { this._done = false }
          is DoneResult<YIELD> -> void
        }
        return result;
      }

      public get done(): Boolean { this._done }

      public close(): Void {
        // TODO: Stop a paused generatorFn at its pause point.
        // For now, closing does nothing.
      }
    }

## Promise

*Promise* is a placeholder for a value that may not be known yet.

This class provides no methods that introspect over whether that
value is available or what it is.
Use [builtin/await] to get at the value asynchronously, which throws a
[snippet/type/BrokenPromise] if the promise is broken.

    @connected
    export class Promise<R extends AnyValue> {
      private constructor();
    }

## PromiseBuilder

*PromiseBuilder* contains a promise that may be shared, but the
builder itself may be withheld.

Security note: in some target languages, there is no distinction between
promises and promise builders.  In those languages, native code that
receives a promise builder's promise might be able to preempt completion
meaning that third-parties that await on promise get the preemptively
provided resolution instead of that provided by the owner of the promise
builder.

    @connected
    export class PromiseBuilder<R extends AnyValue> {
      @connected
      public get promise(): Promise<R>;
      @connected
      public constructor(): Void;

      @connected
      public complete(completion: R): Void;

      /** Breaks the promise, so [builtin/await] of it throws a [snippet/type/BrokenPromise]. */
      @connected
      public breakPromise(): Void;
    }
