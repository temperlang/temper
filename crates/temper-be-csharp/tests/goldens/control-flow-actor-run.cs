using System;
using System.Collections.Generic;
using System.Globalization;
using TemperLang.Core;

namespace ActorRun;

public static class ActorRunGlobal
{
    internal static readonly ILoggingConsole console;

    /// <param name="body"><c>IEnumerable&lt;Tuple&lt;object?&gt;&gt; Supplier&lt;IEnumerable&lt;Tuple&lt;object?&gt;&gt;&gt;()</c></param>
    internal static void F(Func<IEnumerable<Tuple<object?>>> body)
    {
        IEnumerable<Tuple<object?>> generator = body();
        console.Log("f0");
        Core.GeneratorNext(generator);
        console.Log("f1");
        Core.GeneratorNext(generator);
        console.Log("f2");
        Core.GeneratorNext(generator);
        console.Log("f3");
    }

    static ActorRunGlobal()
    {
        console = Support.Logging.LoggingConsoleFactory.CreateConsole("ActorRun");
        IEnumerable<Tuple<object?>> fn()
        {
            int caseIndex = 0;
            int i = 0;
            IGeneratorResult<Tuple<object?>> convertedCoroutine(IEnumerable<Tuple<object?>> generator)
            {
                while (true)
                {
                    int caseIndexLocal = caseIndex;
                    caseIndex = -1;
                    switch (caseIndexLocal)
                    {
                        case 0:
                            i = 0;
                            caseIndex = 1;
                            break;
                        case 1:
                            console.Log("generated " + i.ToString(CultureInfo.InvariantCulture));
                            i = i + 1;
                            caseIndex = 1;
                            return new ValueResult<Tuple<object?>>(Core.Empty());
                        default:
                            return Core.Done<Tuple<object?>>();
                    }
                }
            }
            return Core.AdaptGeneratorFn<Tuple<object?>>((Func<IEnumerable<Tuple<object?>>, IGeneratorResult<Tuple<object?>>>)convertedCoroutine);
        }
        F(fn);
    }
}
