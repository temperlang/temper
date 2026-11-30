package declared_errors;

import java.util.List;
import java.util.Optional;
import java.util.concurrent.CompletableFuture;
import java.util.function.Function;
import java.util.function.Supplier;
import java.util.logging.Logger;
import temper.core.BrokenPromise;
import temper.core.Core;
import temper.core.Core.Console;
import temper.core.Generator;
import temper.core.Generator.DoneResult;
import temper.core.Generator.Result;
import temper.core.Generator.ValueResult;
import temper.core.Nullable;

public final class DeclaredErrorsGlobal {
    private DeclaredErrorsGlobal() {}

    static final Console console;
    static final CompletableFuture<Integer> ready;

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
            NotFound e = caught;
            return "no " + e.key;
        } else {
            total = held;
        }
        return Integer.toString(total);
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
        {
            List<String> list = List.of("+", "-", "", "x");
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
                    SignException e2 = caught;
                    console.log(describe(e2));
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
        } catch (SignException e3) {
            code = e3 instanceof EmptyText ? 0 : e3 instanceof BadSign ? 9 : Core.throwAssertionError("panic");
        }
        console.log(Integer.toString(code));
        NotFound kept = new NotFound("none");
        int v;
        try {
            v = lookup("k");
        } catch (NotFound e4) {
            kept = e4;
            v = -1;
        }
        List<NotFound> problems = List.of(new NotFound("x"), kept);
        console.log(v + " " + Core.listJoinObj(problems, ",", p -> p.key));
        int w;
        try {
            w = rethrown(kept);
        } catch (NotFound e5) {
            console.log("again " + e5.key);
            w = 0;
        }
        int port;
        try {
            port = setting("port");
        } catch (ConfigException e6) {
            console.log(e6.setting);
            port = -1;
        }
        int first;
        try {
            first = setting("a");
        } catch (ConfigException ignored4) {
            first = -1;
        }
        console.log(port + " " + first);
        console.log(pair("a", "z") + " " + pair("z", "a"));
        int total = 0;
        {
            List<String> list2 = List.of("a", "b", "c", "a");
            int length2 = list2.size();
            int i2 = 0;
            while (i2 < length2) {
                String k = Core.listGet(list2, i2);
                i2 = i2 + 1;
                int t3 = total;
                int t2;
                @Nullable Integer held2 = null;
                try {
                    held2 = lookup(k);
                } catch (NotFound ignored5) {
                }
                if (held2 == null) {
                    break;
                } else {
                    t2 = held2;
                }
                total = t3 + t2;
            }
        }
        console.log(Integer.toString(total));
        try {
            noted("z");
        } catch (NotFound ignored6) {
        }
        try {
            noted("a");
        } catch (NotFound e7) {
            console.log("missing " + e7.key);
        }
        try {
            noted("y");
        } catch (NotFound e8) {
            console.log("missing " + e8.key);
        }
        ready = new CompletableFuture<>();
        Supplier<Generator<Optional<? super Object>>> fn2 = () -> {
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
            class AwaitedCell {
                @Nullable CompletableFuture<Integer> value;
            }
            final AwaitedCell awaited = new AwaitedCell();
            awaited.value = null;
            Function<Generator<Optional<? super Object>>, Result<Optional<? super Object>>> convertedCoroutine = generator -> {
                while (true) {
                    int caseIndexLocal = caseIndex.value;
                    caseIndex.value = -1;
                    switch (caseIndexLocal) {
                        case 0:
                            try {
                                before.value = lookup("x");
                            } catch (NotFound ignored7) {
                                before.value = -2;
                            }
                            try {
                                noted("w");
                            } catch (NotFound ignored8) {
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
                            } catch (NotFound ignored9) {
                                m2.value = -2;
                            }
                            try {
                                c.value = lookup("u");
                            } catch (NotFound e2) {
                                console.log("async missing " + e2.key);
                                c.value = -1;
                            }
                            try {
                                noted("t");
                            } catch (NotFound ignored10) {
                            }
                            try {
                                noted("s");
                            } catch (NotFound e9) {
                                console.log("async missing " + e9.key);
                            }
                            console.log("async " + before.value + " " + r.value + " " + m2.value + " " + c.value);
                            return DoneResult.get();
                        case 3:
                            awaited.value = ready;
                            caseIndex.value = 4;
                            Core.awakeUpon(awaited.value, generator);
                            return new ValueResult<>(Optional.empty());
                        case 4:
                            try {
                                r.value = Core.getPromiseResult(awaited.value);
                                caseIndex.value = 2;
                            } catch (BrokenPromise ignored11) {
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
        Core.runAsync(fn2);
        ready.complete(5);
    }
}
