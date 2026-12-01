using Microsoft.VisualStudio.TestTools.UnitTesting;
using System;
using System.Collections.Generic;
using System.Globalization;
using System.Linq;
using TemperLang.Core;
using TemperLang.Std.Testing;

namespace CallbackWalks;

[TestClass]
public class CallbackWalksTests
{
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

    internal static IDictionary<string, int> Letters()
    {
        IDictionary<string, int> m = new TemperLang.Core.OrderedDictionary<string, int>();
        m["a" + 1.ToString(CultureInfo.InvariantCulture)] = 1;
        m["b" + 2.ToString(CultureInfo.InvariantCulture)] = 2;
        m["c" + 3.ToString(CultureInfo.InvariantCulture)] = 3;
        return m;
    }

    [TestMethod]
    public void ReduceFromGrowing()
    {
        Test test = new Test();
        global::System.Exception? failure1 = null;
        try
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
            int v = Enumerable.Aggregate(Listed.AsReadOnly(g), 0, (Func<int, int, int>)fn);
            test.Assert(v == 12, () => "saw " + v.ToString(CultureInfo.InvariantCulture));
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
    public void MapShrinking()
    {
        Test test = new Test();
        global::System.Exception? failure2 = null;
        try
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
            int v = Listed.ToReadOnlyList(Enumerable.Select(Listed.AsReadOnly(w), (Func<string, string>)fn)).Count;
            test.Assert(v == 3, () => "saw " + v.ToString(CultureInfo.InvariantCulture));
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
    public void ReduceShrinking()
    {
        Test test = new Test();
        global::System.Exception? failure3 = null;
        try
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
            string all2 = Listed.Reduce(w, (Func<string, string, string>)fn);
            int v = all2.Length == 0 ? 0 : 1;
            test.Assert(v == 1, () => "saw " + v.ToString(CultureInfo.InvariantCulture));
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
    public void FilterGrowing()
    {
        Test test = new Test();
        global::System.Exception? failure4 = null;
        try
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
            int v = Listed.ToReadOnlyList(Enumerable.Where(g, (Func<int, bool>)fn)).Count;
            test.Assert(v == 2, () => "saw " + v.ToString(CultureInfo.InvariantCulture));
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
    public void JoinGrowing()
    {
        Test test = new Test();
        global::System.Exception? failure5 = null;
        try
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
            string joined = Listed.Join(g, ",", (Func<int, string>)fn);
            int v = joined.Length == 0 ? 0 : 1;
            test.Assert(v == 1, () => "saw " + v.ToString(CultureInfo.InvariantCulture));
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
    public void ForEachRemoving()
    {
        Test test = new Test();
        global::System.Exception? failure6 = null;
        try
        {
            IDictionary<string, int> m = Letters();
            int v = 0;
            void fn(string k, int n)
            {
                if (m.ContainsKey("c3"))
                {
                    Core.RemoveGet(m, "c3");
                }
                v = v + n;
            }
            Mapped.ForEach(m, (Action<string, int>)fn);
            test.Assert(v == 6, () => "saw " + v.ToString(CultureInfo.InvariantCulture));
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
    public void ForEachAdding()
    {
        Test test = new Test();
        global::System.Exception? failure7 = null;
        try
        {
            IDictionary<string, int> m = Letters();
            int v = 0;
            void fn(string k, int n)
            {
                v = v + 1;
                if (m.Count < 30)
                {
                    m["k" + m.Count.ToString(CultureInfo.InvariantCulture)] = 1;
                }
            }
            Mapped.ForEach(m, (Action<string, int>)fn);
            test.Assert(v == 3, () => "saw " + v.ToString(CultureInfo.InvariantCulture));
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
    public void ToListWithRemoving()
    {
        Test test = new Test();
        global::System.Exception? failure8 = null;
        try
        {
            IDictionary<string, int> m = Letters();
            int fn(string k, int n)
            {
                if (m.ContainsKey("c3"))
                {
                    Core.RemoveGet(m, "c3");
                }
                return n;
            }
            int v = Mapped.ToListWith(Mapped.AsReadOnly(m), (Func<string, int, int>)fn).Count;
            test.Assert(v == 3, () => "saw " + v.ToString(CultureInfo.InvariantCulture));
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
