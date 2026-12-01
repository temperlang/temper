using Microsoft.VisualStudio.TestTools.UnitTesting;
using System;
using System.Collections.Generic;
using System.Globalization;
using System.Linq;
using System.Runtime.CompilerServices;
using TemperLang.Core;
using TemperLang.Std.Testing;

namespace CallbackWalks;

[TestClass]
public class CallbackWalksTests
{
    internal static readonly ILoggingConsole console;

    internal static IList<string> Words()
    {
        IList<string> w = new List<string>();
        {
            int i = 0;
            while (i < 3)
            {
                w.Add("w" + i.ToString(CultureInfo.InvariantCulture));
                i = i + 1;
            }
        }
        return w;
    }

    internal static int ReduceFromGrowing()
    {
        IList<int> g = new List<int>(Listed.CreateReadOnlyList<int>(1, 2));
        int fn(int sum, int n)
        {
            if (g.Count < 4)
            {
                g.Add(9);
            }
            return sum * 10 + n;
        }
        return Enumerable.Aggregate(Listed.AsReadOnly(g), 0, (Func<int, int, int>)fn);
    }

    internal static int MapShrinking()
    {
        IList<string> w = Words();
        string fn(string s)
        {
            if (w.Count > 1)
            {
                Listed.RemoveLast(w);
            }
            return s;
        }
        return Listed.ToReadOnlyList(Enumerable.Select(Listed.AsReadOnly(w), (Func<string, string>)fn)).Count;
    }

    internal static int ReduceShrinking()
    {
        IList<string> w = Words();
        string fn(string all, string s)
        {
            if (w.Count > 1)
            {
                Listed.RemoveLast(w);
            }
            return all;
        }
        string all2 = Listed.Reduce(Listed.AsReadOnly(w), (Func<string, string, string>)fn);
        if (all2.Length == 0)
        {
            return 0;
        }
        else
        {
            return 1;
        }
    }

    internal static int FilterGrowing()
    {
        IList<int> g = new List<int>(Listed.CreateReadOnlyList<int>(1, 2));
        bool fn(int n)
        {
            if (g.Count < 4)
            {
                g.Add(9);
            }
            return true;
        }
        return Listed.ToReadOnlyList(Enumerable.Where(Listed.AsReadOnly(g), (Func<int, bool>)fn)).Count;
    }

    internal static int JoinGrowing()
    {
        IList<int> g = new List<int>(Listed.CreateReadOnlyList<int>(1, 2));
        string fn(int n)
        {
            if (g.Count < 4)
            {
                g.Add(9);
            }
            return n.ToString(CultureInfo.InvariantCulture);
        }
        string joined = Listed.Join(Listed.AsReadOnly(g), ",", (Func<int, string>)fn);
        if (joined.Length == 0)
        {
            return 0;
        }
        else
        {
            return 1;
        }
    }

    internal static IDictionary<string, int> Letters()
    {
        IDictionary<string, int> m = new TemperLang.Core.OrderedDictionary<string, int>();
        m["a" + 1.ToString(CultureInfo.InvariantCulture)] = 1;
        m["b" + 2.ToString(CultureInfo.InvariantCulture)] = 2;
        m["c" + 3.ToString(CultureInfo.InvariantCulture)] = 3;
        return m;
    }

    internal static int ForEachRemoving()
    {
        IDictionary<string, int> m = Letters();
        int sum = 0;
        void fn(string k, int v)
        {
            if (m.ContainsKey("c3"))
            {
                try
                {
                    Core.RemoveGet(m, "c3");
                }
                catch (MissingKey)
                {
                }
            }
            sum = sum + v;
        }
        Mapped.ForEach(Mapped.AsReadOnly(m), (Action<string, int>)fn);
        return sum;
    }

    internal static int ForEachAdding()
    {
        IDictionary<string, int> m = Letters();
        int count = 0;
        void fn(string k, int v)
        {
            count = count + 1;
            if (m.Count < 30)
            {
                m["k" + m.Count.ToString(CultureInfo.InvariantCulture)] = 1;
            }
        }
        Mapped.ForEach(Mapped.AsReadOnly(m), (Action<string, int>)fn);
        return count;
    }

    internal static int ToListWithRemoving()
    {
        IDictionary<string, int> m = Letters();
        int fn(string k, int v)
        {
            if (m.ContainsKey("c3"))
            {
                try
                {
                    Core.RemoveGet(m, "c3");
                }
                catch (MissingKey)
                {
                }
            }
            return v;
        }
        return Mapped.ToListWith(Mapped.AsReadOnly(m), (Func<string, int, int>)fn).Count;
    }

    static CallbackWalksTests()
    {
        RuntimeHelpers.RunClassConstructor(typeof(CallbackWalksGlobal).TypeHandle);
        console = Support.Logging.LoggingConsoleFactory.CreateConsole("CallbackWalks");
    }

    [TestMethod]
    public void WalkReduceFromGrowing()
    {
        Test test = new Test();
        global::System.Exception? failure1 = null;
        try
        {
            console.Log("reduceFrom growing " + ReduceFromGrowing().ToString(CultureInfo.InvariantCulture));
        }
        catch (global::System.Exception e1)
        {
            failure1 = e1;
            throw;
        }
        finally
        {
            global::TemperLang.Core.Async.EndTest(failure1, test.SoftFailToHard);
        }
    }

    [TestMethod]
    public void WalkMapShrinking()
    {
        Test test = new Test();
        global::System.Exception? failure2 = null;
        try
        {
            console.Log("map shrinking " + MapShrinking().ToString(CultureInfo.InvariantCulture));
        }
        catch (global::System.Exception e2)
        {
            failure2 = e2;
            throw;
        }
        finally
        {
            global::TemperLang.Core.Async.EndTest(failure2, test.SoftFailToHard);
        }
    }

    [TestMethod]
    public void WalkReduceShrinking()
    {
        Test test = new Test();
        global::System.Exception? failure3 = null;
        try
        {
            console.Log("reduce shrinking " + ReduceShrinking().ToString(CultureInfo.InvariantCulture));
        }
        catch (global::System.Exception e3)
        {
            failure3 = e3;
            throw;
        }
        finally
        {
            global::TemperLang.Core.Async.EndTest(failure3, test.SoftFailToHard);
        }
    }

    [TestMethod]
    public void WalkFilterGrowing()
    {
        Test test = new Test();
        global::System.Exception? failure4 = null;
        try
        {
            console.Log("filter growing " + FilterGrowing().ToString(CultureInfo.InvariantCulture));
        }
        catch (global::System.Exception e4)
        {
            failure4 = e4;
            throw;
        }
        finally
        {
            global::TemperLang.Core.Async.EndTest(failure4, test.SoftFailToHard);
        }
    }

    [TestMethod]
    public void WalkJoinGrowing()
    {
        Test test = new Test();
        global::System.Exception? failure5 = null;
        try
        {
            console.Log("join growing " + JoinGrowing().ToString(CultureInfo.InvariantCulture));
        }
        catch (global::System.Exception e5)
        {
            failure5 = e5;
            throw;
        }
        finally
        {
            global::TemperLang.Core.Async.EndTest(failure5, test.SoftFailToHard);
        }
    }

    [TestMethod]
    public void WalkForEachRemoving()
    {
        Test test = new Test();
        global::System.Exception? failure6 = null;
        try
        {
            console.Log("forEach removing " + ForEachRemoving().ToString(CultureInfo.InvariantCulture));
        }
        catch (global::System.Exception e6)
        {
            failure6 = e6;
            throw;
        }
        finally
        {
            global::TemperLang.Core.Async.EndTest(failure6, test.SoftFailToHard);
        }
    }

    [TestMethod]
    public void WalkForEachAdding()
    {
        Test test = new Test();
        global::System.Exception? failure7 = null;
        try
        {
            console.Log("forEach adding " + ForEachAdding().ToString(CultureInfo.InvariantCulture));
        }
        catch (global::System.Exception e7)
        {
            failure7 = e7;
            throw;
        }
        finally
        {
            global::TemperLang.Core.Async.EndTest(failure7, test.SoftFailToHard);
        }
    }

    [TestMethod]
    public void WalkToListWithRemoving()
    {
        Test test = new Test();
        global::System.Exception? failure8 = null;
        try
        {
            console.Log("toListWith removing " + ToListWithRemoving().ToString(CultureInfo.InvariantCulture));
        }
        catch (global::System.Exception e8)
        {
            failure8 = e8;
            throw;
        }
        finally
        {
            global::TemperLang.Core.Async.EndTest(failure8, test.SoftFailToHard);
        }
    }
}
