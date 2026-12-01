using Microsoft.VisualStudio.TestTools.UnitTesting;
using System;
using System.Collections.Generic;
using System.Globalization;
using System.Threading.Tasks;
using TemperLang.Core;
using TemperLang.Std.Testing;

namespace TestAsync;

[TestClass]
public class TestAsyncTests
{
    [TestMethod]
    public void FailsInAnAsyncBlock()
    {
        Test test = new Test();
        global::System.Exception? failure1 = null;
        try
        {
            IEnumerable<Tuple<object?>> fn()
            {
                int caseIndex = 0;
                IGeneratorResult<Tuple<object?>> convertedCoroutine(IEnumerable<Tuple<object?>> generator)
                {
                    int caseIndexLocal = caseIndex;
                    caseIndex = -1;
                    if (caseIndexLocal == 0)
                    {
                        test.Assert(unchecked(1 + 1) == 3, () => "failed in async");
                        return Core.Done<Tuple<object?>>();
                    }
                    else
                    {
                        return Core.Done<Tuple<object?>>();
                    }
                }
                return Core.AdaptGeneratorFn<Tuple<object?>>((Func<IEnumerable<Tuple<object?>>, IGeneratorResult<Tuple<object?>>>)convertedCoroutine);
            }
            global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn);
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
    public void PassesInAnAsyncBlock()
    {
        Test test = new Test();
        global::System.Exception? failure2 = null;
        try
        {
            IEnumerable<Tuple<object?>> fn()
            {
                int caseIndex = 0;
                IGeneratorResult<Tuple<object?>> convertedCoroutine(IEnumerable<Tuple<object?>> generator)
                {
                    int caseIndexLocal = caseIndex;
                    caseIndex = -1;
                    if (caseIndexLocal == 0)
                    {
                        test.Assert(unchecked(1 + 1) == 2, () => "not shown");
                        return Core.Done<Tuple<object?>>();
                    }
                    else
                    {
                        return Core.Done<Tuple<object?>>();
                    }
                }
                return Core.AdaptGeneratorFn<Tuple<object?>>((Func<IEnumerable<Tuple<object?>>, IGeneratorResult<Tuple<object?>>>)convertedCoroutine);
            }
            global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn);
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
    public void FailsInALaterTurn()
    {
        Test test = new Test();
        global::System.Exception? failure3 = null;
        try
        {
            TaskCompletionSource<int> pb = new TaskCompletionSource<int>();
            IEnumerable<Tuple<object?>> fn()
            {
                int caseIndex = 0;
                int n = 0;
                Task<int>? awaited = null;
                IGeneratorResult<Tuple<object?>> convertedCoroutine(IEnumerable<Tuple<object?>> generator)
                {
                    while (true)
                    {
                        int caseIndexLocal = caseIndex;
                        caseIndex = -1;
                        if (caseIndexLocal == 0)
                        {
                            awaited = pb.Task;
                            caseIndex = 3;
                            global::TemperLang.Core.Async.AwakeUpon(awaited!, generator);
                            return new ValueResult<Tuple<object?>>(Core.Empty());
                        }
                        else if (caseIndexLocal == 1)
                        {
                            n = -1;
                            caseIndex = 2;
                        }
                        else if (caseIndexLocal == 2)
                        {
                            test.Assert(n == 2, () => "later turn got " + n.ToString(CultureInfo.InvariantCulture));
                            return Core.Done<Tuple<object?>>();
                        }
                        else if (caseIndexLocal == 3)
                        {
                            try
                            {
                                n = global::TemperLang.Core.Async.GetPromiseResult(awaited!);
                            }
                            catch (BrokenPromise)
                            {
                                caseIndex = 1;
                                continue;
                            }
                            caseIndex = 2;
                        }
                        else
                        {
                            return Core.Done<Tuple<object?>>();
                        }
                    }
                }
                return Core.AdaptGeneratorFn<Tuple<object?>>((Func<IEnumerable<Tuple<object?>>, IGeneratorResult<Tuple<object?>>>)convertedCoroutine);
            }
            global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn);
            IEnumerable<Tuple<object?>> fn3()
            {
                int caseIndex = 0;
                IGeneratorResult<Tuple<object?>> convertedCoroutine(IEnumerable<Tuple<object?>> generator)
                {
                    int caseIndexLocal = caseIndex;
                    caseIndex = -1;
                    if (caseIndexLocal == 0)
                    {
                        global::TemperLang.Core.Async.CompletePromise(pb, 1);
                        return Core.Done<Tuple<object?>>();
                    }
                    else
                    {
                        return Core.Done<Tuple<object?>>();
                    }
                }
                return Core.AdaptGeneratorFn<Tuple<object?>>((Func<IEnumerable<Tuple<object?>>, IGeneratorResult<Tuple<object?>>>)convertedCoroutine);
            }
            global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn3);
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
    public void PassesAfterALaterTurn()
    {
        Test test = new Test();
        global::System.Exception? failure4 = null;
        try
        {
            {
                int actual = unchecked(1 + 1);
                int expected = 2;
                test.Assert(actual == expected, () => string.Create(CultureInfo.InvariantCulture, $"expected 1 + 1 == ({expected}) not ({actual})"));
            }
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
    public void FailsHardInAnAsyncBlock()
    {
        Test test = new Test();
        global::System.Exception? failure5 = null;
        try
        {
            IEnumerable<Tuple<object?>> fn()
            {
                int caseIndex = 0;
                IGeneratorResult<Tuple<object?>> convertedCoroutine(IEnumerable<Tuple<object?>> generator)
                {
                    int caseIndexLocal = caseIndex;
                    caseIndex = -1;
                    if (caseIndexLocal == 0)
                    {
                        test.Fail("failed hard in async");
                        throw Core.Panic("panic");
                    }
                    else
                    {
                        return Core.Done<Tuple<object?>>();
                    }
                }
                return Core.AdaptGeneratorFn<Tuple<object?>>((Func<IEnumerable<Tuple<object?>>, IGeneratorResult<Tuple<object?>>>)convertedCoroutine);
            }
            global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn);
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
    public void DiesInAnAsyncBlock()
    {
        Test test = new Test();
        global::System.Exception? failure6 = null;
        try
        {
            IEnumerable<Tuple<object?>> fn()
            {
                int caseIndex = 0;
                IGeneratorResult<Tuple<object?>> convertedCoroutine(IEnumerable<Tuple<object?>> generator)
                {
                    int caseIndexLocal = caseIndex;
                    caseIndex = -1;
                    if (caseIndexLocal == 0)
                    {
                        throw Core.Panic("panic");
                    }
                    else
                    {
                        return Core.Done<Tuple<object?>>();
                    }
                }
                return Core.AdaptGeneratorFn<Tuple<object?>>((Func<IEnumerable<Tuple<object?>>, IGeneratorResult<Tuple<object?>>>)convertedCoroutine);
            }
            global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn);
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
    public void PassesAfter()
    {
        Test test = new Test();
        global::System.Exception? failure7 = null;
        try
        {
            {
                int actual = unchecked(1 + 1);
                int expected = 2;
                test.Assert(actual == expected, () => string.Create(CultureInfo.InvariantCulture, $"expected 1 + 1 == ({expected}) not ({actual})"));
            }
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
    public void WaitsOnNothing()
    {
        Test test = new Test();
        global::System.Exception? failure8 = null;
        try
        {
            TaskCompletionSource<int> never = new TaskCompletionSource<int>();
            IEnumerable<Tuple<object?>> fn()
            {
                int caseIndex = 0;
                int n = 0;
                Task<int>? awaited = null;
                IGeneratorResult<Tuple<object?>> convertedCoroutine(IEnumerable<Tuple<object?>> generator)
                {
                    while (true)
                    {
                        int caseIndexLocal = caseIndex;
                        caseIndex = -1;
                        if (caseIndexLocal == 0)
                        {
                            awaited = never.Task;
                            caseIndex = 3;
                            global::TemperLang.Core.Async.AwakeUpon(awaited!, generator);
                            return new ValueResult<Tuple<object?>>(Core.Empty());
                        }
                        else if (caseIndexLocal == 1)
                        {
                            n = -1;
                            caseIndex = 2;
                        }
                        else if (caseIndexLocal == 2)
                        {
                            test.Assert(false, () => "ran " + n.ToString(CultureInfo.InvariantCulture));
                            return Core.Done<Tuple<object?>>();
                        }
                        else if (caseIndexLocal == 3)
                        {
                            try
                            {
                                n = global::TemperLang.Core.Async.GetPromiseResult(awaited!);
                            }
                            catch (BrokenPromise)
                            {
                                caseIndex = 1;
                                continue;
                            }
                            caseIndex = 2;
                        }
                        else
                        {
                            return Core.Done<Tuple<object?>>();
                        }
                    }
                }
                return Core.AdaptGeneratorFn<Tuple<object?>>((Func<IEnumerable<Tuple<object?>>, IGeneratorResult<Tuple<object?>>>)convertedCoroutine);
            }
            global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn);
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

    [TestMethod]
    public void OwnFailureWins()
    {
        Test test = new Test();
        global::System.Exception? failure9 = null;
        try
        {
            test.Assert(false, () => "soft failure");
            IEnumerable<Tuple<object?>> fn2()
            {
                int caseIndex = 0;
                IGeneratorResult<Tuple<object?>> convertedCoroutine(IEnumerable<Tuple<object?>> generator)
                {
                    int caseIndexLocal = caseIndex;
                    caseIndex = -1;
                    if (caseIndexLocal == 0)
                    {
                        test.Fail("async failure");
                        throw Core.Panic("panic");
                    }
                    else
                    {
                        return Core.Done<Tuple<object?>>();
                    }
                }
                return Core.AdaptGeneratorFn<Tuple<object?>>((Func<IEnumerable<Tuple<object?>>, IGeneratorResult<Tuple<object?>>>)convertedCoroutine);
            }
            global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn2);
            IReadOnlyList<int> ls = Listed.CreateReadOnlyList<int>(1);
            {
                int actual = Listed.Get(ls, 5);
                int expected = 1;
                test.Assert(actual == expected, () => string.Create(CultureInfo.InvariantCulture, $"expected ls[5] == ({expected}) not ({actual})"));
            }
        }
        catch (global::System.Exception e9)
        {
            failure9 = e9;
            throw;
        }
        finally
        {
            global::TemperLang.Core.Async.EndTest(failure9, test.SoftFailToHard);
        }
    }
}
