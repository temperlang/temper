using System;
using System.Collections.Generic;
using System.Globalization;
using System.Threading.Tasks;
using TemperLang.Core;
using TemperLang.Std.Net;

namespace NetresponseNotFound;

public static class NetresponseNotFoundGlobal
{
    internal static readonly ILoggingConsole console;
    internal static readonly string url;

    static NetresponseNotFoundGlobal()
    {
        console = Support.Logging.LoggingConsoleFactory.CreateConsole("NetresponseNotFound");
        url = "http://127.0.0.1:" + 28461.ToString(CultureInfo.InvariantCulture) + "/missing";
        IEnumerable<Tuple<object?>> fn()
        {
            int caseIndex = 0;
            INetResponse? resp = null;
            string body = "";
            string? subject = null;
            Task<INetResponse>? awaited = null;
            Task<string?>? awaited2 = null;
            BrokenPromise? e = null;
            Task<INetResponse>? awaited3 = null;
            IGeneratorResult<Tuple<object?>> convertedCoroutine(IEnumerable<Tuple<object?>> generator)
            {
                while (true)
                {
                    int caseIndexLocal = caseIndex;
                    caseIndex = -1;
                    if (caseIndexLocal == 0)
                    {
                        awaited = new NetRequest(url).Send();
                        caseIndex = 3;
                        global::TemperLang.Core.Async.AwakeUpon(awaited!, generator);
                        return new ValueResult<Tuple<object?>>(Core.Empty());
                    }
                    else if (caseIndexLocal == 1)
                    {
                        console.Log("broken promise");
                        caseIndex = 2;
                    }
                    else if (caseIndexLocal == 2)
                    {
                        awaited3 = new NetRequest("http://127.0.0.1:1/").Send();
                        caseIndex = 6;
                        global::TemperLang.Core.Async.AwakeUpon(awaited3!, generator);
                        return new ValueResult<Tuple<object?>>(Core.Empty());
                    }
                    else if (caseIndexLocal == 3)
                    {
                        try
                        {
                            resp = global::TemperLang.Core.Async.GetPromiseResult(awaited!);
                            console.Log("status " + resp!.Status.ToString(CultureInfo.InvariantCulture));
                            awaited2 = resp!.BodyContent;
                        }
                        catch (BrokenPromise)
                        {
                            caseIndex = 1;
                            continue;
                        }
                        caseIndex = 4;
                        global::TemperLang.Core.Async.AwakeUpon(awaited2!, generator);
                        return new ValueResult<Tuple<object?>>(Core.Empty());
                    }
                    else if (caseIndexLocal == 4)
                    {
                        try
                        {
                            subject = global::TemperLang.Core.Async.GetPromiseResult(awaited2!);
                            body = subject == null ? "missing" : subject!;
                            console.Log("body " + body);
                        }
                        catch (BrokenPromise)
                        {
                            caseIndex = 1;
                            continue;
                        }
                        caseIndex = 2;
                    }
                    else if (caseIndexLocal == 5)
                    {
                        console.Log("no response from port 1: " + e!.Message);
                        caseIndex = -1;
                    }
                    else if (caseIndexLocal == 6)
                    {
                        try
                        {
                            global::TemperLang.Core.Async.GetPromiseResult(awaited3!);
                            console.Log("port 1 answered");
                        }
                        catch (BrokenPromise failure)
                        {
                            e = failure;
                            caseIndex = 5;
                            continue;
                        }
                        caseIndex = -1;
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
}
