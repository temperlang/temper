package spreads;

import java.util.Optional;
import java.util.concurrent.CompletableFuture;
import java.util.function.Function;
import java.util.function.IntFunction;
import java.util.function.Supplier;
import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.Console;
import temper.core.Generator;
import temper.core.Generator.DoneResult;
import temper.core.Generator.Result;
import temper.core.Generator.ValueResult;
import temper.core.Nullable;

public final class SpreadsGlobal {
    private SpreadsGlobal() {}

    static final Console console;
    static final Box a;
    static volatile Box u;
    static final CompletableFuture<Integer> gate;

    static Box grown(Box b) {
        return new Box(b.w + 1, b.h, b.label);
    }

    static int areaOf(Sized s) {
        return s.area();
    }

    static int said(String s, int n) {
        console.log(s);
        return n;
    }

    static String both(int x, Box b) {
        return x + " " + b.toString();
    }

    static int widths(Box b, int n) {
        Box t = b;
        {
            int i = 0;
            while (i < n) {
                {
                    Box spread = t;
                    t = new Box(t.h, t.w + 1, spread.label);
                }
                i = i + 1;
            }
        }
        while (true) {
            Box spread2 = t;
            if (new Box(spread2.w, 1, spread2.label).area() >= 9) {
                break;
            }
            {
                Box spread = t;
                t = new Box(t.w + 1, spread.h, spread.label);
            }
        }
        {
            int i = 0;
            while (i < 2) {
                {
                    Box spread = t;
                    int arg = said("h", t.w);
                    int arg2 = said("w", t.h);
                    @Nullable String arg3 = spread.label;
                    t = new Box(arg2, arg, arg3);
                }
                i = i + 1;
            }
        }
        if (t.w > 0) {
            Box b2 = new Box(b.w, b.h, "inner");
            console.log(b2.toString());
        }
        return t.w;
    }

    static <T> Two<T> swapped(Two<T> t) {
        {
            Two<T> spread = t;
            return new Two<T>(t.second, t.first);
        }
    }

    static Shape doubled(Shape x) {
        Shape made;
        if (x instanceof Circle) {
            Circle spread = (Circle) x;
            made = new Circle(((Circle) x).r * 2);
        } else {
            Square t;
            if (x instanceof Square) {
                Square spread2 = (Square) x;
                t = new Square(((Square) x).side * 2);
            } else {
                throw new AssertionError("panic");
            }
            made = t;
        }
        return made;
    }

    static int size(Shape x) {
        int n = x instanceof Circle ? ((Circle) x).r : x instanceof Square ? ((Square) x).side : Core.throwAssertionError("panic");
        return n;
    }

    static Box picked(boolean c) {
        if (c) {
            return new Box(9, a.h, a.label);
        } else {
            return a;
        }
    }

    static Box applied(IntFunction<Box> f) {
        return f.apply(4);
    }

    static int moved() {
        u = new Box(7, 7);
        return 0;
    }

    static int checked(@Nullable Box maybe, Object any) {
        int n = 0;
        if (maybe != null) {
            int t = n;
            Box t2;
            {
                Box spread = maybe;
                t2 = new Box(1, spread.h, spread.label);
            }
            n = t + t2.h;
        }
        if (any instanceof Box) {
            int t3 = n;
            Box t4;
            {
                Box spread = (Box) any;
                t4 = new Box(spread.w, 2, spread.label);
            }
            n = t3 + t4.w;
        }
        return n;
    }

    static int positive(int n) {
        if (n < 0) {
            throw Core.bubble();
        }
        return n;
    }

    static Box sized(Box b, int n) {
        return new Box(positive(n), b.h, b.label);
    }

    static int jumped(boolean c, Box b) {
        Box x;
        if (c) {
            x = b;
        } else {
            return 0;
        }
        Box y = new Box(5, x.h, x.label);
        Box spread;
        if (c) {
            spread = b;
        } else {
            return 1;
        }
        Box z = new Box(spread.w, 6, spread.label);
        return y.area() + z.area();
    }

    static int looped(int n) {
        int sum = 0;
        {
            int i = 0;
            while (i < n) {
                Box x;
                if (i < 2) {
                    x = a;
                } else {
                    break;
                }
                Box spread;
                if (i < 2) {
                    spread = a;
                } else {
                    break;
                }
                Box y = new Box(spread.w, i, spread.label);
                sum = sum + (new Box(i, x.h, x.label).area() + y.area());
                i = i + 1;
            }
        }
        return sum;
    }

    static int rescued(Box b, int n) {
        Box x;
        @Nullable Box held = null;
        try {
            held = sized(b, n);
        } catch (RuntimeException ignored) {
        }
        if (held == null) {
            return 0;
        } else {
            x = held;
        }
        return new Box(x.w, 2, x.label).area();
    }

    static {
        console = Core.getConsole(Logger.getLogger("spreads"));
        a = new Box(2, 3);
        Box b = grown(a);
        console.log(a.toString() + " " + b.toString() + " " + areaOf(b));
        console.log(new Box(b.w, b.h, "named").toString());
        boolean wide = a.w > 1 && new Box(10, a.h, a.label).area() > 20;
        Two<Integer> p = new Two<Integer>(1, 2);
        Two<Integer> q = new Two<Integer>(p.first, 5);
        console.log(wide + " " + q.first + " " + q.second);
        Box spread = new Box(7, a.h, a.label);
        Box nested = new Box(spread.w, 8, spread.label);
        console.log(both(said("one", 1), new Box(a.w, said("two", 2), a.label)));
        console.log(nested.toString() + " " + (a.w > 5 || new Box(said("three", 3), a.h, a.label).w == 3));
        console.log(Integer.toString(widths(a, 3)));
        Step s = new Step(1, "s").next().next();
        Two<Integer> same = new Two<Integer>(q.first, q.second);
        Two<String> words = new Two<String>("a", "b");
        Two<String> flipped = swapped(words);
        console.log(s.n + " " + s.tag + " " + same.first + same.second + " " + flipped.first + flipped.second);
        console.log(size(doubled(new Circle(3))) + " " + size(doubled(new Square(5))));
        Box made = applied(n -> new Box(a.w, n, a.label));
        console.log(picked(true).toString() + " " + picked(false).toString() + " " + made.toString());
        Dial dial = new Dial(1, null);
        dial.level = 4;
        Dial turned = new Dial(dial.level, "m", dial.twice);
        Mark mark = new Mark(null);
        Mark bigger = new Mark(mark.note, 3);
        String t = turned.level + " ";
        @Nullable String subject = turned.note;
        String t2 = t + (subject == null ? "-" : subject) + " " + turned.twice + " ";
        @Nullable String subject2 = bigger.note;
        console.log(t2 + (subject2 == null ? "-" : subject2) + " " + bigger.size);
        Counted spread2 = Counted.one();
        Counted counted = new Counted(Counted.zero, spread2.tag);
        console.log(counted.n + " " + counted.tag + " " + Counted.label + " " + Counted.one().n);
        u = new Box(1, 1);
        Box spread3 = u;
        Box kept = new Box(moved(), spread3.h, spread3.label);
        console.log(kept.toString() + " " + u.toString() + " " + checked(a, b));
        int t3;
        try {
            t3 = positive(-1);
        } catch (RuntimeException ignored) {
            t3 = 0;
        }
        int t4 = t3;
        int t5;
        try {
            t5 = positive(5);
        } catch (RuntimeException ignored2) {
            t5 = -1;
        }
        Box caught = new Box(t4, t5, a.label);
        String t6 = caught.toString() + " ";
        String t7;
        try {
            t7 = sized(a, 4).toString();
        } catch (RuntimeException ignored3) {
            t7 = "-";
        }
        console.log(t6 + t7);
        String t8;
        try {
            sized(a, -1);
            t8 = "sized";
        } catch (RuntimeException ignored4) {
            t8 = "bubbled";
        }
        console.log(t8);
        console.log(jumped(true, a) + " " + jumped(false, a) + " " + looped(5));
        console.log(rescued(a, 4) + " " + rescued(a, -1));
        gate = new CompletableFuture<>();
        Supplier<Generator<Optional<? super Object>>> fn2 = () -> {
            class CaseIndexCell {
                int value;
            }
            final CaseIndexCell caseIndex = new CaseIndexCell();
            caseIndex.value = 0;
            class LaterCell {
                @Nullable Box value;
            }
            final LaterCell later = new LaterCell();
            later.value = null;
            class ArgCell {
                int value;
            }
            final ArgCell arg = new ArgCell();
            arg.value = 0;
            class Arg2Cell {
                int value;
            }
            final Arg2Cell arg2 = new Arg2Cell();
            arg2.value = 0;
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
                            arg.value = a.w;
                            caseIndex.value = 3;
                            break;
                        case 1:
                            arg2.value = -1;
                            caseIndex.value = 2;
                            break;
                        case 2:
                            later.value = new Box(arg.value, arg2.value, "later");
                            console.log(later.value.toString());
                            return DoneResult.get();
                        case 3:
                            try {
                                awaited.value = gate;
                                caseIndex.value = 4;
                                Core.awakeUpon(awaited.value, generator);
                                return new ValueResult<>(Optional.empty());
                            } catch (RuntimeException ignored5) {
                                caseIndex.value = 1;
                            }
                            break;
                        case 4:
                            try {
                                arg2.value = Core.getPromiseResult(awaited.value);
                                caseIndex.value = 2;
                            } catch (RuntimeException ignored6) {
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
        gate.complete(6);
    }
}
