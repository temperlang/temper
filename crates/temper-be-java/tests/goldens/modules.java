package modules;

import java.util.function.Function;
import java.util.logging.Logger;
import modules.core.CoreGlobal;
import modules.core.Ratio;
import modules.helpers.HelpersGlobal;
import modules.helpers.Rule;
import modules.helpers.deep.DeepGlobal;
import modules.machine.MachineGlobal;
import temper.core.Core;
import temper.core.Core.Console;
import temper.core.Nullable;

public final class ModulesGlobal {
    private ModulesGlobal() {}

    static final int base2;

    public static int sum(int n) {
        return HelpersGlobal.twice(n) + HelpersGlobal.base + base2;
    }

    public static int ruled(int n) {
        Rule rule = x -> x + 3;
        return HelpersGlobal.applied(rule, n);
    }

    public static String viaApplies(Applies a) {
        return a.apply(x -> x + "1");
    }

    public static String viaSteps(Steps a) {
        return a.apply(x -> x + "2");
    }

    public static <T extends @Nullable Object> String viaOn(On<T> a, T f) {
        return a.apply(f);
    }

    public static String viaAgain(Again a) {
        return a.apply(x -> x + "3");
    }

    public static String viaPlainly(Plainly a) {
        return a.apply(x -> x + "4");
    }

    static {
        Console console = Core.getConsole(Logger.getLogger("modules"));
        int calls2 = HelpersGlobal.calls;
        base2 = 1;
        console.log(DeepGlobal.greet("modules"));
        console.log("sum " + sum(3));
        console.log("share " + CoreGlobal.share(7, 2) + " " + HelpersGlobal.intDoubled(21));
        console.log(new Engine("own").name + ", " + MachineGlobal.describe());
        HelpersGlobal.bump();
        HelpersGlobal.bump();
        console.log("calls " + calls2);
        console.log("calls now " + HelpersGlobal.bump());
        console.log("ruled " + ruled(4));
        Ratio half = new Ratio(1, 2);
        String t = half.eq(new Ratio(2, 4)) + " ";
        @Nullable Ratio left = CoreGlobal.ratioOf(3, 6);
        String t2 = t + (left == null ? false : left.eq(half)) + " ";
        Ratio left2 = half;
        @Nullable Ratio right = CoreGlobal.ratioOf(1, 0);
        console.log(t2 + !(right == null ? false : left2.eq(right)));
        Function<String, String> tripled = x -> x + "t";
        Both paired = new Both("a");
        String added = paired.apply(x -> x + "5");
        console.log("paired " + viaSteps(paired) + " " + viaOn(paired, tripled) + " " + paired.apply(tripled) + " " + added);
    }
}
