package test_assert_panics;

import java.util.List;
import temper.core.Core;
import temper.std.testing.PanicBlock;
import temper.std.testing.Test;

public final class TestAssertPanicsTest {
    static int at(List<Integer> ls, int i) {
        return Core.listGet(ls, i);
    }

    static int lucky(List<Integer> ls, int i) throws Unlucky {
        if (i == 99) {
            throw new Unlucky();
        }
        return at(ls, i);
    }

    static int divide(int a, int b) {
        return Core.div(a, b);
    }

    static long remainder(long a, long b) {
        return Core.mod(a, b);
    }

    static Square squared(Shape s) {
        return Core.cast(Square.class, s);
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
    public void passesPastAnOrelse() {
        Test test = new Test();
        Throwable failure = null;
        try {
            PanicBlock fn = () -> {
                int n;
                try {
                    n = lucky(List.<Integer>of(1, 2), 5);
                } catch (Unlucky ignored) {
                    n = -1;
                }
                test.assert_(n == -1, () -> "caught by an orelse");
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
    public void passesWhenTheBlockPanicsForAnError() {
        Test test = new Test();
        Throwable failure2 = null;
        try {
            PanicBlock fn = () -> {
                try {
                    lucky(List.<Integer>of(1, 2), 99);
                } catch (Unlucky failure) {
                    throw new AssertionError("panic", failure);
                }
            };
            test.assertPanics(fn);
        } catch (Throwable e) {
            failure2 = e;
            throw e;
        } finally {
            Core.endTest(failure2, test::softFailToHard);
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
            PanicBlock fn = () -> {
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
            PanicBlock fn = () -> {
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
            PanicBlock fn = () -> {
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
    public void failsWhenItsBodyThrows() {
        Test test = new Test();
        Throwable failure = null;
        try {
            lucky(List.<Integer>of(1, 2), 99);
        } catch (Throwable e) {
            failure = e;
            throw e;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }

    @org.junit.jupiter.api.Test
    public void failsWhenItsBodyThrowsACoreError() {
        Test test = new Test();
        Throwable failure = null;
        try {
            int i = Core.stringToInt("x");
            lucky(List.<Integer>of(1, 2), i);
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
                int actual = lucky(List.<Integer>of(1, 2), 0);
                int expected = 1;
                test.assert_(actual == expected, () -> "expected lucky([1, 2], 0) == (" + expected + ") not (" + actual + ")");
            }
        } catch (Throwable e) {
            failure = e;
            throw e;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }
}
