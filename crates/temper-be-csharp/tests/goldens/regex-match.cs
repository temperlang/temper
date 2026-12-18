using System.Collections.Generic;
using System.Globalization;
using TemperLang.Core;
using TemperLang.Std.Regex;

namespace Match;

public static class MatchGlobal
{
    internal static readonly ILoggingConsole console;
    internal static readonly string text;
    internal static readonly string moreText;
    internal static readonly string abc;

    internal static void CheckGroup(Group group)
    {
        string name = group.Name;
        string value = group.Value;
        int begin = group.Begin;
        int end = group.End;
        string size = StringUtil.CountBetween(text, begin, end).ToString(CultureInfo.InvariantCulture);
        string begin2 = StringUtil.CountBetween(text, 0, begin).ToString(CultureInfo.InvariantCulture);
        console.Log("match group '" + name + "': '" + value + "' at " + begin2 + " size " + size);
    }

    internal static string At(int index)
    {
        return StringUtil.CountBetween(abc, 0, index).ToString(CultureInfo.InvariantCulture);
    }

    internal static void ShowSplit(Regex regex, string text)
    {
        IReadOnlyList<string> parts = regex.Split(text);
        console.Log("split " + text + ": " + parts.Count.ToString(CultureInfo.InvariantCulture) + " [" + Listed.Join(parts, "|", (string it) => it) + "]");
    }

    static MatchGlobal()
    {
        console = Support.Logging.LoggingConsoleFactory.CreateConsole("Match");
        Regex regex = ((IRegexNode)new Sequence(Listed.CreateReadOnlyList<IRegexNode>(RegexGlobal.OneOrMore(new CodeSet(Listed.CreateReadOnlyList<ICodePart>(new CodePoints("ab")))), new CodePoints("c")))).Compiled();
        Regex full = RegexGlobal.Entire(regex.Data).Compiled();
        IReadOnlyList<string> strings = Listed.CreateReadOnlyList<string>("abc", "ac", "bbabac", "ab", "dc", "acc", "cbc");
        {
            int length = strings.Count;
            int i = 0;
            while (i < length)
            {
                string @string = Listed.Get(strings, i);
                i = i + 1;
                console.Log("found " + @string + ": " + (regex.Found(@string) ? "true" : "false"));
                console.Log("matches " + @string + ": " + (full.Found(@string) ? "true" : "false"));
            }
        }
        Regex catcher = ((IRegexNode)new Sequence(Listed.CreateReadOnlyList<IRegexNode>(new Repeat(new CodePoints("a"), 1, null, false), new Capture("intro", new Repeat(new CodePoints("b"), 1, null, false)), new CodePoints("c"), new Repeat(new Or(Listed.CreateReadOnlyList<IRegexNode>(new Capture("option1", new CodePoints("d")), new Capture("alphaOption2", new CodePoints("e")))), 1, null, false)))).Compiled();
        text = "🌍aaabbceef";
        global::TemperLang.Std.Regex.Match match;
        global::TemperLang.Std.Regex.Match? subject = catcher.Find(text);
        global::TemperLang.Std.Regex.Match value;
        if (subject == null)
        {
            throw Core.Panic("panic");
        }
        else
        {
            value = subject;
        }
        match = value;
        CheckGroup(match.Full);
        CheckGroup(Mapped.Get(match.Groups, "intro"));
        CheckGroup(Mapped.Get(match.Groups, "alphaOption2"));
        Regex thing = ((IRegexNode)new Repeat(new CodeSet(Listed.CreateReadOnlyList<ICodePart>(new CodeRange(97, 122)), false), 1, null, false)).Compiled();
        string multiText = "---abc---xyz---";
        global::TemperLang.Std.Regex.Match first;
        global::TemperLang.Std.Regex.Match? subject2 = thing.Find(multiText);
        global::TemperLang.Std.Regex.Match match2;
        if (subject2 == null)
        {
            throw Core.Panic("panic");
        }
        else
        {
            match2 = subject2;
        }
        first = match2;
        global::TemperLang.Std.Regex.Match second;
        global::TemperLang.Std.Regex.Match? subject3 = thing.Find(multiText, first.Full.End);
        global::TemperLang.Std.Regex.Match match3;
        if (subject3 == null)
        {
            throw Core.Panic("panic");
        }
        else
        {
            match3 = subject3;
        }
        second = match3;
        console.Log("Found both " + first.Full.Value + " and " + second.Full.Value + ".");
        moreText = "🌍aaabbcee🌎abcd🌏";
        string fn(global::TemperLang.Std.Regex.Match match)
        {
            IReadOnlyDictionary<string, Group> groups = match.Groups;
            string option1;
            try
            {
                option1 = Mapped.Get(groups, "option1").Value;
            }
            catch (MissingKey)
            {
                option1 = "";
            }
            string alphaOption2;
            try
            {
                alphaOption2 = Mapped.Get(groups, "alphaOption2").Value;
            }
            catch (MissingKey)
            {
                alphaOption2 = "";
            }
            int begin = StringUtil.CountBetween(moreText, 0, match.Full.Begin);
            return "-" + option1 + alphaOption2 + begin.ToString(CultureInfo.InvariantCulture) + "-";
        }
        string replaced = catcher.Replace(moreText, fn);
        console.Log("replaced: " + replaced);
        string notReplaced = catcher.Replace("nope", (global::TemperLang.Std.Regex.Match match) => "hi");
        console.Log("not replaced: " + notReplaced);
        string noMatch;
        string? subject4;
        Group? subject5;
        global::TemperLang.Std.Regex.Match? subject6 = catcher.Find("not here");
        subject5 = subject6 == null ? null : subject6.Full;
        subject4 = subject5 == null ? null : subject5.Value;
        noMatch = subject4 == null ? "sorry" : subject4;
        console.Log("No match says " + noMatch);
        IRegexNode or = ((IRegexNode)new Or(Listed.CreateReadOnlyList<IRegexNode>(new CodePoints("ab"), new CodePoints("bc")))).Compiled().Data;
        string option1 = "ab";
        string option2 = "bc";
        string optionNone = "cb";
        console.Log("or option 1: " + (or.Found(option1) ? "true" : "false"));
        console.Log("or option 2: " + (or.Found(option2) ? "true" : "false"));
        console.Log("or option none: " + (or.Found(optionNone) ? "true" : "false"));
        Regex begin = ((IRegexNode)new Sequence(Listed.CreateReadOnlyList<IRegexNode>(RegexGlobal.Begin, new CodePoints("a")))).Compiled();
        string beginsWithATrue = "ab";
        string beginsWithAFalse = "bab";
        console.Log("begin true: " + (begin.Found(beginsWithATrue) ? "true" : "false"));
        console.Log("begin false: " + (begin.Found(beginsWithAFalse) ? "true" : "false"));
        Regex negatedBasic = RegexGlobal.Entire(((IRegexNode)new Sequence(Listed.CreateReadOnlyList<IRegexNode>(new CodePoints("a"), new CodeSet(Listed.CreateReadOnlyList<ICodePart>(new CodeRange(97, 99)), true)))).Compiled().Data).Compiled();
        string nbTrue = "a🌍";
        string nbFalse = "ac";
        console.Log("negated basic true: " + (negatedBasic.Found(nbTrue) ? "true" : "false"));
        console.Log("negated basic false: " + (negatedBasic.Found(nbFalse) ? "true" : "false"));
        string simplerLines = "It was the best of times.\nIt was the worst of times.";
        string? subject7;
        Group? subject8;
        global::TemperLang.Std.Regex.Match? subject9 = ((IRegexNode)new Repeat(new CodeSet(Listed.CreateReadOnlyList<ICodePart>(), true), 1, null, false)).Compiled().Find(simplerLines);
        subject8 = subject9 == null ? null : subject9.Full;
        subject7 = subject8 == null ? null : subject8.Value;
        console.Log(subject7 == null ? "-" : subject7);
        string? subject10;
        Group? subject11;
        global::TemperLang.Std.Regex.Match? subject12 = ((IRegexNode)new Repeat(new CodeSet(Listed.CreateReadOnlyList<ICodePart>(), false), 1, null, false)).Compiled().Find(simplerLines);
        subject11 = subject12 == null ? null : subject12.Full;
        subject10 = subject11 == null ? null : subject11.Value;
        console.Log(subject10 == null ? "-" : subject10);
        Regex notLow = ((IRegexNode)RegexGlobal.OneOrMore(new CodeSet(Listed.CreateReadOnlyList<ICodePart>(new CodeRange(0, 47)), true))).Compiled();
        string? subject13;
        Group? subject14;
        global::TemperLang.Std.Regex.Match? subject15 = notLow.Find("-/a🌍-");
        subject14 = subject15 == null ? null : subject15.Full;
        subject13 = subject14 == null ? null : subject14.Value;
        console.Log("not low: " + (subject13 == null ? "-" : subject13));
        string? subject16;
        Group? subject17;
        global::TemperLang.Std.Regex.Match? subject18 = ((IRegexNode)new Repeat(new CodeSet(Listed.CreateReadOnlyList<ICodePart>(new CodePoints("\t"), new CodePoints("\n"), new CodePoints(" "), new CodePoints(">")), true), 1, null, false)).Compiled().Find("ab>c");
        subject17 = subject18 == null ? null : subject18.Full;
        subject16 = subject17 == null ? null : subject17.Value;
        console.Log("not space or >: " + (subject16 == null ? "-" : subject16));
        IRegexNode idStart = ((IRegexNode)new CodeSet(Listed.CreateReadOnlyList<ICodePart>(new CodeRange(97, 122), new CodeRange(65, 90), new CodePoints("_")), false)).Compiled().Data;
        Or idContinue = new Or(Listed.CreateReadOnlyList<IRegexNode>(idStart, ((IRegexNode)new CodeSet(Listed.CreateReadOnlyList<ICodePart>(new CodeRange(48, 57)), false)).Compiled().Data));
        Regex word = ((IRegexNode)new Sequence(Listed.CreateReadOnlyList<IRegexNode>(RegexGlobal.WordBoundary, idStart, new Repeat(idContinue, 0, null), RegexGlobal.WordBoundary))).Compiled();
        string expected = "def_456";
        string found;
        string? subject19;
        Group? subject20;
        global::TemperLang.Std.Regex.Match? subject21 = word.Find("123_abc " + expected + " ghi_789");
        subject20 = subject21 == null ? null : subject21.Full;
        subject19 = subject20 == null ? null : subject20.Value;
        found = subject19 == null ? "-" : subject19;
        console.Log("Found id: " + found);
        string stringToEscape = "$(*^";
        Regex regexWithInterpolatedString = ((IRegexNode)new Sequence(Listed.CreateReadOnlyList<IRegexNode>(RegexGlobal.Dot, new Repeat(new CodePoints(stringToEscape), 1, null, false), RegexGlobal.Dot))).Compiled();
        string stringToEscapeAndMore = "a" + stringToEscape + stringToEscape + "b";
        global::TemperLang.Std.Regex.Match escapedMatch;
        global::TemperLang.Std.Regex.Match? subject22 = regexWithInterpolatedString.Find(stringToEscapeAndMore);
        global::TemperLang.Std.Regex.Match match4;
        if (subject22 == null)
        {
            throw Core.Panic("panic");
        }
        else
        {
            match4 = subject22;
        }
        escapedMatch = match4;
        console.Log(escapedMatch.Full.Value);
        global::TemperLang.Std.Regex.Match ownFullMatch;
        global::TemperLang.Std.Regex.Match? subject23 = ((IRegexNode)new Sequence(Listed.CreateReadOnlyList<IRegexNode>(RegexGlobal.Dot, new Capture("full", RegexGlobal.Dot)))).Compiled().Find("ab");
        global::TemperLang.Std.Regex.Match match5;
        if (subject23 == null)
        {
            throw Core.Panic("panic");
        }
        else
        {
            match5 = subject23;
        }
        ownFullMatch = match5;
        string ownFull = Mapped.Get(ownFullMatch.Groups, "full").Value;
        console.Log("Own full: " + ownFull + " vs " + ownFullMatch.Full.Value);
        string comboLines = "It was the best\nof times.\r\n\rIt was the worst of times.";
        {
            IReadOnlyList<string> list = ((IRegexNode)new Or(Listed.CreateReadOnlyList<IRegexNode>(new CodePoints("\n"), new Sequence(Listed.CreateReadOnlyList<IRegexNode>(new CodePoints("\r"), new Repeat(new CodePoints("\n"), 0, 1, false)))))).Compiled().Split(comboLines);
            int length2 = list.Count;
            int i2 = 0;
            while (i2 < length2)
            {
                string line = Listed.Get(list, i2);
                i2 = i2 + 1;
                console.Log(line + ";");
            }
        }
        abc = "abcbc";
        int afterA = StringUtil.Next(abc, 0);
        string caret;
        string? subject24;
        Group? subject25;
        global::TemperLang.Std.Regex.Match? subject26 = ((IRegexNode)new Sequence(Listed.CreateReadOnlyList<IRegexNode>(RegexGlobal.Begin, new CodePoints("b")))).Compiled().Find(abc, afterA);
        subject25 = subject26 == null ? null : subject26.Full;
        subject24 = subject25 == null ? null : subject25.Value;
        caret = subject24 == null ? "-" : subject24;
        string edge;
        string? subject27;
        Group? subject28;
        global::TemperLang.Std.Regex.Match? subject29 = ((IRegexNode)new Sequence(Listed.CreateReadOnlyList<IRegexNode>(RegexGlobal.WordBoundary, new CodePoints("b")))).Compiled().Find(abc, afterA);
        subject28 = subject29 == null ? null : subject29.Full;
        subject27 = subject28 == null ? null : subject28.Value;
        edge = subject27 == null ? "-" : subject27;
        global::TemperLang.Std.Regex.Match later;
        global::TemperLang.Std.Regex.Match? subject30 = ((IRegexNode)new Sequence(Listed.CreateReadOnlyList<IRegexNode>(new CodePoints("b"), new Capture("c", new CodePoints("c"))))).Compiled().Find(abc, StringUtil.Next(abc, afterA));
        global::TemperLang.Std.Regex.Match match6;
        if (subject30 == null)
        {
            throw Core.Panic("panic");
        }
        else
        {
            match6 = subject30;
        }
        later = match6;
        Group laterC = Mapped.Get(later.Groups, "c");
        console.Log("from 1: ^b " + caret + ", \\bb " + edge);
        console.Log("from 2: full at " + At(later.Full.Begin) + ", c at " + At(laterC.Begin));
        Regex topBasic = ((IRegexNode)new CodeSet(Listed.CreateReadOnlyList<ICodePart>(new CodeRange(65520, 65535)))).Compiled();
        console.Log("U+FFFF: " + (topBasic.Found("x\uFFFF") ? "true" : "false") + " " + (((IRegexNode)new CodePoints("\uFFFF")).Found("\uFFFF") ? "true" : "false"));
        global::TemperLang.Std.Regex.Match named;
        global::TemperLang.Std.Regex.Match? subject31 = ((IRegexNode)new Sequence(Listed.CreateReadOnlyList<IRegexNode>(new Capture("a", new CodePoints("x")), new Repeat(new Capture("b", new CodePoints("y")), 0, 1, false), new Capture("c", new CodePoints("z"))))).Compiled().Find("xz");
        global::TemperLang.Std.Regex.Match match7;
        if (subject31 == null)
        {
            throw Core.Panic("panic");
        }
        else
        {
            match7 = subject31;
        }
        named = match7;
        console.Log("groups: " + Listed.Join(Mapped.Keys(named.Groups), ",", (string it) => it));
        ShowSplit(((IRegexNode)new Capture("d", new CodeSet(Listed.CreateReadOnlyList<ICodePart>(new CodeRange(48, 57)), false))).Compiled(), "a1b2c");
        ShowSplit(((IRegexNode)new Or(Listed.CreateReadOnlyList<IRegexNode>(new Capture("x", new CodePoints("-")), new CodePoints(",")))).Compiled(), "a-b,c");
        ShowSplit(((IRegexNode)new Repeat(new CodePoints("x"), 0, null, false)).Compiled(), "axb");
        ShowSplit(((IRegexNode)new CodePoints(",")).Compiled(), ",a,b,");
        ShowSplit(((IRegexNode)new CodePoints(",")).Compiled(), "");
        ShowSplit(((IRegexNode)new Repeat(new CodePoints("x"), 0, null, false)).Compiled(), "");
        console.Log("replaced: [" + ((IRegexNode)new CodePoints("a")).Compiled().Replace("ab", (global::TemperLang.Std.Regex.Match m) => "") + "]");
        string dotText = "a\rb\u2028c\u0085d🌍";
        IReadOnlyList<string> dots = ((IRegexNode)new Repeat(RegexGlobal.Dot, 1, null, false)).Compiled().Split(dotText);
        string @string2 = "dot: " + dots.Count.ToString(CultureInfo.InvariantCulture) + " " + (((IRegexNode)new Sequence(Listed.CreateReadOnlyList<IRegexNode>(RegexGlobal.Begin, RegexGlobal.Dot, RegexGlobal.End))).Compiled().Found("🌍") ? "true" : "false") + " " + (((IRegexNode)new Sequence(Listed.CreateReadOnlyList<IRegexNode>(RegexGlobal.Begin, RegexGlobal.Dot, RegexGlobal.End))).Compiled().Found("\u0085") ? "true" : "false") + " ";
        string? subject32;
        Group? subject33;
        global::TemperLang.Std.Regex.Match? subject34 = ((IRegexNode)RegexGlobal.Dot).Compiled().Find("🌍");
        subject33 = subject34 == null ? null : subject34.Full;
        subject32 = subject33 == null ? null : subject33.Value;
        console.Log(@string2 + (subject32 == null ? "-" : subject32));
        console.Log("end: " + (((IRegexNode)new Sequence(Listed.CreateReadOnlyList<IRegexNode>(new CodePoints("a"), RegexGlobal.End))).Compiled().Found("a\n") ? "true" : "false") + " " + (((IRegexNode)new Sequence(Listed.CreateReadOnlyList<IRegexNode>(new CodePoints("a"), RegexGlobal.End))).Compiled().Found("a") ? "true" : "false"));
        console.Log("digit: " + (((IRegexNode)RegexGlobal.Digit).Compiled().Found("٣") ? "true" : "false") + " " + (((IRegexNode)new CodeSet(Listed.CreateReadOnlyList<ICodePart>(RegexGlobal.Digit), false)).Compiled().Found("٣") ? "true" : "false"));
        console.Log("word: " + (((IRegexNode)RegexGlobal.Word).Compiled().Found("é") ? "true" : "false") + " " + (((IRegexNode)new CodeSet(Listed.CreateReadOnlyList<ICodePart>(RegexGlobal.Word), true)).Compiled().Found("é") ? "true" : "false"));
        console.Log("boundary: " + (((IRegexNode)new Sequence(Listed.CreateReadOnlyList<IRegexNode>(new CodePoints("a"), RegexGlobal.WordBoundary))).Compiled().Found("aπ") ? "true" : "false") + " " + (((IRegexNode)new Sequence(Listed.CreateReadOnlyList<IRegexNode>(RegexGlobal.WordBoundary, new CodePoints("π")))).Compiled().Found("π") ? "true" : "false"));
        string spaces = "\t\n\u000B\u000C\r     \u2028\u2029  　\uFEFF";
        console.Log("space: " + (((IRegexNode)new Sequence(Listed.CreateReadOnlyList<IRegexNode>(RegexGlobal.Begin, new Repeat(RegexGlobal.Space, 1, null, false), RegexGlobal.End))).Compiled().Found(spaces) ? "true" : "false") + " " + (((IRegexNode)new Sequence(Listed.CreateReadOnlyList<IRegexNode>(RegexGlobal.Begin, new Repeat(new CodeSet(Listed.CreateReadOnlyList<ICodePart>(RegexGlobal.Space), false), 1, null, false), RegexGlobal.End))).Compiled().Found(spaces) ? "true" : "false") + " " + (((IRegexNode)new CodeSet(Listed.CreateReadOnlyList<ICodePart>(RegexGlobal.Space), true)).Compiled().Found(" ") ? "true" : "false"));
        string @string3 = "not space: " + (((IRegexNode)RegexGlobal.Space).Compiled().Found("\u000E\u0085᠎\u200B") ? "true" : "false") + " ";
        string? subject35;
        Group? subject36;
        global::TemperLang.Std.Regex.Match? subject37 = ((IRegexNode)new Repeat(new CodeSet(Listed.CreateReadOnlyList<ICodePart>(RegexGlobal.Space), true), 1, null, false)).Compiled().Find(" x　");
        subject36 = subject37 == null ? null : subject37.Full;
        subject35 = subject36 == null ? null : subject36.Value;
        console.Log(@string3 + (subject35 == null ? "-" : subject35));
        global::TemperLang.Std.Regex.Match repeated;
        global::TemperLang.Std.Regex.Match? subject38 = ((IRegexNode)new Repeat(new Or(Listed.CreateReadOnlyList<IRegexNode>(new Capture("a", new CodePoints("a")), new CodePoints("b"))), 1, null, false)).Compiled().Find("ab");
        global::TemperLang.Std.Regex.Match match8;
        if (subject38 == null)
        {
            throw Core.Panic("panic");
        }
        else
        {
            match8 = subject38;
        }
        repeated = match8;
        console.Log("repeated: " + Mapped.GetOrDefault(repeated.Groups, "a", repeated.Full).Value);
    }
}
