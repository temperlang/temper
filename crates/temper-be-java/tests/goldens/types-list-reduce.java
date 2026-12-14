package reduce;

import java.util.List;
import java.util.function.BiFunction;
import java.util.function.Predicate;
import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.Console;
import temper.core.Nullable;

public final class ReduceGlobal {
    private ReduceGlobal() {}

    static <T extends @Nullable Object> boolean all(List<T> items, Predicate<T> check) {
        BiFunction<Boolean, T, Boolean> fn = (result, it) -> {
            if (result) {
                return check.test(it);
            } else {
                return false;
            }
        };
        return Core.listedReduceObjToBool(items, true, fn::apply);
    }

    static {
        Console console = Core.getConsole(Logger.getLogger("reduce"));
        List<Integer> vals = List.<Integer>of(2, 3, 4);
        int sum = Core.listedReduceInt(vals, (sum2, n) -> sum2 + n);
        String poorReverseJoin = Core.listedReduceIntToObj(vals, "", (text, n) -> n + text);
        console.log("Reductions: " + sum + " " + poorReverseJoin);
        console.log("All even: " + all(vals, n -> n % 2 == 0));
        console.log("All positive: " + all(vals, n -> n > 0));
    }
}
