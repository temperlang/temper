using System;
using System.Collections.Generic;
using System.Globalization;
using TemperLang.Core;

namespace SealedTypes;

public static class SealedTypesGlobal
{
    public static string Show(IExpr e)
    {
        string shown;
        string @string;
        if (e is ILit)
        {
            @string = ((ILit)e).Text;
        }
        else
        {
            string value;
            if (e is Add)
            {
                value = "(" + Show(((Add)e).Left) + " + " + Show(((Add)e).Right) + ")";
            }
            else
            {
                Environment.FailFast("panic");
                throw new InvalidOperationException();
            }
            @string = value;
        }
        shown = @string;
        return shown;
    }

    public static string LitKind(ILit lit)
    {
        string kind;
        string @string;
        if (lit is Num)
        {
            @string = "num";
        }
        else
        {
            string value;
            if (lit is Str)
            {
                value = "str";
            }
            else
            {
                Environment.FailFast("panic");
                throw new InvalidOperationException();
            }
            @string = value;
        }
        kind = @string;
        return kind;
    }

    public static int Leaves<T>(ITree<T> tree)
    {
        int count = tree is Leaf<T> ? 1 : tree is Fork<T> ? Leaves(((Fork<T>)tree).Left) + Leaves(((Fork<T>)tree).Right) : 0;
        return count;
    }

    public static IReadOnlyList<IToken> Tokens()
    {
        return Listed.CreateReadOnlyList<IToken>(new Word("a"), new Space(), new Word("b"));
    }

    public static ColorEnum Colors()
    {
        return new ColorEnum(Listed.CreateReadOnlyList<IColor>(new Red(), new Blue()));
    }

    internal static string KindOf(IExpr e)
    {
        if (e is ILit)
        {
            return "lit";
        }
        else
        {
            return "other";
        }
    }

    static SealedTypesGlobal()
    {
        ILoggingConsole console = Support.Logging.LoggingConsoleFactory.CreateConsole("SealedTypes");
        Add sum = new Add(new Num(1), new Add(new Str("two"), new Num(3)));
        console.Log(Show(sum));
        console.Log(LitKind(new Num(4)) + " " + LitKind(new Str("x")));
        console.Log(KindOf(new Num(5)) + " " + KindOf(sum));
        Fork<int> tree = new Fork<int>(new Leaf<int>(1), new Fork<int>(new Pin(2), new Leaf<int>(3)));
        console.Log("leaves " + Leaves(tree).ToString(CultureInfo.InvariantCulture));
        string text = "";
        {
            IReadOnlyList<IToken> list = Tokens();
            int length = list.Count;
            int i = 0;
            while (i < length)
            {
                IToken t = Listed.Get(list, i);
                i = i + 1;
                text = text + t.Text;
            }
        }
        console.Log("tokens '" + text + "'");
        string names = "";
        {
            IReadOnlyList<IColor> list2 = Colors().Colors;
            int length2 = list2.Count;
            int i2 = 0;
            while (i2 < length2)
            {
                IColor c = Listed.Get(list2, i2);
                i2 = i2 + 1;
                names = names + " " + c.Name;
            }
        }
        console.Log("colors" + names);
    }
}
