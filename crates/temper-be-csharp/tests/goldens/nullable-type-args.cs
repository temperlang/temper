using System.Collections.Generic;
using System.Globalization;
using TemperLang.Core;

namespace NullableTypeArgs;

public static class NullableTypeArgsGlobal
{
    internal static KeyValuePair<A, B?> HalfShown<A, B>(A a, B? b)
        where B : class, IShown
    {
        return new KeyValuePair<A, B?>(a, b);
    }

    internal static string ShownOr<T>(T? x)
        where T : class, IShown
    {
        if (x == null)
        {
            return "-";
        }
        else
        {
            return ((IShown)x).Shown;
        }
    }

    internal static T KnownShown<T>(T? x)
        where T : class, IShown
    {
        return Core.CastToNonNull<T>(x);
    }

    internal static IReadOnlyList<T?> WrapShown<T>(T? x = null)
        where T : class, IShown
    {
        return Listed.CreateReadOnlyList<T?>(x);
    }

    static NullableTypeArgsGlobal()
    {
        ILoggingConsole console = Support.Logging.LoggingConsoleFactory.CreateConsole("NullableTypeArgs");
        KeyValuePair<int, Tag?> halfTag = HalfShown(1, new Tag("t"));
        Shelf<Tag> shelf = new Shelf<Tag>(null);
        IReadOnlyList<Tag?> empty = shelf.All();
        shelf.Top = new Tag("u");
        IReadOnlyList<Tag?> full = shelf.All();
        console.Log(ShownOr(halfTag.Value) + " " + ShownOr(Listed.Get(empty, 0)) + " " + ShownOr(Listed.Get(full, 0)) + " " + full.Count.ToString(CultureInfo.InvariantCulture));
        Tag? tag = null;
        Tag missing;
        try
        {
            missing = KnownShown(tag);
        }
        catch
        {
            missing = new Tag("absent");
        }
        console.Log(KnownShown(new Tag("k")).Shown + " " + missing.Shown);
        KeyValuePair<int, Tag?> halfNull = HalfShown<int, Tag>(4, null);
        IReadOnlyList<Tag?> wrappedNull = WrapShown<Tag>(null);
        IReadOnlyList<Tag?> wrappedNone = WrapShown<Tag>();
        Tag lost;
        try
        {
            lost = KnownShown<Tag>(null);
        }
        catch
        {
            lost = new Tag("lost");
        }
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{halfNull.Key} {ShownOr(halfNull.Value)} {wrappedNull.Count} {ShownOr(Listed.Get(wrappedNone, 0))} {lost.Shown}"));
    }
}
