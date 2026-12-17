using System.Collections.Generic;
using System.Globalization;
using TemperLang.Core;

namespace NullableTypeArgs;

public static class NullableTypeArgsGlobal
{
    internal static KeyValuePair<A, Optional<B>> HalfShown<A, B>(A a, B? b)
        where B : class, IShown
    {
        return new KeyValuePair<A, Optional<B>>(a, Optional.Of<B>(b));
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

    internal static IReadOnlyList<Optional<T>> WrapShown<T>(T? x = null)
        where T : class, IShown
    {
        return Listed.CreateReadOnlyList<Optional<T>>(Optional.Of<T>(x));
    }

    static NullableTypeArgsGlobal()
    {
        ILoggingConsole console = Support.Logging.LoggingConsoleFactory.CreateConsole("NullableTypeArgs");
        KeyValuePair<int, Optional<Tag>> halfTag = HalfShown(1, new Tag("t"));
        Shelf<Tag> shelf = new Shelf<Tag>(null);
        IReadOnlyList<Optional<Tag>> empty = shelf.All();
        shelf.Top = new Tag("u");
        IReadOnlyList<Optional<Tag>> full = shelf.All();
        console.Log(ShownOr(Optional.OrNull<Tag>(halfTag.Value)) + " " + ShownOr(Optional.OrNull<Tag>(Listed.Get(empty, 0))) + " " + ShownOr(Optional.OrNull<Tag>(Listed.Get(full, 0))) + " " + full.Count.ToString(CultureInfo.InvariantCulture));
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
        KeyValuePair<int, Optional<Tag>> halfNull = HalfShown<int, Tag>(4, null);
        IReadOnlyList<Optional<Tag>> wrappedNull = WrapShown<Tag>(null);
        IReadOnlyList<Optional<Tag>> wrappedNone = WrapShown<Tag>();
        Tag lost;
        try
        {
            lost = KnownShown<Tag>(null);
        }
        catch
        {
            lost = new Tag("lost");
        }
        console.Log(string.Create(CultureInfo.InvariantCulture, $"{halfNull.Key} {ShownOr(Optional.OrNull<Tag>(halfNull.Value))} {wrappedNull.Count} {ShownOr(Optional.OrNull<Tag>(Listed.Get(wrappedNone, 0)))} {lost.Shown}"));
    }
}
