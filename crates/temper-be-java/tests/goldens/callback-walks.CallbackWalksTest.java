package callback_walks;

import callback_walks.function.StringInt32Int32;
import callback_walks.function.StringInt32Procedure;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.function.BiFunction;
import java.util.function.Function;
import java.util.function.IntBinaryOperator;
import java.util.function.IntFunction;
import java.util.function.IntPredicate;
import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.Console;
import temper.core.MissingKey;
import temper.std.testing.Test;

public final class CallbackWalksTest {
    static final Console console;

    static List<String> words() {
        List<String> w = new ArrayList<>();
        {
            int i = 0;
            while (i < 3) {
                w.add("w" + i);
                i = i + 1;
            }
        }
        return w;
    }

    static int reduceFromGrowing() {
        List<Integer> g = new ArrayList<>(List.<Integer>of(1, 2));
        IntBinaryOperator fn = (sum, n) -> {
            if (g.size() < 4) {
                g.add(9);
            }
            return sum * 10 + n;
        };
        return Core.listedReduceIntToInt(g, 0, fn);
    }

    static int mapShrinking() {
        List<String> w = words();
        Function<String, String> fn = s -> {
            if (w.size() > 1) {
                Core.listRemoveLast(w);
            }
            return s;
        };
        return Core.listMapObjToObj(w, fn).size();
    }

    static int reduceShrinking() {
        List<String> w = words();
        BiFunction<String, String, String> fn = (all, s) -> {
            if (w.size() > 1) {
                Core.listRemoveLast(w);
            }
            return all;
        };
        String all2 = Core.listedReduceObj(w, fn::apply);
        if (all2.isEmpty()) {
            return 0;
        } else {
            return 1;
        }
    }

    static int filterGrowing() {
        List<Integer> g = new ArrayList<>(List.<Integer>of(1, 2));
        IntPredicate fn = n -> {
            if (g.size() < 4) {
                g.add(9);
            }
            return true;
        };
        return Core.listFilterInt(g, fn).size();
    }

    static int joinGrowing() {
        List<Integer> g = new ArrayList<>(List.<Integer>of(1, 2));
        IntFunction<String> fn = n -> {
            if (g.size() < 4) {
                g.add(9);
            }
            return Integer.toString(n);
        };
        String joined = Core.listJoinInt(g, ",", fn);
        if (joined.isEmpty()) {
            return 0;
        } else {
            return 1;
        }
    }

    static Map<String, Integer> letters() {
        Map<String, Integer> m = new LinkedHashMap<>();
        m.put("a" + 1, 1);
        m.put("b" + 2, 2);
        m.put("c" + 3, 3);
        return m;
    }

    static int forEachRemoving() {
        Map<String, Integer> m = letters();
        class SumCell {
            int value;
        }
        final SumCell sum = new SumCell();
        sum.value = 0;
        StringInt32Procedure fn = (k, v) -> {
            if (m.containsKey("c3")) {
                try {
                    Core.mapBuilderRemove(m, "c3");
                } catch (MissingKey ignored) {
                }
            }
            sum.value = sum.value + v;
        };
        Core.mappedForEach(m, fn::accept);
        return sum.value;
    }

    static int forEachAdding() {
        Map<String, Integer> m = letters();
        class CountCell {
            int value;
        }
        final CountCell count = new CountCell();
        count.value = 0;
        StringInt32Procedure fn = (k, v) -> {
            count.value = count.value + 1;
            if (m.size() < 30) {
                m.put("k" + m.size(), 1);
            }
        };
        Core.mappedForEach(m, fn::accept);
        return count.value;
    }

    static int toListWithRemoving() {
        Map<String, Integer> m = letters();
        StringInt32Int32 fn = (k, v) -> {
            if (m.containsKey("c3")) {
                try {
                    Core.mapBuilderRemove(m, "c3");
                } catch (MissingKey ignored) {
                }
            }
            return v;
        };
        return Core.mappedToListWith(m, fn::applyAsInt).size();
    }

    static {
        CallbackWalksGlobal.initStatics();
        console = Core.getConsole(Logger.getLogger("callback_walks"));
    }

    @org.junit.jupiter.api.Test
    public void walkReduceFromGrowing() {
        Test test = new Test();
        Throwable failure = null;
        try {
            console.log("reduceFrom growing " + reduceFromGrowing());
        } catch (Throwable e) {
            failure = e;
            throw e;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }

    @org.junit.jupiter.api.Test
    public void walkMapShrinking() {
        Test test = new Test();
        Throwable failure = null;
        try {
            console.log("map shrinking " + mapShrinking());
        } catch (Throwable e) {
            failure = e;
            throw e;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }

    @org.junit.jupiter.api.Test
    public void walkReduceShrinking() {
        Test test = new Test();
        Throwable failure = null;
        try {
            console.log("reduce shrinking " + reduceShrinking());
        } catch (Throwable e) {
            failure = e;
            throw e;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }

    @org.junit.jupiter.api.Test
    public void walkFilterGrowing() {
        Test test = new Test();
        Throwable failure = null;
        try {
            console.log("filter growing " + filterGrowing());
        } catch (Throwable e) {
            failure = e;
            throw e;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }

    @org.junit.jupiter.api.Test
    public void walkJoinGrowing() {
        Test test = new Test();
        Throwable failure = null;
        try {
            console.log("join growing " + joinGrowing());
        } catch (Throwable e) {
            failure = e;
            throw e;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }

    @org.junit.jupiter.api.Test
    public void walkForEachRemoving() {
        Test test = new Test();
        Throwable failure = null;
        try {
            console.log("forEach removing " + forEachRemoving());
        } catch (Throwable e) {
            failure = e;
            throw e;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }

    @org.junit.jupiter.api.Test
    public void walkForEachAdding() {
        Test test = new Test();
        Throwable failure = null;
        try {
            console.log("forEach adding " + forEachAdding());
        } catch (Throwable e) {
            failure = e;
            throw e;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }

    @org.junit.jupiter.api.Test
    public void walkToListWithRemoving() {
        Test test = new Test();
        Throwable failure = null;
        try {
            console.log("toListWith removing " + toListWithRemoving());
        } catch (Throwable e) {
            failure = e;
            throw e;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }
}
