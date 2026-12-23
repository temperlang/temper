package reach;

import java.util.List;
import temper.core.Core;
import temper.std.testing.Test;

public final class ReachTest {
    static final int testFactor;
    static volatile int testCount;
    static final List<List<TestPair>> testPairGroups;

    static int forTests(int n) {
        return n * testFactor;
    }

    static void addArea(TestShape shape) {
        testCount = testCount + shape.area();
    }

    static {
        ReachGlobal.initStatics();
        testFactor = ReachGlobal.base * 2;
        testCount = 0;
        List<TestPair> testPairs = List.<TestPair>of(new TestPair(1, 2), new TestPair(3, 6));
        testPairGroups = List.<List<TestPair>>of(testPairs, List.<TestPair>of(new TestPair(-4, -8)));
    }

    @org.junit.jupiter.api.Test
    public void testParts() {
        Test test = new Test();
        try {
            TestShape shape = new TestSquare(forTests(2));
            addArea(shape);
            testCount = testCount + shape.area();
            {
                int actual = testCount;
                int expected = 32;
                test.assert_(actual == expected, () -> "expected testCount == (" + expected + ") not (" + actual + ")");
            }
            {
                int actual = ReachGlobal.checked;
                int expected = 3;
                test.assert_(actual == expected, () -> "expected checked == (" + expected + ") not (" + actual + ")");
            }
            {
                int actual = ReachGlobal.shownCount;
                int expected = 2;
                test.assert_(actual == expected, () -> "expected shownCount == (" + expected + ") not (" + actual + ")");
            }
            ReachGlobal.shownCount = 0;
            ReachGlobal.shown(0);
            {
                int actual = ReachGlobal.shownCount;
                int expected = 1;
                test.assert_(actual == expected, () -> "expected shownCount == (" + expected + ") not (" + actual + ")");
            }
            int pairs = 0;
            {
                int length = testPairGroups.size();
                int i = 0;
                while (i < length) {
                    List<TestPair> group = Core.listGet(testPairGroups, i);
                    i = i + 1;
                    {
                        int length2 = group.size();
                        int i2 = 0;
                        while (i2 < length2) {
                            TestPair pair = Core.listGet(group, i2);
                            i2 = i2 + 1;
                            {
                                int actual = pair.twice;
                                int expected = pair.n * 2;
                                test.assert_(actual == expected, () -> "expected pair.twice == (" + expected + ") not (" + actual + ")");
                            }
                            pairs = pairs + 1;
                        }
                    }
                }
            }
            {
                int actual = pairs;
                int expected = 3;
                test.assert_(actual == expected, () -> "expected pairs == (" + expected + ") not (" + actual + ")");
            }
        } finally {
            test.softFailToHard();
        }
    }
}
