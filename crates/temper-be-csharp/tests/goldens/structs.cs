using System;
using System.Collections.Generic;
using System.Globalization;
using TemperLang.Core;

namespace Structs;

public static class StructsGlobal
{
    internal static KeyValuePair<string, int>? PairIf(bool present)
    {
        if (present)
        {
            return new KeyValuePair<string, int>("k", 1);
        }
        else
        {
            return null;
        }
    }

    internal static DateTime? DateIf(bool present)
    {
        if (present)
        {
            DateTime t1;
            try
            {
                t1 = new DateTime(2024, 2, 29);
            }
            catch
            {
                Environment.FailFast("panic");
                throw new InvalidOperationException();
            }
            return t1;
        }
        else
        {
            return null;
        }
    }

    static StructsGlobal()
    {
        ILoggingConsole console = Support.Logging.LoggingConsoleFactory.CreateConsole("Structs");
        KeyValuePair<string, int>? p = PairIf(true);
        DateTime? d = DateIf(true);
        if (p != null && d != null)
        {
            console.Log(p.Value.Key + " " + p.Value.Value.ToString(CultureInfo.InvariantCulture) + " " + d.Value.ToString("yyyy-MM-dd", CultureInfo.InvariantCulture));
        }
        KeyValuePair<string, int>? subject = PairIf(false);
        console.Log((subject == null ? new KeyValuePair<string, int>("none", 0) : subject.Value).Key);
    }
}
