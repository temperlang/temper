using Microsoft.VisualStudio.TestTools.UnitTesting;
using System;
using System.Collections.Generic;
using System.Globalization;
using System.Runtime.CompilerServices;
using TemperLang.Core;
using TemperLang.Std.Testing;

namespace HostErrorTests;

[TestClass]
public class HostErrorTestsTests
{
    internal static readonly ILoggingConsole console;

    /// <param name="f"><c>int Supplier&lt;int&gt;()</c></param>
    internal static int Specific(Func<int> f)
    {
        try
        {
            return f();
        }
        catch (Oops)
        {
            return -1;
        }
    }

    /// <exception cref="ParseException">Where it fails with ParseException.</exception>
    internal static int Parsed(string text)
    {
        int n = Core.ToInt(text);
        int h;
        try
        {
            h = HostErrorTestsGlobal.HostFails(1);
        }
        catch (Oops failure)
        {
            throw Core.Panic("panic", failure);
        }
        return n + h;
    }

    /// <exception cref="Oops">Where it fails with Oops.</exception>
    internal static int Checked(int n)
    {
        if (n > 1)
        {
            throw new Oops();
        }
        return n;
    }

    internal static string Counted(IReadOnlyList<string> texts)
    {
        IReadOnlyList<int> counts;
        try
        {
            counts = Listed.Map(texts, (string t) => Checked(Core.ToInt(t)));
        }
        catch (Exception failure1) when (failure1 is OopsException || failure1 is CoreException)
        {
            counts = Listed.CreateReadOnlyList<int>();
        }
        return "[" + Listed.Join(counts, ",", (int n) => n.ToString(CultureInfo.InvariantCulture)) + "]";
    }

    /// <param name="make"><c>IEnumerable&lt;int&gt; Supplier&lt;IEnumerable&lt;int&gt;&gt;()</c></param>
    internal static IEnumerable<int> Generated(Func<IEnumerable<int>> make)
    {
        return make();
    }

    internal static IEnumerable<int> Steps(bool host)
    {
        IEnumerable<int> fn()
        {
            int caseIndex = 0;
            Oops? caught = null;
            IGeneratorResult<int> convertedCoroutine(IEnumerable<int> generator)
            {
                while (true)
                {
                    int caseIndexLocal = caseIndex;
                    caseIndex = -1;
                    switch (caseIndexLocal)
                    {
                        case 0:
                            caseIndex = 4;
                            return new ValueResult<int>(0);
                        case 1:
                            throw new BrokenGenerator(caught!);
                        case 2:
                            caseIndex = 3;
                            return new ValueResult<int>(-1);
                        case 3:
                            try
                            {
                                throw new Oops();
                            }
                            catch (Oops failure)
                            {
                                caught = failure;
                                caseIndex = 1;
                                continue;
                            }
                        case 4:
                            try
                            {
                                if (host)
                                {
                                    HostErrorTestsGlobal.HostFails(1);
                                }
                            }
                            catch (Oops)
                            {
                                caseIndex = 2;
                                continue;
                            }
                            caseIndex = 3;
                            break;
                        default:
                            return Core.Done<int>();
                    }
                }
            }
            return Core.AdaptGeneratorFn<int>((Func<IEnumerable<int>, IGeneratorResult<int>>)convertedCoroutine);
        }
        return Generated(fn);
    }

    internal static string Stepped(IEnumerable<int> g)
    {
        try
        {
            Core.GeneratorNext(g);
        }
        catch (BrokenGenerator)
        {
        }
        bool failed = false;
        BrokenGenerator? caught = null;
        try
        {
            Core.GeneratorNext(g);
        }
        catch (BrokenGenerator failure)
        {
            caught = failure;
            failed = true;
        }
        if (failed)
        {
            {
                BrokenGenerator e = caught!;
                string @string = e.Message + ", caused by an Oops: ";
                Exception? it = e.InnerException;
                return @string + (it != null && it is Oops ? "true" : "false");
            }
        }
        return "no error";
    }

    static HostErrorTestsTests()
    {
        RuntimeHelpers.RunClassConstructor(typeof(HostErrorTestsGlobal).TypeHandle);
        console = Support.Logging.LoggingConsoleFactory.CreateConsole("HostErrorTests");
    }

    [TestMethod]
    public void HostErrorsArePanics()
    {
        Test test = new Test();
        global::System.Exception? failure2 = null;
        try
        {
            void fn()
            {
                int r;
                try
                {
                    r = HostErrorTestsGlobal.HostFails(1);
                }
                catch (Oops)
                {
                    r = -1;
                }
                test.Assert(r != -1, () => "expected r != -1");
            }
            test.AssertPanics(fn, "host error 1");
            void fn3()
            {
                int r;
                try
                {
                    r = HostErrorTestsGlobal.HostFails(2);
                }
                catch (Oops)
                {
                    r = -1;
                }
                test.Assert(r != -1, () => "expected r != -1");
            }
            test.AssertPanics(fn3, "host error 2");
            void fn4()
            {
                int r;
                try
                {
                    r = HostErrorTestsGlobal.HostFails(3);
                }
                catch (Oops)
                {
                    r = -1;
                }
                test.Assert(r != -1, () => "expected r != -1");
            }
            test.AssertPanics(fn4, "host error 3");
        }
        catch (global::System.Exception e1)
        {
            failure2 = e1;
            throw;
        }
        finally
        {
            global::TemperLang.Core.Async.EndTest(failure2, test.SoftFailToHard);
        }
    }

    [TestMethod]
    public void HostTestFailureIsNoPanic()
    {
        Test test = new Test();
        global::System.Exception? failure3 = null;
        try
        {
            test.AssertPanics(() => HostErrorTestsGlobal.HostFailsTest());
        }
        catch (global::System.Exception e2)
        {
            failure3 = e2;
            throw;
        }
        finally
        {
            global::TemperLang.Core.Async.EndTest(failure3, test.SoftFailToHard);
        }
    }

    [TestMethod]
    public void DeclaredTypeHandler()
    {
        Test test = new Test();
        global::System.Exception? failure4 = null;
        try
        {
            int h = Specific(() => HostErrorTestsGlobal.HostFails(1));
            test.Assert(h != -1, () => "caught");
        }
        catch (global::System.Exception e3)
        {
            failure4 = e3;
            throw;
        }
        finally
        {
            global::TemperLang.Core.Async.EndTest(failure4, test.SoftFailToHard);
        }
    }

    [TestMethod]
    public void ParseErrorHandler()
    {
        Test test = new Test();
        global::System.Exception? failure5 = null;
        try
        {
            int v;
            try
            {
                v = Parsed("1");
            }
            catch (ParseException)
            {
                v = -1;
            }
            test.Assert(v != -1, () => "caught");
        }
        catch (global::System.Exception e4)
        {
            failure5 = e4;
            throw;
        }
        finally
        {
            global::TemperLang.Core.Async.EndTest(failure5, test.SoftFailToHard);
        }
    }

    [TestMethod]
    public void SeveralLibrariesHandler()
    {
        Test test = new Test();
        global::System.Exception? failure6 = null;
        try
        {
            int j;
            try
            {
                j = Core.ToInt("2") + HostErrorTestsGlobal.HostFails(1);
            }
            catch (Exception e) when (e is CoreException || e is OopsException)
            {
                console.Log("caught " + e.Message);
                j = -1;
            }
            test.Assert(j != -1, () => "caught");
        }
        catch (global::System.Exception e5)
        {
            failure6 = e5;
            throw;
        }
        finally
        {
            global::TemperLang.Core.Async.EndTest(failure6, test.SoftFailToHard);
        }
    }

    [TestMethod]
    public void GenericCallHandler()
    {
        Test test = new Test();
        global::System.Exception? failure8 = null;
        try
        {
            string all = Counted(Listed.CreateReadOnlyList<string>("0", "1")) + " " + Counted(Listed.CreateReadOnlyList<string>("0", "x")) + " " + Counted(Listed.CreateReadOnlyList<string>("0", "9"));
            test.Assert(all == "[0,1] [] []", () => all);
            IReadOnlyList<int> h;
            try
            {
                h = Listed.Map(Listed.CreateReadOnlyList<string>("0"), (string t) => Core.ToInt(t) + HostErrorTestsGlobal.HostFails(1));
            }
            catch (Exception failure7) when (failure7 is OopsException || failure7 is CoreException)
            {
                h = Listed.CreateReadOnlyList<int>(-1);
            }
            test.Assert(Listed.Get(h, 0) != -1, () => "caught");
        }
        catch (global::System.Exception e6)
        {
            failure8 = e6;
            throw;
        }
        finally
        {
            global::TemperLang.Core.Async.EndTest(failure8, test.SoftFailToHard);
        }
    }

    [TestMethod]
    public void GeneratorStep()
    {
        Test test = new Test();
        global::System.Exception? failure9 = null;
        try
        {
            string ours = Stepped(Steps(false));
            string want = "broken generator, caused by an Oops: true";
            test.Assert(ours == want, () => ours);
            string theirs = Stepped(Steps(true));
            test.Assert(theirs == "", () => "caught: " + theirs);
        }
        catch (global::System.Exception e7)
        {
            failure9 = e7;
            throw;
        }
        finally
        {
            global::TemperLang.Core.Async.EndTest(failure9, test.SoftFailToHard);
        }
    }
}
