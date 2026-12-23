using Microsoft.VisualStudio.TestTools.UnitTesting;
using System.Collections.Generic;
using System.Globalization;
using System.Runtime.CompilerServices;
using TemperLang.Core;
using TemperLang.Std.Testing;

namespace Reach;

[TestClass]
public class ReachTests
{
    internal static readonly int testFactor;
    internal static volatile int testCount;
    internal static readonly IReadOnlyList<IReadOnlyList<TestPair>> testPairGroups;

    internal static int ForTests(int n)
    {
        return n * testFactor;
    }

    internal static void AddArea(ITestShape shape)
    {
        testCount = testCount + shape.Area();
    }

    static ReachTests()
    {
        RuntimeHelpers.RunClassConstructor(typeof(ReachGlobal).TypeHandle);
        testFactor = ReachGlobal.@base * 2;
        testCount = 0;
        IReadOnlyList<TestPair> testPairs = Listed.CreateReadOnlyList<TestPair>(new TestPair(1, 2), new TestPair(3, 6));
        testPairGroups = Listed.CreateReadOnlyList<IReadOnlyList<TestPair>>(testPairs, Listed.CreateReadOnlyList<TestPair>(new TestPair(-4, -8)));
    }

    [TestMethod]
    public void TestParts()
    {
        Test test = new Test();
        try
        {
            ITestShape shape = new TestSquare(ForTests(2));
            AddArea(shape);
            testCount = testCount + shape.Area();
            {
                int actual = testCount;
                int expected = 32;
                test.Assert(actual == expected, () => string.Create(CultureInfo.InvariantCulture, $"expected testCount == ({expected}) not ({actual})"));
            }
            {
                int actual = ReachGlobal.@checked;
                int expected = 3;
                test.Assert(actual == expected, () => string.Create(CultureInfo.InvariantCulture, $"expected checked == ({expected}) not ({actual})"));
            }
            {
                int actual = ReachGlobal.shownCount;
                int expected = 2;
                test.Assert(actual == expected, () => string.Create(CultureInfo.InvariantCulture, $"expected shownCount == ({expected}) not ({actual})"));
            }
            ReachGlobal.shownCount = 0;
            ReachGlobal.Shown(0);
            {
                int actual = ReachGlobal.shownCount;
                int expected = 1;
                test.Assert(actual == expected, () => string.Create(CultureInfo.InvariantCulture, $"expected shownCount == ({expected}) not ({actual})"));
            }
            int pairs = 0;
            {
                int length = testPairGroups.Count;
                int i = 0;
                while (i < length)
                {
                    IReadOnlyList<TestPair> group = Listed.Get(testPairGroups, i);
                    i = i + 1;
                    {
                        int length2 = group.Count;
                        int i2 = 0;
                        while (i2 < length2)
                        {
                            TestPair pair = Listed.Get(group, i2);
                            i2 = i2 + 1;
                            {
                                int actual = pair.Twice;
                                int expected = pair.N * 2;
                                test.Assert(actual == expected, () => string.Create(CultureInfo.InvariantCulture, $"expected pair.twice == ({expected}) not ({actual})"));
                            }
                            pairs = pairs + 1;
                        }
                    }
                }
            }
            {
                int actual = pairs;
                int expected = 3;
                test.Assert(actual == expected, () => string.Create(CultureInfo.InvariantCulture, $"expected pairs == ({expected}) not ({actual})"));
            }
        }
        finally
        {
            test.SoftFailToHard();
        }
    }
}
