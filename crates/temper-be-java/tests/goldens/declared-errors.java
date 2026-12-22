package declared_errors;

import java.util.AbstractMap.SimpleImmutableEntry;
import java.util.List;
import java.util.Map;
import java.util.Map.Entry;
import java.util.Optional;
import java.util.concurrent.CompletableFuture;
import java.util.function.Function;
import java.util.function.IntFunction;
import java.util.function.IntUnaryOperator;
import java.util.function.Supplier;
import java.util.logging.Logger;
import temper.core.BrokenPromise;
import temper.core.Core;
import temper.core.Core.Console;
import temper.core.CoreException;
import temper.core.Generator;
import temper.core.Generator.DoneResult;
import temper.core.Generator.Result;
import temper.core.Generator.ValueResult;
import temper.core.LateInit;
import temper.core.MissingKey;
import temper.core.Nullable;

public final class DeclaredErrorsGlobal {
    private DeclaredErrorsGlobal() {}

    static final Console console;
    static final CompletableFuture<Integer> ready;
    static final CompletableFuture<Integer> later;

    static int lookup(String key) throws NotFound {
        if (key.equals("a")) {
            return 1;
        }
        if (key.equals("b")) {
            return 2;
        }
        throw new NotFound(key);
    }

    static int sum(String a, String b) throws NotFound {
        int x = lookup(a);
        int y = lookup(b);
        return x + y;
    }

    static String shown(String a, String b) {
        int total;
        @Nullable NotFound caught = null;
        @Nullable Integer held = null;
        try {
            held = sum(a, b);
        } catch (NotFound failure) {
            caught = failure;
        }
        if (held == null) {
            NotFound e = Core.requireNonNull(caught);
            return "no " + e.key;
        } else {
            total = held;
        }
        return Integer.toString(total);
    }

    static String made(String key) {
        Lookups l;
        @Nullable NotFound caught = null;
        @Nullable Lookups held = null;
        try {
            held = new Lookups(key);
        } catch (NotFound failure) {
            caught = failure;
        }
        if (held == null) {
            NotFound e = Core.requireNonNull(caught);
            return "no " + e.key;
        } else {
            l = held;
        }
        return l.first + " " + l.second;
    }

    static int sign(String text) throws BadSign {
        if (text.equals("+")) {
            return 1;
        } else if (text.equals("-")) {
            return -1;
        } else {
            throw new BadSign(text);
        }
    }

    static int parseSign(String text) throws SignException {
        if (text.equals("")) {
            throw new EmptyText();
        }
        return sign(text);
    }

    static String describe(SignException e) {
        if (e instanceof EmptyText) {
            return "empty";
        } else if (e instanceof BadSign) {
            return "bad sign " + ((BadSign) e).text;
        } else {
            throw new AssertionError("panic");
        }
    }

    static int rethrown(NotFound p) throws NotFound {
        throw p;
    }

    static int setting(String name) throws ConfigException {
        try {
            return lookup(name);
        } catch (NotFound e) {
            throw Core.withCause(new ConfigException(name + ": missing " + e.key), e);
        }
    }

    static Stepper stepper(String key) throws NotFound {
        lookup(key);
        return f -> f.apply(10);
    }

    static int once(Step f) {
        return f.apply(1);
    }

    static int twice(int x) {
        return x * 2;
    }

    static String pair(String a, String b) {
        try {
            int x = lookup(a);
            int y;
            try {
                y = lookup(b);
            } catch (NotFound ignored) {
                y = 0;
            }
            return x + "+" + y;
        } catch (NotFound e) {
            return "outer " + e.key;
        }
    }

    static int parsedAt(Map<String, String> m, String key) throws CoreException {
        String text = Core.mappedGet(m, key);
        return Core.stringToInt(text);
    }

    static String parsedOr(Map<String, String> m, String key) {
        try {
            return Integer.toString(parsedAt(m, key));
        } catch (CoreException e) {
            return e instanceof MissingKey ? "missing" : "bad";
        }
    }

    static String joined(List<String> keys) throws NotFound {
        class AddGroup {
            String add(int i) {
                if (i >= keys.size()) {
                    return "";
                }
                return lookup(Core.listGet(keys, i)) + add(i + 1);
            }
        }
        AddGroup addGroup = new AddGroup();
        IntFunction<String> add = addGroup::add;
        return add.apply(0);
    }

    static String parity(int n, String key) throws NotFound {
        class EvenGroup {
            int even(int k) {
                if (k == 0) {
                    return lookup(key);
                } else {
                    return odd(k - 1);
                }
            }

            int odd(int k2) {
                if (k2 == 0) {
                    return -lookup(key);
                } else {
                    return even(k2 - 1);
                }
            }
        }
        EvenGroup evenGroup = new EvenGroup();
        IntUnaryOperator even = evenGroup::even;
        List<Integer> both = Core.listMapIntToInt(List.<Integer>of(n, n + 1), even);
        return Core.listGet(both, 0) + "," + Core.listGet(both, 1);
    }

    static String parityOf(String key) {
        try {
            return parity(3, key);
        } catch (NotFound e) {
            return "no " + e.key;
        }
    }

    static int detailed() throws Detailed {
        throw new Detailed(4, "src", "trace", "help");
    }

    static int noted(String key) throws NotFound {
        console.log("looking up " + key);
        return lookup(key);
    }

    static {
        console = Core.getConsole(Logger.getLogger("declared_errors"));
        int found;
        try {
            found = lookup("a");
        } catch (NotFound ignored) {
            found = -1;
        }
        int missing;
        try {
            missing = lookup("z");
        } catch (NotFound ignored2) {
            missing = -1;
        }
        console.log(found + " " + missing);
        int n;
        try {
            n = lookup("q");
        } catch (NotFound e) {
            console.log("not found: " + e.key);
            n = 0;
        }
        int m;
        try {
            m = lookup("b");
        } catch (NotFound ignored3) {
            m = -1;
        }
        console.log(n + " " + m);
        console.log(shown("a", "b") + " " + shown("a", "x") + " " + shown("y", "z"));
        @Nullable Unready subject2;
        try {
            subject2 = new Unready();
        } catch (NotFound e2) {
            console.log("unready: no " + e2.key);
            subject2 = null;
        }
        @Nullable Integer subject = subject2 == null ? null : Integer.valueOf(subject2.value);
        int unready = subject == null ? -1 : subject;
        console.log(made("b") + ", " + made("x") + ", " + unready);
        {
            List<String> list = List.<String>of("+", "-", "", "x");
            int length = list.size();
            int i = 0;
            while (i < length) {
                String t = Core.listGet(list, i);
                i = i + 1;
                int s;
                @Nullable SignException caught = null;
                @Nullable Integer held = null;
                try {
                    held = parseSign(t);
                } catch (SignException failure) {
                    caught = failure;
                }
                if (held == null) {
                    SignException e3 = Core.requireNonNull(caught);
                    console.log(describe(e3));
                    continue;
                } else {
                    s = held;
                }
                console.log(Integer.toString(s));
            }
        }
        int code;
        try {
            code = parseSign("?");
        } catch (SignException e4) {
            code = e4 instanceof EmptyText ? 0 : e4 instanceof BadSign ? 9 : Core.throwAssertionError("panic");
        }
        console.log(Integer.toString(code));
        NotFound kept = new NotFound("none");
        int v;
        try {
            v = lookup("k");
        } catch (NotFound e5) {
            kept = e5;
            v = -1;
        }
        List<NotFound> problems = List.<NotFound>of(new NotFound("x"), kept);
        console.log(v + " " + Core.listJoinObj(problems, ",", p -> p.key));
        int w;
        try {
            w = rethrown(kept);
        } catch (NotFound e6) {
            console.log("again " + e6.key);
            w = 0;
        }
        int port;
        try {
            port = setting("port");
        } catch (ConfigException e7) {
            console.log(e7.setting);
            port = -1;
        }
        int first;
        try {
            first = setting("a");
        } catch (ConfigException ignored4) {
            first = -1;
        }
        console.log(port + " " + first);
        Stepper t3;
        try {
            t3 = stepper("z");
        } catch (NotFound ignored5) {
            t3 = DeclaredErrorsGlobal::once;
        }
        int called = t3.apply(x -> x + 1);
        Stepper t4;
        try {
            t4 = stepper("a");
        } catch (NotFound ignored6) {
            t4 = DeclaredErrorsGlobal::once;
        }
        int calledOrElse = t4.apply(x -> x + 1);
        String t5;
        try {
            t5 = Integer.toString(lookup("z"));
        } catch (NotFound ignored7) {
            t5 = "";
        }
        boolean empty = t5.isEmpty();
        int t6;
        try {
            t6 = lookup("z");
        } catch (NotFound ignored8) {
            t6 = 4;
        }
        int argued = twice(t6);
        int t7;
        try {
            t7 = lookup("b");
        } catch (NotFound ignored9) {
            t7 = 0;
        }
        int t8 = t7;
        int t9;
        try {
            t9 = lookup("z");
        } catch (NotFound ignored10) {
            t9 = 5;
        }
        int summed = t8 + t9;
        String t10 = called + " " + calledOrElse + " " + empty + " " + argued + " " + summed + " <";
        String t11;
        try {
            t11 = Integer.toString(lookup("z"));
        } catch (NotFound e8) {
            t11 = e8.key;
        }
        console.log(t10 + t11 + ">");
        console.log(pair("a", "z") + " " + pair("z", "a"));
        int total = 0;
        {
            List<String> list2 = List.<String>of("a", "b", "c", "a");
            int length2 = list2.size();
            int i2 = 0;
            while (i2 < length2) {
                String k = Core.listGet(list2, i2);
                i2 = i2 + 1;
                int t12 = total;
                int t2;
                @Nullable Integer held2 = null;
                try {
                    held2 = lookup(k);
                } catch (NotFound ignored11) {
                }
                if (held2 == null) {
                    break;
                } else {
                    t2 = held2;
                }
                total = t12 + t2;
            }
        }
        console.log(Integer.toString(total));
        Map<String, String> digits = Core.mapConstructor(List.<Entry<String, String>>of(new SimpleImmutableEntry<String, String>("a", "12"), new SimpleImmutableEntry<String, String>("b", "x")));
        console.log(parsedOr(digits, "a") + " " + parsedOr(digits, "b") + " " + parsedOr(digits, "c"));
        console.log(Core.errorMessage(new Retry(503, true)));
        Range range = new Range(1, 3.0, "s");
        console.log(Core.errorMessage(range) + ", secret " + range.isHasSecret());
        Wrapped wrapped = new Wrapped(new NotFound("z"), new Retry(1, false), new NotFound("y"), List.<Integer>of(1));
        console.log(Core.errorMessage(wrapped) + ", of " + wrapped.inner.key + " " + wrapped.all.size());
        Unexpected unexpected = new Unexpected(4, "unexpected `)`");
        DeclaredErrorsException problem = unexpected;
        RuntimeException anyError = unexpected;
        console.log(unexpected.message + " at " + unexpected.offset + "; " + Core.errorMessage(problem) + "; " + Core.errorMessage(anyError));
        Labeled labeled = new Labeled(7);
        DeclaredErrorsException labeledError = labeled;
        console.log(Core.errorMessage(labeled) + "; " + Core.errorMessage(labeledError) + "; " + labeled.toString() + "; " + labeled.toString());
        String t13;
        try {
            t13 = joined(List.<String>of("a", "b", "a"));
        } catch (NotFound ignored12) {
            t13 = "?";
        }
        String t14 = t13 + " ";
        String t15;
        try {
            t15 = joined(List.<String>of("a", "q"));
        } catch (NotFound e9) {
            t15 = "no " + e9.key;
        }
        console.log(t14 + t15);
        String t16 = parityOf("b") + " " + parityOf("p") + " ";
        int t17;
        try {
            t17 = new Keyed("a").deep(4);
        } catch (NotFound ignored13) {
            t17 = -1;
        }
        String t18 = t16 + t17 + " ";
        int t19;
        try {
            t19 = new Keyed("k").deep(4);
        } catch (NotFound ignored14) {
            t19 = -1;
        }
        console.log(t18 + t19);
        int details;
        try {
            details = detailed();
        } catch (Detailed e10) {
            console.log(e10.data + " " + e10.source + " " + e10.stackTrace_ + " " + e10.helpLink + " " + e10.getCause_());
            details = 0;
        }
        try {
            noted("z");
        } catch (NotFound ignored15) {
        }
        try {
            noted("a");
        } catch (NotFound e11) {
            console.log("missing " + e11.key);
        }
        try {
            noted("y");
        } catch (NotFound e12) {
            console.log("missing " + e12.key);
        }
        ready = new CompletableFuture<>();
        later = new CompletableFuture<>();
        Supplier<Generator<Optional<? super Object>>> fn4 = () -> {
            class CaseIndexCell {
                int value;
            }
            final CaseIndexCell caseIndex = new CaseIndexCell();
            caseIndex.value = 0;
            class BeforeCell {
                int value;
            }
            final BeforeCell before = new BeforeCell();
            before.value = 0;
            class RCell {
                int value;
            }
            final RCell r = new RCell();
            r.value = 0;
            class M2Cell {
                int value;
            }
            final M2Cell m2 = new M2Cell();
            m2.value = 0;
            class CCell {
                int value;
            }
            final CCell c = new CCell();
            c.value = 0;
            class AroundCell {
                int value;
            }
            final AroundCell around = new AroundCell();
            around.value = 0;
            class ACell {
                int value;
            }
            final ACell a = new ACell();
            a.value = 0;
            class WaitedCell {
                int value;
            }
            final WaitedCell waited = new WaitedCell();
            waited.value = 0;
            class AwaitedCell {
                @LateInit CompletableFuture<Integer> value;
            }
            final AwaitedCell awaited = new AwaitedCell();
            class E14Cell {
                @LateInit RuntimeException value;
            }
            final E14Cell e14 = new E14Cell();
            class Awaited2Cell {
                @LateInit CompletableFuture<Integer> value;
            }
            final Awaited2Cell awaited2 = new Awaited2Cell();
            class E15Cell {
                @LateInit NotFound value;
            }
            final E15Cell e15 = new E15Cell();
            class Awaited3Cell {
                @LateInit CompletableFuture<Integer> value;
            }
            final Awaited3Cell awaited3 = new Awaited3Cell();
            Function<Generator<Optional<? super Object>>, Result<Optional<? super Object>>> convertedCoroutine = generator -> {
                while (true) {
                    int caseIndexLocal = caseIndex.value;
                    caseIndex.value = -1;
                    switch (caseIndexLocal) {
                        case 0:
                            try {
                                before.value = lookup("x");
                            } catch (NotFound ignored16) {
                                before.value = -2;
                            }
                            try {
                                noted("w");
                            } catch (NotFound ignored17) {
                            }
                            caseIndex.value = 3;
                            break;
                        case 1:
                            r.value = -3;
                            caseIndex.value = 2;
                            break;
                        case 2:
                            try {
                                m2.value = lookup("v");
                            } catch (NotFound ignored18) {
                                m2.value = -2;
                            }
                            try {
                                c.value = lookup("u");
                            } catch (NotFound e3) {
                                console.log("async missing " + e3.key);
                                c.value = -1;
                            }
                            try {
                                noted("t");
                            } catch (NotFound ignored19) {
                            }
                            try {
                                noted("s");
                            } catch (NotFound e13) {
                                console.log("async missing " + e13.key);
                            }
                            console.log("async " + before.value + " " + r.value + " " + m2.value + " " + c.value);
                            caseIndex.value = 7;
                            break;
                        case 3:
                            awaited.value = ready;
                            caseIndex.value = 4;
                            Core.awakeUpon(awaited.value, generator);
                            return new ValueResult<>(Optional.empty());
                        case 4:
                            try {
                                r.value = Core.getPromiseResult(awaited.value);
                            } catch (BrokenPromise ignored20) {
                                caseIndex.value = 1;
                                continue;
                            }
                            caseIndex.value = 2;
                            break;
                        case 5:
                            if (e14.value instanceof NotFound) {
                                console.log("around missing " + ((NotFound) e14.value).key);
                            } else {
                                console.log("around other");
                            }
                            around.value = -1;
                            caseIndex.value = 6;
                            break;
                        case 6:
                            try {
                                waited.value = lookup("q");
                            } catch (NotFound failure) {
                                e15.value = failure;
                                caseIndex.value = 9;
                                continue;
                            }
                            caseIndex.value = 10;
                            break;
                        case 7:
                            awaited2.value = ready;
                            caseIndex.value = 8;
                            Core.awakeUpon(awaited2.value, generator);
                            return new ValueResult<>(Optional.empty());
                        case 8:
                            try {
                                a.value = Core.getPromiseResult(awaited2.value);
                                around.value = lookup("r" + a.value);
                            } catch (CoreException | DeclaredErrorsException failure) {
                                e14.value = failure;
                                caseIndex.value = 5;
                                continue;
                            }
                            caseIndex.value = 6;
                            break;
                        case 9:
                            console.log("waiting, missing " + e15.value.key);
                            caseIndex.value = 12;
                            break;
                        case 10:
                            console.log("async " + around.value + " " + waited.value);
                            return DoneResult.get();
                        case 11:
                            waited.value = -9;
                            caseIndex.value = 10;
                            break;
                        case 12:
                            awaited3.value = later;
                            caseIndex.value = 13;
                            Core.awakeUpon(awaited3.value, generator);
                            return new ValueResult<>(Optional.empty());
                        case 13:
                            try {
                                waited.value = Core.getPromiseResult(awaited3.value);
                            } catch (BrokenPromise ignored21) {
                                caseIndex.value = 11;
                                continue;
                            }
                            caseIndex.value = 10;
                            break;
                        default:
                            return DoneResult.get();
                    }
                }
            };
            return Core.safeAdaptGeneratorFn(convertedCoroutine::apply);
        };
        Core.runAsync(fn4);
        ready.complete(5);
        later.complete(7);
    }
}
