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
import temper.core.Core;
import temper.std.testing.Test;

public final class CallbackWalksTest {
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

    static Map<String, Integer> letters() {
        Map<String, Integer> m = new LinkedHashMap<>();
        m.put("a" + 1, 1);
        m.put("b" + 2, 2);
        m.put("c" + 3, 3);
        return m;
    }

    @org.junit.jupiter.api.Test
    public void reduceFromGrowing() {
        Test test = new Test();
        Throwable failure = null;
        try {
            List<Integer> g = new ArrayList<>(List.<Integer>of(1, 2));
            IntBinaryOperator fn = (sum, n) -> {
                if (g.size() < 4) {
                    g.add(9);
                }
                return sum * 10 + n;
            };
            int v = Core.listedReduceIntToInt(g, 0, fn);
            test.assert_(v == 12, () -> "saw " + v);
        } catch (Throwable e) {
            failure = e;
            throw e;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }

    @org.junit.jupiter.api.Test
    public void mapShrinking() {
        Test test = new Test();
        Throwable failure = null;
        try {
            List<String> w = words();
            Function<String, String> fn = s -> {
                if (w.size() > 1) {
                    Core.listRemoveLast(w);
                }
                return s;
            };
            int v = Core.listMapObjToObj(w, fn).size();
            test.assert_(v == 3, () -> "saw " + v);
        } catch (Throwable e) {
            failure = e;
            throw e;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }

    @org.junit.jupiter.api.Test
    public void reduceShrinking() {
        Test test = new Test();
        Throwable failure = null;
        try {
            List<String> w = words();
            BiFunction<String, String, String> fn = (all, s) -> {
                if (w.size() > 1) {
                    Core.listRemoveLast(w);
                }
                return all;
            };
            String all2 = Core.listedReduceObj(w, fn::apply);
            int v = all2.isEmpty() ? 0 : 1;
            test.assert_(v == 1, () -> "saw " + v);
        } catch (Throwable e) {
            failure = e;
            throw e;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }

    @org.junit.jupiter.api.Test
    public void filterGrowing() {
        Test test = new Test();
        Throwable failure = null;
        try {
            List<Integer> g = new ArrayList<>(List.<Integer>of(1, 2));
            IntPredicate fn = n -> {
                if (g.size() < 4) {
                    g.add(9);
                }
                return true;
            };
            int v = Core.listFilterInt(g, fn).size();
            test.assert_(v == 2, () -> "saw " + v);
        } catch (Throwable e) {
            failure = e;
            throw e;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }

    @org.junit.jupiter.api.Test
    public void joinGrowing() {
        Test test = new Test();
        Throwable failure = null;
        try {
            List<Integer> g = new ArrayList<>(List.<Integer>of(1, 2));
            IntFunction<String> fn = n -> {
                if (g.size() < 4) {
                    g.add(9);
                }
                return Integer.toString(n);
            };
            String joined = Core.listJoinInt(g, ",", fn);
            int v = joined.isEmpty() ? 0 : 1;
            test.assert_(v == 1, () -> "saw " + v);
        } catch (Throwable e) {
            failure = e;
            throw e;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }

    @org.junit.jupiter.api.Test
    public void forEachRemoving() {
        Test test = new Test();
        Throwable failure = null;
        try {
            Map<String, Integer> m = letters();
            class VCell {
                int value;
            }
            final VCell v = new VCell();
            v.value = 0;
            StringInt32Procedure fn = (k, n) -> {
                if (m.containsKey("c3")) {
                    Core.mapBuilderRemove(m, "c3");
                }
                v.value = v.value + n;
            };
            Core.mappedForEach(m, fn::accept);
            test.assert_(v.value == 6, () -> "saw " + v.value);
        } catch (Throwable e) {
            failure = e;
            throw e;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }

    @org.junit.jupiter.api.Test
    public void forEachAdding() {
        Test test = new Test();
        Throwable failure = null;
        try {
            Map<String, Integer> m = letters();
            class VCell {
                int value;
            }
            final VCell v = new VCell();
            v.value = 0;
            StringInt32Procedure fn = (k, n) -> {
                v.value = v.value + 1;
                if (m.size() < 30) {
                    m.put("k" + m.size(), 1);
                }
            };
            Core.mappedForEach(m, fn::accept);
            test.assert_(v.value == 3, () -> "saw " + v.value);
        } catch (Throwable e) {
            failure = e;
            throw e;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }

    @org.junit.jupiter.api.Test
    public void toListWithRemoving() {
        Test test = new Test();
        Throwable failure = null;
        try {
            Map<String, Integer> m = letters();
            StringInt32Int32 fn = (k, n) -> {
                if (m.containsKey("c3")) {
                    Core.mapBuilderRemove(m, "c3");
                }
                return n;
            };
            int v = Core.mappedToListWith(m, fn::applyAsInt).size();
            test.assert_(v == 3, () -> "saw " + v);
        } catch (Throwable e) {
            failure = e;
            throw e;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }
}
