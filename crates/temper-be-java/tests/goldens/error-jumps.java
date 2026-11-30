package error_jumps;

import java.util.ArrayList;
import java.util.List;
import java.util.function.Function;
import java.util.function.Supplier;
import java.util.logging.Logger;
import temper.core.BrokenGenerator;
import temper.core.Core;
import temper.core.Core.Console;
import temper.core.Generator;
import temper.core.Generator.DoneResult;
import temper.core.Generator.Result;
import temper.core.Generator.ValueResult;
import temper.core.Nullable;

public final class ErrorJumpsGlobal {
    private ErrorJumpsGlobal() {}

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

    static int checked(int n) throws TooBig {
        if (n > 2) {
            throw new TooBig(n);
        }
        return n;
    }

    static Generator<Integer> generated(Supplier<Generator<Integer>> make) {
        return make.get();
    }

    static {
        Console console = Core.getConsole(Logger.getLogger("error_jumps"));
        console.log(scan(List.of("a", "x", "stop", "a")));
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
                                caseIndex.value = 4;
                                return new ValueResult<>(checked(i.value));
                            } catch (TooBig failure) {
                                e.value = failure;
                                caseIndex.value = 3;
                            }
                            break;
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
    }
}
