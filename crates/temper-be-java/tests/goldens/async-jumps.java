package async_jumps;

import java.util.List;
import java.util.Optional;
import java.util.concurrent.CompletableFuture;
import java.util.function.Function;
import java.util.function.Supplier;
import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.Console;
import temper.core.Generator;
import temper.core.Generator.DoneResult;
import temper.core.Generator.Result;
import temper.core.Generator.ValueResult;
import temper.core.LateInit;
import temper.core.Nullable;

public final class AsyncJumpsGlobal {
    private AsyncJumpsGlobal() {}

    static final Console console;

    static CompletableFuture<Integer> soon(int n) {
        CompletableFuture<Integer> pb = new CompletableFuture<>();
        Supplier<Generator<Optional<? super Object>>> fn = () -> {
            class CaseIndexCell {
                int value;
            }
            final CaseIndexCell caseIndex = new CaseIndexCell();
            caseIndex.value = 0;
            Function<Generator<Optional<? super Object>>, Result<Optional<? super Object>>> convertedCoroutine = generator -> {
                int caseIndexLocal = caseIndex.value;
                caseIndex.value = -1;
                switch (caseIndexLocal) {
                    case 0:
                        if (n < 0) {
                            pb.completeExceptionally(Core.bubble());
                        } else {
                            pb.complete(n * 2);
                        }
                        return DoneResult.get();
                    default:
                        return DoneResult.get();
                }
            };
            return Core.safeAdaptGeneratorFn(convertedCoroutine::apply);
        };
        Core.runAsync(fn);
        return pb;
    }

    static void returning(int n) {
        Supplier<Generator<Optional<? super Object>>> fn = () -> {
            class CaseIndexCell {
                int value;
            }
            final CaseIndexCell caseIndex = new CaseIndexCell();
            caseIndex.value = 0;
            class GotCell {
                int value;
            }
            final GotCell got = new GotCell();
            got.value = 0;
            class HeldCell {
                @Nullable Integer value;
            }
            final HeldCell held = new HeldCell();
            held.value = null;
            class AwaitedCell {
                @LateInit CompletableFuture<Integer> value;
            }
            final AwaitedCell awaited = new AwaitedCell();
            Function<Generator<Optional<? super Object>>, Result<Optional<? super Object>>> convertedCoroutine = generator -> {
                while (true) {
                    int caseIndexLocal = caseIndex.value;
                    caseIndex.value = -1;
                    switch (caseIndexLocal) {
                        case 0:
                            held.value = null;
                            caseIndex.value = 2;
                            break;
                        case 1:
                            if (held.value == null) {
                                console.log("returning " + n + ": broken");
                                return DoneResult.get();
                            } else {
                                got.value = held.value;
                            }
                            console.log("returning " + n + ": got " + got.value);
                            return DoneResult.get();
                        case 2:
                            try {
                                awaited.value = soon(n);
                                caseIndex.value = 3;
                                Core.awakeUpon(awaited.value, generator);
                                return new ValueResult<>(Optional.empty());
                            } catch (RuntimeException ignored) {
                                caseIndex.value = 1;
                            }
                            break;
                        case 3:
                            try {
                                held.value = Core.getPromiseResult(awaited.value);
                                caseIndex.value = 1;
                            } catch (RuntimeException ignored2) {
                                caseIndex.value = 1;
                            }
                            break;
                        default:
                            return DoneResult.get();
                    }
                }
            };
            return Core.safeAdaptGeneratorFn(convertedCoroutine::apply);
        };
        Core.runAsync(fn);
    }

    static void branching(int n) {
        Supplier<Generator<Optional<? super Object>>> fn = () -> {
            class CaseIndexCell {
                int value;
            }
            final CaseIndexCell caseIndex = new CaseIndexCell();
            caseIndex.value = 0;
            class FirstCell {
                int value;
            }
            final FirstCell first = new FirstCell();
            first.value = 0;
            class SizeCell {
                @LateInit String value;
            }
            final SizeCell size = new SizeCell();
            size.value = "";
            class AwaitedCell {
                @LateInit CompletableFuture<Integer> value;
            }
            final AwaitedCell awaited = new AwaitedCell();
            Function<Generator<Optional<? super Object>>, Result<Optional<? super Object>>> convertedCoroutine = generator -> {
                while (true) {
                    int caseIndexLocal = caseIndex.value;
                    caseIndex.value = -1;
                    switch (caseIndexLocal) {
                        case 0:
                            try {
                                awaited.value = soon(1);
                                caseIndex.value = 3;
                                Core.awakeUpon(awaited.value, generator);
                                return new ValueResult<>(Optional.empty());
                            } catch (RuntimeException ignored) {
                                caseIndex.value = 1;
                            }
                            break;
                        case 1:
                            first.value = -1;
                            caseIndex.value = 2;
                            break;
                        case 2:
                            if (n > first.value) {
                                console.log("branching " + n + ": big");
                                return DoneResult.get();
                            } else {
                                size.value = "small";
                            }
                            console.log("branching " + n + ": " + size.value);
                            return DoneResult.get();
                        case 3:
                            try {
                                first.value = Core.getPromiseResult(awaited.value);
                                caseIndex.value = 2;
                            } catch (RuntimeException ignored2) {
                                caseIndex.value = 1;
                            }
                            break;
                        default:
                            return DoneResult.get();
                    }
                }
            };
            return Core.safeAdaptGeneratorFn(convertedCoroutine::apply);
        };
        Core.runAsync(fn);
    }

    static void bubbling(int n) {
        Supplier<Generator<Optional<? super Object>>> fn = () -> {
            class CaseIndexCell {
                int value;
            }
            final CaseIndexCell caseIndex = new CaseIndexCell();
            caseIndex.value = 0;
            class GotCell {
                int value;
            }
            final GotCell got = new GotCell();
            got.value = 0;
            class AwaitedCell {
                @LateInit CompletableFuture<Integer> value;
            }
            final AwaitedCell awaited = new AwaitedCell();
            Function<Generator<Optional<? super Object>>, Result<Optional<? super Object>>> convertedCoroutine = generator -> {
                while (true) {
                    int caseIndexLocal = caseIndex.value;
                    caseIndex.value = -1;
                    switch (caseIndexLocal) {
                        case 0:
                            try {
                                awaited.value = soon(n);
                                caseIndex.value = 4;
                                Core.awakeUpon(awaited.value, generator);
                                return new ValueResult<>(Optional.empty());
                            } catch (RuntimeException ignored) {
                                caseIndex.value = 2;
                            }
                            break;
                        case 1:
                            console.log("bubbling " + n + ": caught");
                            caseIndex.value = -1;
                            break;
                        case 2:
                            try {
                                console.log("bubbling " + n + ": broken");
                                throw Core.bubble();
                            } catch (RuntimeException ignored2) {
                                caseIndex.value = 1;
                            }
                            break;
                        case 3:
                            try {
                                console.log("bubbling " + n + ": got " + got.value);
                                caseIndex.value = -1;
                            } catch (RuntimeException ignored3) {
                                caseIndex.value = 1;
                            }
                            break;
                        case 4:
                            try {
                                got.value = Core.getPromiseResult(awaited.value);
                                caseIndex.value = 3;
                            } catch (RuntimeException ignored4) {
                                caseIndex.value = 2;
                            }
                            break;
                        default:
                            return DoneResult.get();
                    }
                }
            };
            return Core.safeAdaptGeneratorFn(convertedCoroutine::apply);
        };
        Core.runAsync(fn);
    }

    static String shown(@Nullable Integer n) {
        if (n == null) {
            return "none";
        } else {
            return Integer.toString(n);
        }
    }

    static void panicking(int n) {
        Supplier<Generator<Optional<? super Object>>> fn = () -> {
            class CaseIndexCell {
                int value;
            }
            final CaseIndexCell caseIndex = new CaseIndexCell();
            caseIndex.value = 0;
            class GotCell {
                @Nullable Integer value;
            }
            final GotCell got = new GotCell();
            got.value = null;
            class AwaitedCell {
                @LateInit CompletableFuture<Integer> value;
            }
            final AwaitedCell awaited = new AwaitedCell();
            Function<Generator<Optional<? super Object>>, Result<Optional<? super Object>>> convertedCoroutine = generator -> {
                while (true) {
                    int caseIndexLocal = caseIndex.value;
                    caseIndex.value = -1;
                    switch (caseIndexLocal) {
                        case 0:
                            try {
                                awaited.value = soon(n);
                                caseIndex.value = 3;
                                Core.awakeUpon(awaited.value, generator);
                                return new ValueResult<>(Optional.empty());
                            } catch (RuntimeException ignored) {
                                caseIndex.value = 1;
                            }
                            break;
                        case 1:
                            console.log("unreached");
                            throw new AssertionError("panic");
                        case 2:
                            console.log("panicking " + n + ": got " + shown(got.value));
                            return DoneResult.get();
                        case 3:
                            try {
                                got.value = Core.getPromiseResult(awaited.value);
                                caseIndex.value = 2;
                            } catch (RuntimeException ignored2) {
                                caseIndex.value = 1;
                            }
                            break;
                        default:
                            return DoneResult.get();
                    }
                }
            };
            return Core.safeAdaptGeneratorFn(convertedCoroutine::apply);
        };
        Core.runAsync(fn);
    }

    static void summing(int last) {
        Supplier<Generator<Optional<? super Object>>> fn = () -> {
            class CaseIndexCell {
                int value;
            }
            final CaseIndexCell caseIndex = new CaseIndexCell();
            caseIndex.value = 0;
            class SumCell {
                int value;
            }
            final SumCell sum = new SumCell();
            sum.value = 0;
            class ICell {
                int value;
            }
            final ICell i = new ICell();
            i.value = 0;
            class GotCell {
                int value;
            }
            final GotCell got = new GotCell();
            got.value = 0;
            class Got2Cell {
                int value;
            }
            final Got2Cell got2 = new Got2Cell();
            got2.value = 0;
            class AwaitedCell {
                @LateInit CompletableFuture<Integer> value;
            }
            final AwaitedCell awaited = new AwaitedCell();
            class Awaited2Cell {
                @LateInit CompletableFuture<Integer> value;
            }
            final Awaited2Cell awaited2 = new Awaited2Cell();
            Function<Generator<Optional<? super Object>>, Result<Optional<? super Object>>> convertedCoroutine = generator -> {
                while (true) {
                    int caseIndexLocal = caseIndex.value;
                    caseIndex.value = -1;
                    switch (caseIndexLocal) {
                        case 0:
                            sum.value = 0;
                            caseIndex.value = 3;
                            break;
                        case 1:
                            sum.value = -sum.value;
                            caseIndex.value = 2;
                            break;
                        case 2:
                            console.log("summing to " + last + ": " + sum.value);
                            return DoneResult.get();
                        case 3:
                            try {
                                i.value = 3;
                                caseIndex.value = 4;
                            } catch (RuntimeException ignored) {
                                caseIndex.value = 1;
                            }
                            break;
                        case 4:
                            try {
                                if (i.value >= last) {
                                    caseIndex.value = 5;
                                } else {
                                    caseIndex.value = 6;
                                }
                            } catch (RuntimeException ignored2) {
                                caseIndex.value = 1;
                            }
                            break;
                        case 5:
                            try {
                                awaited.value = soon(i.value);
                                caseIndex.value = 7;
                                Core.awakeUpon(awaited.value, generator);
                                return new ValueResult<>(Optional.empty());
                            } catch (RuntimeException ignored3) {
                                caseIndex.value = 1;
                            }
                            break;
                        case 6:
                            try {
                                if (sum.value > 11) {
                                    caseIndex.value = 8;
                                } else {
                                    caseIndex.value = 9;
                                }
                            } catch (RuntimeException ignored4) {
                                caseIndex.value = 1;
                            }
                            break;
                        case 7:
                            try {
                                got.value = Core.getPromiseResult(awaited.value);
                                sum.value = sum.value + got.value;
                                i.value = i.value - 1;
                                caseIndex.value = 4;
                            } catch (RuntimeException ignored5) {
                                caseIndex.value = 1;
                            }
                            break;
                        case 8:
                            try {
                                awaited2.value = soon(50);
                                caseIndex.value = 10;
                                Core.awakeUpon(awaited2.value, generator);
                                return new ValueResult<>(Optional.empty());
                            } catch (RuntimeException ignored6) {
                                caseIndex.value = 1;
                            }
                            break;
                        case 9:
                            try {
                                caseIndex.value = 2;
                            } catch (RuntimeException ignored7) {
                                caseIndex.value = 1;
                            }
                            break;
                        case 10:
                            try {
                                got2.value = Core.getPromiseResult(awaited2.value);
                                sum.value = sum.value + got2.value;
                                caseIndex.value = 9;
                            } catch (RuntimeException ignored8) {
                                caseIndex.value = 1;
                            }
                            break;
                        default:
                            return DoneResult.get();
                    }
                }
            };
            return Core.safeAdaptGeneratorFn(convertedCoroutine::apply);
        };
        Core.runAsync(fn);
    }

    static CompletableFuture<Integer> pause() {
        return soon(1);
    }

    static {
        console = Core.getConsole(Logger.getLogger("async_jumps"));
        Supplier<Generator<Optional<? super Object>>> fn = () -> {
            class CaseIndexCell {
                int value;
            }
            final CaseIndexCell caseIndex = new CaseIndexCell();
            caseIndex.value = 0;
            class StepsCell {
                @LateInit List<Step> value;
            }
            final StepsCell steps = new StepsCell();
            class TurnsCell {
                int value;
            }
            final TurnsCell turns = new TurnsCell();
            turns.value = 0;
            class ICell {
                int value;
            }
            final ICell i = new ICell();
            i.value = 0;
            class JCell {
                int value;
            }
            final JCell j = new JCell();
            j.value = 0;
            class MoreCell {
                int value;
            }
            final MoreCell more = new MoreCell();
            more.value = 0;
            class AwaitedCell {
                @LateInit CompletableFuture<Integer> value;
            }
            final AwaitedCell awaited = new AwaitedCell();
            Function<Generator<Optional<? super Object>>, Result<Optional<? super Object>>> convertedCoroutine = generator -> {
                while (true) {
                    int caseIndexLocal = caseIndex.value;
                    caseIndex.value = -1;
                    switch (caseIndexLocal) {
                        case 0:
                            steps.value = List.<Step>of(() -> returning(1), () -> returning(-1), () -> branching(1), () -> branching(3), () -> bubbling(1), () -> bubbling(-1), () -> panicking(1), () -> summing(1), () -> summing(-1), () -> new Meter("meter").add(4), () -> new Gauge(0).fill(6));
                            turns.value = 0;
                            i.value = 0;
                            caseIndex.value = 1;
                            break;
                        case 1:
                            if (i.value < steps.value.size()) {
                                caseIndex.value = 2;
                            } else {
                                caseIndex.value = 3;
                            }
                            break;
                        case 2:
                            Core.listGet(steps.value, i.value).apply();
                            j.value = 0;
                            caseIndex.value = 4;
                            break;
                        case 3:
                            console.log("after " + turns.value + " turns");
                            return DoneResult.get();
                        case 4:
                            if (j.value < 12) {
                                caseIndex.value = 5;
                            } else {
                                caseIndex.value = 6;
                            }
                            break;
                        case 5:
                            try {
                                awaited.value = pause();
                                caseIndex.value = 9;
                                Core.awakeUpon(awaited.value, generator);
                                return new ValueResult<>(Optional.empty());
                            } catch (RuntimeException ignored) {
                                caseIndex.value = 7;
                            }
                            break;
                        case 6:
                            i.value = i.value + 1;
                            caseIndex.value = 1;
                            break;
                        case 7:
                            more.value = 0;
                            caseIndex.value = 8;
                            break;
                        case 8:
                            turns.value = turns.value + more.value;
                            j.value = j.value + 1;
                            caseIndex.value = 4;
                            break;
                        case 9:
                            try {
                                more.value = Core.getPromiseResult(awaited.value);
                                caseIndex.value = 8;
                            } catch (RuntimeException ignored2) {
                                caseIndex.value = 7;
                            }
                            break;
                        default:
                            return DoneResult.get();
                    }
                }
            };
            return Core.safeAdaptGeneratorFn(convertedCoroutine::apply);
        };
        Core.runAsync(fn);
    }
}
