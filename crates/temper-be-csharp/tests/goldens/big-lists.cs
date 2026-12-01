using System.Collections.Generic;
using System.Globalization;
using System.Linq;
using TemperLang.Core;

namespace BigLists;

public static class BigListsGlobal
{
    static BigListsGlobal()
    {
        ILoggingConsole console = Support.Logging.LoggingConsoleFactory.CreateConsole("BigLists");
        int n = 200000;
        IList<int> source = new List<int>();
        {
            int i = 0;
            while (i < n)
            {
                source.Add(i);
                i = i + 1;
            }
        }
        IReadOnlyList<int> values = Listed.ToReadOnlyList(source);
        IList<int> b = new List<int>();
        Listed.AddAll(b, values);
        Listed.AddAll(b, values, 0);
        Listed.Add(b, -1, n);
        Listed.AddAll(b, values, n);
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{b.Count} {Listed.Get(b, 0)} {Listed.Get(b, n - 1)} {Listed.Get(b, n)} {Listed.Get(b, 2 * n)} {Listed.Get(b, 2 * n + 1)} {Listed.Get(b, 3 * n)}"));
        IList<int> twice = new List<int>();
        Listed.AddAll(twice, values);
        Listed.AddAll(twice, Listed.AsReadOnly(twice), 1);
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{twice.Count} {Listed.Get(twice, 0)} {Listed.Get(twice, 1)} {Listed.Get(twice, n)} {Listed.Get(twice, n + 1)}"));
        IList<int> s = new List<int>();
        s.Add(7);
        s.Add(8);
        IReadOnlyList<int> removed = Listed.Splice(s, 1, 0, values);
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{s.Count} {removed.Count} {Listed.Get(s, 0)} {Listed.Get(s, 1)} {Listed.Get(s, n)} {Listed.Get(s, n + 1)}"));
        IList<int> c = new List<int>();
        c.Add(7);
        c.Add(8);
        Listed.Splice(c, -1, 0, values);
        Listed.Splice(c, 10 * n, 0, values);
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{c.Count} {Listed.Get(c, 0)} {Listed.Get(c, n - 1)} {Listed.Get(c, n)} {Listed.Get(c, n + 1)} {Listed.Get(c, n + 2)} {Listed.Get(c, 2 * n + 1)}"));
        IList<int> own = new List<int>();
        Listed.AddAll(own, values);
        IReadOnlyList<int> gone = Listed.Splice(own, 0, 1, Listed.AsReadOnly(own));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{own.Count} {gone.Count} {Listed.Get(own, 0)} {Listed.Get(own, n - 1)} {Listed.Get(own, n)} {Listed.Get(own, 2 * n - 2)}"));
        IReadOnlyList<int> kept = Listed.ToReadOnlyList(Enumerable.Where(values, (int x) => x != 5));
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{kept.Count} {Listed.Get(kept, 4)} {Listed.Get(kept, 5)} {Listed.Get(kept, n - 2)}"));
        IList<int> codes = new List<int>();
        {
            int i2 = 0;
            while (i2 < n)
            {
                codes.Add(97 + Core.Mod(i2, 3));
                i2 = i2 + 1;
            }
        }
        string text;
        try
        {
            text = Core.StringFromCodePoints(Listed.ToReadOnlyList(codes));
        }
        catch (InvalidCodePoint)
        {
            text = "";
        }
        int four = StringUtil.Next(text, StringUtil.Next(text, StringUtil.Next(text, StringUtil.Next(text, 0))));
        console.Log(StringUtil.CountBetween(text, 0, text.Length).ToString(CultureInfo.InvariantCulture) + " " + StringUtil.Slice(text, 0, four));
    }
}
