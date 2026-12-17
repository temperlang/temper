using System;
using System.Collections.Generic;
using System.Globalization;
using System.Threading.Tasks;
using TemperLang.Core;
using TemperLang.Std.Net;

namespace Netresponse;

public static class NetresponseGlobal
{
    internal static readonly ILoggingConsole console;
    internal static readonly string url;

    static NetresponseGlobal()
    {
        console = Support.Logging.LoggingConsoleFactory.CreateConsole("Netresponse");
        url = "http://127.0.0.1:" + 28461.ToString(CultureInfo.InvariantCulture);
        IEnumerable<Tuple<object?>> fn()
        {
            int caseIndex = 0;
            NetRequest? req = null;
            INetResponse? resp = null;
            string body = "";
            string? subject = null;
            Task<INetResponse>? awaited = null;
            Task<string?>? awaited2 = null;
            IGeneratorResult<Tuple<object?>> convertedCoroutine(IEnumerable<Tuple<object?>> generator)
            {
                while (true)
                {
                    int caseIndexLocal = caseIndex;
                    caseIndex = -1;
                    switch (caseIndexLocal)
                    {
                        case 0:
                            req = new NetRequest(url);
                            req!.Post("[]", "application/json");
                            awaited = req!.Send();
                            caseIndex = 2;
                            global::TemperLang.Core.Async.AwakeUpon(awaited!, generator);
                            return new ValueResult<Tuple<object?>>(Core.Empty());
                        case 1:
                            console.Log("failed");
                            caseIndex = -1;
                            break;
                        case 2:
                            try
                            {
                                resp = global::TemperLang.Core.Async.GetPromiseResult(awaited!);
                                if (resp!.Status == 200)
                                {
                                    caseIndex = 3;
                                }
                                else
                                {
                                    caseIndex = 4;
                                }
                            }
                            catch (BrokenPromise)
                            {
                                caseIndex = 1;
                                continue;
                            }
                            break;
                        case 3:
                            awaited2 = resp!.BodyContent;
                            caseIndex = 5;
                            global::TemperLang.Core.Async.AwakeUpon(awaited2!, generator);
                            return new ValueResult<Tuple<object?>>(Core.Empty());
                        case 4:
                            {
                                console.Log("HTTP status was not 200: " + resp!.Status.ToString(CultureInfo.InvariantCulture) + "!");
                            }
                            caseIndex = -1;
                            break;
                        case 5:
                            try
                            {
                                subject = global::TemperLang.Core.Async.GetPromiseResult(awaited2!);
                                body = subject == null ? "missing" : subject!;
                                console.Log("Thanks, server.  I got " + body + ".");
                            }
                            catch (BrokenPromise)
                            {
                                caseIndex = 1;
                                continue;
                            }
                            caseIndex = -1;
                            break;
                        default:
                            return Core.Done<Tuple<object?>>();
                    }
                }
            }
            return Core.AdaptGeneratorFn<Tuple<object?>>((Func<IEnumerable<Tuple<object?>>, IGeneratorResult<Tuple<object?>>>)convertedCoroutine);
        }
        global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn);
    }
}
