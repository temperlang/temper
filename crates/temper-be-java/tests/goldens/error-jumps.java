package error_jumps;

import java.util.ArrayList;
import java.util.List;
import java.util.Optional;
import java.util.concurrent.CompletableFuture;
import java.util.function.Function;
import java.util.function.Supplier;
import java.util.logging.Logger;
import temper.core.BrokenGenerator;
import temper.core.BrokenPromise;
import temper.core.Core;
import temper.core.Core.Console;
import temper.core.Generator;
import temper.core.Generator.DoneResult;
import temper.core.Generator.Result;
import temper.core.Generator.ValueResult;
import temper.core.Nullable;

public final class ErrorJumpsGlobal {
    private ErrorJumpsGlobal() {}

    static final Console console;

    public static int lookup(String key) throws NotFound {
        if (key.equals("a")) {
            return 1;
        }
        throw new NotFound(key);
    }

    public static String scan(List<String> keys) {
        String out = "";
        {
            int length = keys.size();
            int i = 0;
            while (i < length) {
                String k = Core.listGet(keys, i);
                i = i + 1;
                try {
                    if (k.equals("stop")) {
                        break;
                    }
                    out = out + lookup(k);
                } catch (NotFound e) {
                    out = out + "!" + e.key;
                }
            }
        }
        return out;
    }

    static int found(String k) {
        try {
            if (lookup(k) == 1) {
                return 10;
            }
        } catch (NotFound ignored) {
            console.log("no " + k);
        }
        return 0;
    }

    static String noisy(String k) {
        console.log("made " + k);
        return k;
    }

    static String skim(List<String> keys) {
        String out = "";
        {
            int i = 0;
            while (i < keys.size()) {
                String k = Core.listGet(keys, i);
                try {
                    if (k.equals("z")) {
                        throw new NotFound(noisy(k));
                    }
                    if (k.equals("stop")) {
                        break;
                    }
                    try {
                        if (k.equals("y")) {
                            throw new NotFound(noisy(k));
                        }
                        if (k.equals("skip")) {
                            i = i + 1;
                            continue;
                        }
                    } catch (NotFound ignored) {
                        out = out + "!";
                    }
                    out = out + k;
                } catch (NotFound ignored2) {
                    console.log("fallback");
                }
                i = i + 1;
            }
        }
        return out;
    }

    static int checked(int n) throws TooBig {
        if (n > 2) {
            throw new TooBig(n);
        }
        return n;
    }

    static Generator<Integer> generated(Supplier<Generator<Integer>> make) {
        return make.get();
    }

    static CompletableFuture<Integer> resolved(int n) {
        CompletableFuture<Integer> b = new CompletableFuture<>();
        b.complete(n);
        return b;
    }

    static CompletableFuture<Integer> broken() {
        CompletableFuture<Integer> b = new CompletableFuture<>();
        b.completeExceptionally(new BrokenPromise());
        return b;
    }

    static {
        console = Core.getConsole(Logger.getLogger("error_jumps"));
        console.log(scan(List.<String>of("a", "x", "stop", "a")));
        console.log(found("x") + " " + found("a"));
        console.log(skim(List.<String>of("a", "z", "y", "skip", "b", "stop", "c")));
        Supplier<Generator<Integer>> fn = () -> {
            class CaseIndexCell {
                int value;
            }
            final CaseIndexCell caseIndex = new CaseIndexCell();
            caseIndex.value = 0;
            class ICell {
                int value;
            }
            final ICell i = new ICell();
            i.value = 0;
            class ECell {
                @Nullable TooBig value;
            }
            final ECell e = new ECell();
            e.value = null;
            class TCell {
                int value;
            }
            final TCell t = new TCell();
            t.value = 0;
            Function<Generator<Integer>, Result<Integer>> convertedCoroutine = generator -> {
                while (true) {
                    int caseIndexLocal = caseIndex.value;
                    caseIndex.value = -1;
                    switch (caseIndexLocal) {
                        case 0:
                            i.value = 1;
                            caseIndex.value = 1;
                            break;
                        case 1:
                            if (i.value < 5) {
                                caseIndex.value = 2;
                            } else {
                                caseIndex.value = -1;
                            }
                            break;
                        case 2:
                            caseIndex.value = 5;
                            return new ValueResult<>(i.value * 10);
                        case 3:
                            caseIndex.value = 4;
                            return new ValueResult<>(-e.value.n);
                        case 4:
                            i.value = i.value + 1;
                            caseIndex.value = 1;
                            break;
                        case 5:
                            try {
                                t.value = checked(i.value);
                            } catch (TooBig failure) {
                                e.value = failure;
                                caseIndex.value = 3;
                                continue;
                            }
                            caseIndex.value = 4;
                            return new ValueResult<>(t.value);
                        default:
                            return DoneResult.get();
                    }
                }
            };
            return Core.safeAdaptGeneratorFn(convertedCoroutine::apply);
        };
        Generator<Integer> caught = generated(fn);
        List<String> taken = new ArrayList<>();
        while (true) {
            Result<Integer> r;
            boolean failed = false;
            @Nullable Result<Integer> held = null;
            try {
                held = caught.get();
            } catch (BrokenGenerator ignored) {
                failed = true;
            }
            if (failed) {
                break;
            } else {
                r = held;
            }
            if (r instanceof ValueResult) {
                taken.add(Integer.toString(((ValueResult<Integer>) r).value));
            } else {
                break;
            }
        }
        console.log(Core.listJoinObj(taken, " ", s -> s));
        Supplier<Generator<Integer>> fn3 = () -> {
            class CaseIndexCell {
                int value;
            }
            final CaseIndexCell caseIndex = new CaseIndexCell();
            caseIndex.value = 0;
            class Caught2Cell {
                @Nullable TooBig value;
            }
            final Caught2Cell caught2 = new Caught2Cell();
            caught2.value = null;
            class E2Cell {
                @Nullable TooBig value;
            }
            final E2Cell e2 = new E2Cell();
            e2.value = null;
            class ECell {
                @Nullable TooBig value;
            }
            final ECell e = new ECell();
            e.value = null;
            class TCell {
                int value;
            }
            final TCell t = new TCell();
            t.value = 0;
            class T2Cell {
                int value;
            }
            final T2Cell t2 = new T2Cell();
            t2.value = 0;
            class T3Cell {
                int value;
            }
            final T3Cell t3 = new T3Cell();
            t3.value = 0;
            Function<Generator<Integer>, Result<Integer>> convertedCoroutine = generator -> {
                while (true) {
                    int caseIndexLocal = caseIndex.value;
                    caseIndex.value = -1;
                    switch (caseIndexLocal) {
                        case 0:
                            caseIndex.value = 4;
                            return new ValueResult<>(1);
                        case 1:
                            throw Core.withCause(new BrokenGenerator(), caught2.value);
                        case 2:
                            caseIndex.value = 3;
                            return new ValueResult<>(e2.value.n * 100);
                        case 3:
                            try {
                                t3.value = checked(7);
                            } catch (TooBig failure) {
                                caught2.value = failure;
                                caseIndex.value = 1;
                                continue;
                            }
                            caseIndex.value = -1;
                            return new ValueResult<>(t3.value);
                        case 4:
                            try {
                                t.value = checked(5);
                            } catch (TooBig failure) {
                                e.value = failure;
                                caseIndex.value = 5;
                                continue;
                            }
                            caseIndex.value = 6;
                            return new ValueResult<>(t.value);
                        case 5:
                            caseIndex.value = 7;
                            return new ValueResult<>(-e.value.n);
                        case 6:
                            caseIndex.value = 3;
                            return new ValueResult<>(99);
                        case 7:
                            try {
                                t2.value = checked(e.value.n + 1);
                            } catch (TooBig failure) {
                                e2.value = failure;
                                caseIndex.value = 2;
                                continue;
                            }
                            caseIndex.value = 6;
                            return new ValueResult<>(t2.value);
                        default:
                            return DoneResult.get();
                    }
                }
            };
            return Core.safeAdaptGeneratorFn(convertedCoroutine::apply);
        };
        Generator<Integer> nested = generated(fn3);
        List<String> got = new ArrayList<>();
        while (true) {
            Result<Integer> r2;
            boolean failed2 = false;
            @Nullable BrokenGenerator caught2 = null;
            @Nullable Result<Integer> held2 = null;
            try {
                held2 = nested.get();
            } catch (BrokenGenerator failure) {
                caught2 = failure;
                failed2 = true;
            }
            if (failed2) {
                BrokenGenerator e = caught2;
                @Nullable RuntimeException subject2 = Core.errorCause(e);
                @Nullable String subject = subject2 == null ? null : subject2.getMessage();
                got.add("broken by " + (subject == null ? "nothing" : subject));
                break;
            } else {
                r2 = held2;
            }
            if (r2 instanceof ValueResult) {
                got.add(Integer.toString(((ValueResult<Integer>) r2).value));
            } else {
                break;
            }
        }
        console.log(Core.listJoinObj(got, " ", s -> s));
        Supplier<Generator<Integer>> fn5 = () -> {
            class CaseIndexCell {
                int value;
            }
            final CaseIndexCell caseIndex = new CaseIndexCell();
            caseIndex.value = 0;
            class ICell {
                int value;
            }
            final ICell i = new ICell();
            i.value = 0;
            class VCell {
                int value;
            }
            final VCell v = new VCell();
            v.value = 0;
            class Caught2Cell {
                @Nullable TooBig value;
            }
            final Caught2Cell caught2 = new Caught2Cell();
            caught2.value = null;
            class HeldCell {
                @Nullable Integer value;
            }
            final HeldCell held = new HeldCell();
            held.value = null;
            class ECell {
                @Nullable TooBig value;
            }
            final ECell e = new ECell();
            e.value = null;
            Function<Generator<Integer>, Result<Integer>> convertedCoroutine = generator -> {
                while (true) {
                    int caseIndexLocal = caseIndex.value;
                    caseIndex.value = -1;
                    switch (caseIndexLocal) {
                        case 0:
                            i.value = 1;
                            caseIndex.value = 1;
                            break;
                        case 1:
                            if (i.value < 9) {
                                caseIndex.value = 2;
                            } else {
                                caseIndex.value = 3;
                            }
                            break;
                        case 2:
                            caught2.value = null;
                            held.value = null;
                            try {
                                held.value = checked(i.value);
                            } catch (TooBig failure) {
                                caught2.value = failure;
                            }
                            if (held.value == null) {
                                caseIndex.value = 4;
                            } else {
                                caseIndex.value = 6;
                            }
                            break;
                        case 3:
                            caseIndex.value = -1;
                            return new ValueResult<>(100);
                        case 4:
                            e.value = caught2.value;
                            caseIndex.value = 7;
                            return new ValueResult<>(-e.value.n);
                        case 5:
                            caseIndex.value = 8;
                            return new ValueResult<>(v.value);
                        case 6:
                            v.value = held.value;
                            caseIndex.value = 5;
                            break;
                        case 7:
                            if (e.value.n == 3) {
                                i.value = i.value + 1;
                                caseIndex.value = 1;
                                continue;
                            }
                            caseIndex.value = 3;
                            break;
                        case 8:
                            i.value = i.value + 1;
                            caseIndex.value = 1;
                            break;
                        default:
                            return DoneResult.get();
                    }
                }
            };
            return Core.safeAdaptGeneratorFn(convertedCoroutine::apply);
        };
        Generator<Integer> leaving = generated(fn5);
        List<String> left = new ArrayList<>();
        while (true) {
            Result<Integer> r3;
            boolean failed3 = false;
            @Nullable Result<Integer> held3 = null;
            try {
                held3 = leaving.get();
            } catch (BrokenGenerator ignored2) {
                failed3 = true;
            }
            if (failed3) {
                break;
            } else {
                r3 = held3;
            }
            if (r3 instanceof ValueResult) {
                left.add(Integer.toString(((ValueResult<Integer>) r3).value));
            } else {
                break;
            }
        }
        console.log(Core.listJoinObj(left, " ", s -> s));
        Supplier<Generator<Optional<? super Object>>> fn7 = () -> {
            class CaseIndexCell {
                int value;
            }
            final CaseIndexCell caseIndex = new CaseIndexCell();
            caseIndex.value = 0;
            class ACell {
                int value;
            }
            final ACell a = new ACell();
            a.value = 0;
            class BCell {
                int value;
            }
            final BCell b = new BCell();
            b.value = 0;
            class InnerCell {
                int value;
            }
            final InnerCell inner = new InnerCell();
            inner.value = 0;
            class DCell {
                int value;
            }
            final DCell d = new DCell();
            d.value = 0;
            class XCell {
                int value;
            }
            final XCell x = new XCell();
            x.value = 0;
            class CCell {
                String value;
            }
            final CCell c = new CCell();
            c.value = "";
            class ICell {
                int value;
            }
            final ICell i = new ICell();
            i.value = 0;
            class Got2Cell {
                int value;
            }
            final Got2Cell got2 = new Got2Cell();
            got2.value = 0;
            class NCell {
                int value;
            }
            final NCell n = new NCell();
            n.value = 0;
            class Left2Cell {
                String value;
            }
            final Left2Cell left2 = new Left2Cell();
            left2.value = "";
            class I2Cell {
                int value;
            }
            final I2Cell i2 = new I2Cell();
            i2.value = 0;
            class VCell {
                int value;
            }
            final VCell v = new VCell();
            v.value = 0;
            class Caught2Cell {
                @Nullable TooBig value;
            }
            final Caught2Cell caught2 = new Caught2Cell();
            caught2.value = null;
            class HeldCell {
                @Nullable Integer value;
            }
            final HeldCell held = new HeldCell();
            held.value = null;
            class BigCell {
                @Nullable TooBig value;
            }
            final BigCell big = new BigCell();
            big.value = null;
            class MCell {
                int value;
            }
            final MCell m = new MCell();
            m.value = 0;
            class ECell {
                @Nullable TooBig value;
            }
            final ECell e = new ECell();
            e.value = null;
            class TCell {
                int value;
            }
            final TCell t = new TCell();
            t.value = 0;
            class AwaitedCell {
                @Nullable CompletableFuture<Integer> value;
            }
            final AwaitedCell awaited = new AwaitedCell();
            awaited.value = null;
            class T2Cell {
                int value;
            }
            final T2Cell t2 = new T2Cell();
            t2.value = 0;
            class Awaited2Cell {
                @Nullable CompletableFuture<Integer> value;
            }
            final Awaited2Cell awaited2 = new Awaited2Cell();
            awaited2.value = null;
            class E2Cell {
                @Nullable TooBig value;
            }
            final E2Cell e2 = new E2Cell();
            e2.value = null;
            class Awaited3Cell {
                @Nullable CompletableFuture<Integer> value;
            }
            final Awaited3Cell awaited3 = new Awaited3Cell();
            awaited3.value = null;
            class Awaited4Cell {
                @Nullable CompletableFuture<Integer> value;
            }
            final Awaited4Cell awaited4 = new Awaited4Cell();
            awaited4.value = null;
            class T3Cell {
                int value;
            }
            final T3Cell t3 = new T3Cell();
            t3.value = 0;
            class Awaited5Cell {
                @Nullable CompletableFuture<Integer> value;
            }
            final Awaited5Cell awaited5 = new Awaited5Cell();
            awaited5.value = null;
            class Awaited6Cell {
                @Nullable CompletableFuture<Integer> value;
            }
            final Awaited6Cell awaited6 = new Awaited6Cell();
            awaited6.value = null;
            class T4Cell {
                int value;
            }
            final T4Cell t4 = new T4Cell();
            t4.value = 0;
            class Awaited7Cell {
                @Nullable CompletableFuture<Integer> value;
            }
            final Awaited7Cell awaited7 = new Awaited7Cell();
            awaited7.value = null;
            class E3Cell {
                @Nullable TooBig value;
            }
            final E3Cell e3 = new E3Cell();
            e3.value = null;
            class Awaited8Cell {
                @Nullable CompletableFuture<Integer> value;
            }
            final Awaited8Cell awaited8 = new Awaited8Cell();
            awaited8.value = null;
            class Awaited9Cell {
                @Nullable CompletableFuture<Integer> value;
            }
            final Awaited9Cell awaited9 = new Awaited9Cell();
            awaited9.value = null;
            class FailureCell {
                @Nullable TooBig value;
            }
            final FailureCell failure = new FailureCell();
            failure.value = null;
            class T5Cell {
                int value;
            }
            final T5Cell t5 = new T5Cell();
            t5.value = 0;
            class Awaited10Cell {
                @Nullable CompletableFuture<Integer> value;
            }
            final Awaited10Cell awaited10 = new Awaited10Cell();
            awaited10.value = null;
            class Awaited11Cell {
                @Nullable CompletableFuture<Integer> value;
            }
            final Awaited11Cell awaited11 = new Awaited11Cell();
            awaited11.value = null;
            Function<Generator<Optional<? super Object>>, Result<Optional<? super Object>>> convertedCoroutine = generator -> {
                while (true) {
                    int caseIndexLocal = caseIndex.value;
                    caseIndex.value = -1;
                    switch (caseIndexLocal) {
                        case 0:
                            awaited.value = resolved(3);
                            caseIndex.value = 5;
                            Core.awakeUpon(awaited.value, generator);
                            return new ValueResult<>(Optional.empty());
                        case 1:
                            awaited2.value = resolved(100);
                            caseIndex.value = 8;
                            Core.awakeUpon(awaited2.value, generator);
                            return new ValueResult<>(Optional.empty());
                        case 2:
                            awaited3.value = broken();
                            caseIndex.value = 13;
                            Core.awakeUpon(awaited3.value, generator);
                            return new ValueResult<>(Optional.empty());
                        case 3:
                            t.value = 0;
                            caseIndex.value = 4;
                            break;
                        case 4:
                            try {
                                a.value = checked(t.value);
                            } catch (TooBig failure2) {
                                e.value = failure2;
                                caseIndex.value = 1;
                                continue;
                            }
                            caseIndex.value = 2;
                            break;
                        case 5:
                            try {
                                t.value = Core.getPromiseResult(awaited.value);
                            } catch (BrokenPromise ignored3) {
                                caseIndex.value = 3;
                                continue;
                            }
                            caseIndex.value = 4;
                            break;
                        case 6:
                            t2.value = 0;
                            caseIndex.value = 7;
                            break;
                        case 7:
                            a.value = t2.value + e.value.n;
                            caseIndex.value = 2;
                            break;
                        case 8:
                            try {
                                t2.value = Core.getPromiseResult(awaited2.value);
                            } catch (BrokenPromise ignored4) {
                                caseIndex.value = 6;
                                continue;
                            }
                            caseIndex.value = 7;
                            break;
                        case 9:
                            b.value = -e2.value.n;
                            caseIndex.value = 10;
                            break;
                        case 10:
                            awaited6.value = resolved(1);
                            caseIndex.value = 21;
                            Core.awakeUpon(awaited6.value, generator);
                            return new ValueResult<>(Optional.empty());
                        case 11:
                            awaited4.value = resolved(7);
                            caseIndex.value = 15;
                            Core.awakeUpon(awaited4.value, generator);
                            return new ValueResult<>(Optional.empty());
                        case 12:
                            awaited5.value = resolved(1);
                            caseIndex.value = 18;
                            Core.awakeUpon(awaited5.value, generator);
                            return new ValueResult<>(Optional.empty());
                        case 13:
                            try {
                                inner.value = Core.getPromiseResult(awaited3.value);
                            } catch (BrokenPromise ignored5) {
                                caseIndex.value = 11;
                                continue;
                            }
                            caseIndex.value = 12;
                            break;
                        case 14:
                            inner.value = 0;
                            caseIndex.value = 12;
                            break;
                        case 15:
                            try {
                                inner.value = Core.getPromiseResult(awaited4.value);
                            } catch (BrokenPromise ignored6) {
                                caseIndex.value = 14;
                                continue;
                            }
                            caseIndex.value = 12;
                            break;
                        case 16:
                            t3.value = 0;
                            caseIndex.value = 17;
                            break;
                        case 17:
                            try {
                                b.value = checked(inner.value + t3.value);
                            } catch (TooBig failure2) {
                                e2.value = failure2;
                                caseIndex.value = 9;
                                continue;
                            }
                            caseIndex.value = 10;
                            break;
                        case 18:
                            try {
                                t3.value = Core.getPromiseResult(awaited5.value);
                            } catch (BrokenPromise ignored7) {
                                caseIndex.value = 16;
                                continue;
                            }
                            caseIndex.value = 17;
                            break;
                        case 19:
                            d.value = -1;
                            caseIndex.value = 20;
                            break;
                        case 20:
                            c.value = "";
                            i.value = 1;
                            caseIndex.value = 23;
                            break;
                        case 21:
                            try {
                                x.value = Core.getPromiseResult(awaited6.value);
                                awaited7.value = broken();
                            } catch (BrokenPromise ignored8) {
                                caseIndex.value = 19;
                                continue;
                            }
                            caseIndex.value = 22;
                            Core.awakeUpon(awaited7.value, generator);
                            return new ValueResult<>(Optional.empty());
                        case 22:
                            try {
                                t4.value = Core.getPromiseResult(awaited7.value);
                                d.value = x.value + t4.value;
                            } catch (BrokenPromise ignored9) {
                                caseIndex.value = 19;
                                continue;
                            }
                            caseIndex.value = 20;
                            break;
                        case 23:
                            if (i.value < 5) {
                                caseIndex.value = 24;
                            } else {
                                caseIndex.value = 25;
                            }
                            break;
                        case 24:
                            awaited8.value = resolved(i.value);
                            caseIndex.value = 30;
                            Core.awakeUpon(awaited8.value, generator);
                            return new ValueResult<>(Optional.empty());
                        case 25:
                            console.log(a.value + " " + b.value + " " + d.value + c.value);
                            left2.value = "";
                            i2.value = 1;
                            caseIndex.value = 37;
                            break;
                        case 26:
                            awaited9.value = resolved(-e3.value.n);
                            caseIndex.value = 36;
                            Core.awakeUpon(awaited9.value, generator);
                            return new ValueResult<>(Optional.empty());
                        case 27:
                            i.value = i.value + 1;
                            caseIndex.value = 23;
                            break;
                        case 28:
                            got2.value = 0;
                            caseIndex.value = 29;
                            break;
                        case 29:
                            if (got2.value == 2) {
                                caseIndex.value = 31;
                            } else {
                                caseIndex.value = 32;
                            }
                            break;
                        case 30:
                            try {
                                got2.value = Core.getPromiseResult(awaited8.value);
                            } catch (BrokenPromise ignored10) {
                                caseIndex.value = 28;
                                continue;
                            }
                            caseIndex.value = 29;
                            break;
                        case 31:
                            i.value = i.value + 1;
                            caseIndex.value = 23;
                            break;
                        case 32:
                            if (got2.value == 4) {
                                caseIndex.value = 25;
                            } else {
                                caseIndex.value = 33;
                            }
                            break;
                        case 33:
                            try {
                                c.value = c.value + " " + checked(got2.value);
                            } catch (TooBig failure2) {
                                e3.value = failure2;
                                caseIndex.value = 26;
                                continue;
                            }
                            caseIndex.value = 27;
                            break;
                        case 34:
                            n.value = 0;
                            caseIndex.value = 35;
                            break;
                        case 35:
                            c.value = c.value + " " + n.value;
                            caseIndex.value = 27;
                            break;
                        case 36:
                            try {
                                n.value = Core.getPromiseResult(awaited9.value);
                            } catch (BrokenPromise ignored11) {
                                caseIndex.value = 34;
                                continue;
                            }
                            caseIndex.value = 35;
                            break;
                        case 37:
                            if (i2.value < 9) {
                                caseIndex.value = 38;
                            } else {
                                caseIndex.value = 39;
                            }
                            break;
                        case 38:
                            caught2.value = null;
                            held.value = null;
                            caseIndex.value = 42;
                            break;
                        case 39:
                            console.log("left" + left2.value);
                            return DoneResult.get();
                        case 40:
                            caught2.value = failure.value;
                            caseIndex.value = 41;
                            break;
                        case 41:
                            if (held.value == null) {
                                caseIndex.value = 46;
                            } else {
                                caseIndex.value = 48;
                            }
                            break;
                        case 42:
                            awaited10.value = resolved(i2.value);
                            caseIndex.value = 45;
                            Core.awakeUpon(awaited10.value, generator);
                            return new ValueResult<>(Optional.empty());
                        case 43:
                            t5.value = 0;
                            caseIndex.value = 44;
                            break;
                        case 44:
                            try {
                                held.value = checked(t5.value);
                            } catch (TooBig failure2) {
                                failure.value = failure2;
                                caseIndex.value = 40;
                                continue;
                            }
                            caseIndex.value = 41;
                            break;
                        case 45:
                            try {
                                t5.value = Core.getPromiseResult(awaited10.value);
                            } catch (BrokenPromise ignored12) {
                                caseIndex.value = 43;
                                continue;
                            }
                            caseIndex.value = 44;
                            break;
                        case 46:
                            big.value = caught2.value;
                            caseIndex.value = 51;
                            break;
                        case 47:
                            left2.value = left2.value + " " + v.value;
                            i2.value = i2.value + 1;
                            caseIndex.value = 37;
                            break;
                        case 48:
                            v.value = held.value;
                            caseIndex.value = 47;
                            break;
                        case 49:
                            m.value = 0;
                            caseIndex.value = 50;
                            break;
                        case 50:
                            left2.value = left2.value + " !" + m.value;
                            if (m.value == 3) {
                                i2.value = i2.value + 1;
                                caseIndex.value = 37;
                                continue;
                            }
                            caseIndex.value = 39;
                            break;
                        case 51:
                            awaited11.value = resolved(big.value.n);
                            caseIndex.value = 52;
                            Core.awakeUpon(awaited11.value, generator);
                            return new ValueResult<>(Optional.empty());
                        case 52:
                            try {
                                m.value = Core.getPromiseResult(awaited11.value);
                            } catch (BrokenPromise ignored13) {
                                caseIndex.value = 49;
                                continue;
                            }
                            caseIndex.value = 50;
                            break;
                        default:
                            return DoneResult.get();
                    }
                }
            };
            return Core.safeAdaptGeneratorFn(convertedCoroutine::apply);
        };
        Core.runAsync(fn7);
    }
}
