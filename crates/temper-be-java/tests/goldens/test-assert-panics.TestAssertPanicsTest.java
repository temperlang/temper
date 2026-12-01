package test_assert_panics;

import java.util.AbstractMap.SimpleImmutableEntry;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Map.Entry;
import temper.core.Core;
import temper.core.Nullable;
import temper.std.testing.Test;

public final class TestAssertPanicsTest {
    static int at(List<Integer> ls, int i) {
        return Core.listGet(ls, i);
    }

    static int divide(int a, int b) {
        return a / b;
    }

    static long remainder(long a, long b) {
        return a % b;
    }

    static Square squared(Shape s) {
        return Core.cast(Square.class, s);
    }

    static int codePoint(int n) {
        return n;
    }

    @org.junit.jupiter.api.Test
    public void passesBefore() {
        Test test = new Test();
        Throwable failure = null;
        try {
            {
                int actual = at(List.<Integer>of(1, 2), 1);
                int expected = 2;
                test.assert_(actual == expected, () -> "expected at([1, 2], 1) == (" + expected + ") not (" + actual + ")");
            }
        } catch (Throwable e) {
            failure = e;
            throw e;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }

    @org.junit.jupiter.api.Test
    public void passesWhenTheBlockPanics() {
        Test test = new Test();
        Throwable failure = null;
        try {
            test.assertPanics(() -> at(List.<Integer>of(1, 2), 5));
            test.assertPanics(() -> Core.throwAssertionError("panic"));
        } catch (Throwable e) {
            failure = e;
            throw e;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }

    @org.junit.jupiter.api.Test
    public void passesWhenDivisionByZeroOrACastPanics() {
        Test test = new Test();
        Throwable failure = null;
        try {
            test.assertPanics(() -> divide(1, 0));
            test.assertPanics(() -> remainder(1L, 0L));
            test.assertPanics(() -> squared(new Circle()));
            squared(new Square());
            {
                int actual = divide(-7, 2);
                int expected = -3;
                test.assert_(actual == expected, () -> "expected divide(-7, 2) == (" + expected + ") not (" + actual + ")");
            }
        } catch (Throwable e) {
            failure = e;
            throw e;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }

    @org.junit.jupiter.api.Test
    public void passesWhenBuiltinsBugsPanic() {
        Test test = new Test();
        Throwable failure = null;
        try {
            test.assertPanics(() -> Core.stringFromCodePoint(codePoint(1114112)));
            test.assertPanics(() -> Core.stringFromCodePoints(List.<Integer>of(65, codePoint(55296))));
            test.assertPanics(() -> Core.stringBuilderAppendCodePoint(new StringBuilder(), codePoint(-1)));
            Map<String, Integer> m = Core.mapConstructor(List.<Entry<String, Integer>>of(new SimpleImmutableEntry<String, Integer>("a", 1)));
            test.assertPanics(() -> Core.mappedGet(m, "b"));
            Map<String, Integer> mb = new LinkedHashMap<>();
            test.assertPanics(() -> Core.mapBuilderRemove(mb, "b"));
            @Nullable String nothing = null;
            test.assertPanics(() -> Core.requireNonNull(nothing));
            {
                int actual = Core.mappedGet(m, "a");
                int expected = 1;
                test.assert_(actual == expected, () -> "expected m[\"a\"] == (" + expected + ") not (" + actual + ")");
            }
            {
                int actual = m.getOrDefault("b", 7);
                int expected = 7;
                test.assert_(actual == expected, () -> "expected m.getOr(\"b\", 7) == (" + expected + ") not (" + actual + ")");
            }
            {
                String actual = Core.stringFromCodePoint(codePoint(65));
                String expected = "A";
                test.assert_(actual.equals(expected), () -> "expected String.fromCodePoint(codePoint(0x41)) == (" + expected + ") not (" + actual + ")");
            }
        } catch (Throwable e) {
            failure = e;
            throw e;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }

    @org.junit.jupiter.api.Test
    public void failsWhenTheBlockReturns() {
        Test test = new Test();
        Throwable failure = null;
        try {
            test.assertPanics(() -> at(List.<Integer>of(1, 2), 0));
        } catch (Throwable e) {
            failure = e;
            throw e;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }

    @org.junit.jupiter.api.Test
    public void failsWithItsMessage() {
        Test test = new Test();
        Throwable failure = null;
        try {
            test.assertPanics(() -> at(List.<Integer>of(1, 2), 1), "reading index 1 panics");
        } catch (Throwable e) {
            failure = e;
            throw e;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }

    @org.junit.jupiter.api.Test
    public void goesOnAfterFailing() {
        Test test = new Test();
        Throwable failure = null;
        try {
            test.assertPanics(() -> at(List.<Integer>of(1, 2), 0));
            test.assert_(false, () -> "went on");
        } catch (Throwable e) {
            failure = e;
            throw e;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }

    @org.junit.jupiter.api.Test
    public void nests() {
        Test test = new Test();
        Throwable failure = null;
        try {
            Runnable fn = () -> {
                test.assertPanics(() -> Core.throwAssertionError("panic"));
                test.assertPanics(() -> at(List.<Integer>of(1, 2), 0), "inner returns");
                throw new AssertionError("panic");
            };
            test.assertPanics(fn);
        } catch (Throwable e) {
            failure = e;
            throw e;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }

    @org.junit.jupiter.api.Test
    public void keepsWhatTheBlockChanged() {
        Test test = new Test();
        Throwable failure = null;
        try {
            class NCell {
                int value;
            }
            final NCell n = new NCell();
            n.value = 0;
            Runnable fn = () -> {
                n.value = n.value + 1;
                throw new AssertionError("panic");
            };
            test.assertPanics(fn);
            test.assert_(n.value == 1, () -> "lost the change");
        } catch (Throwable e) {
            failure = e;
            throw e;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }

    @org.junit.jupiter.api.Test
    public void failsOnAPanicAfterTheBlock() {
        Test test = new Test();
        Throwable failure = null;
        try {
            test.assertPanics(() -> Core.throwAssertionError("panic"));
            at(List.<Integer>of(1, 2), 7);
        } catch (Throwable e) {
            failure = e;
            throw e;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }

    @org.junit.jupiter.api.Test
    public void endsOnAFailInTheBlock() {
        Test test = new Test();
        Throwable failure = null;
        try {
            Runnable fn = () -> {
                test.fail("failed inside");
                throw new AssertionError("panic");
            };
            test.assertPanics(fn);
            test.fail("swallowed");
            throw new AssertionError("panic");
        } catch (Throwable e) {
            failure = e;
            throw e;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }

    @org.junit.jupiter.api.Test
    public void passesAfter() {
        Test test = new Test();
        Throwable failure = null;
        try {
            {
                int actual = at(List.<Integer>of(1, 2), 0);
                int expected = 1;
                test.assert_(actual == expected, () -> "expected at([1, 2], 0) == (" + expected + ") not (" + actual + ")");
            }
        } catch (Throwable e) {
            failure = e;
            throw e;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }
}
