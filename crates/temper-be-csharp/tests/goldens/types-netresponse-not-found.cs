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
        IEnumerable<Tuple<object?>> fnSteps1()
        {
            Task<INetResponse?> promise1 = new NetRequest(url).Send();
            yield return global::TemperLang.Core.Async.AwakeUpon(promise1);
            INetResponse? resp = global::TemperLang.Core.Async.GetPromiseResult(promise1);
            if (resp == null)
            {
                console.Log("no response");
            }
            else
            {
                console.Log("status " + resp.Status.ToString(CultureInfo.InvariantCulture));
                string body;
                Task<string?> promise2 = resp.BodyContent;
                yield return global::TemperLang.Core.Async.AwakeUpon(promise2);
                string? subject = global::TemperLang.Core.Async.GetPromiseResult(promise2);
                body = subject == null ? "missing" : subject;
                console.Log("body " + body);
            }
            Task<INetResponse?> promise3 = new NetRequest("http://127.0.0.1:1/").Send();
            yield return global::TemperLang.Core.Async.AwakeUpon(promise3);
            INetResponse? none = global::TemperLang.Core.Async.GetPromiseResult(promise3);
            console.Log(none == null ? "no response from port 1" : "port 1 answered");
        }
        IGenerator<Tuple<object?>> fn()
        {
            return Core.AdaptGenerator<Tuple<object?>>(fnSteps1);
        }
        global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn);
    }
}
