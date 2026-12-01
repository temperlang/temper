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
        IEnumerable<Tuple<object?>> fnSteps1()
        {
            NetRequest req = new NetRequest(url);
            req.Post("[]", "application/json");
            Task<INetResponse?> promise1 = req.Send();
            yield return global::TemperLang.Core.Async.AwakeUpon(promise1);
            INetResponse? resp = global::TemperLang.Core.Async.GetPromiseResult(promise1);
            if (resp == null)
            {
                console.Log("failed");
            }
            else if (resp.Status == 200)
            {
                string body;
                Task<string?> promise2 = resp.BodyContent;
                yield return global::TemperLang.Core.Async.AwakeUpon(promise2);
                string? subject = global::TemperLang.Core.Async.GetPromiseResult(promise2);
                body = subject == null ? "missing" : subject;
                console.Log("Thanks, server.  I got " + body + ".");
            }
            else
            {
                console.Log("HTTP status was not 200: " + resp.Status.ToString(CultureInfo.InvariantCulture) + "!");
            }
        }
        IGenerator<Tuple<object?>> fn()
        {
            return Core.AdaptGenerator<Tuple<object?>>(fnSteps1);
        }
        global::TemperLang.Core.Async.LaunchGeneratorAsync((Func<IEnumerable<Tuple<object?>>>)fn);
    }
}
