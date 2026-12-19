using System;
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

    internal static void ShowCaptures(Regex regex, string text)
    {
        global::TemperLang.Std.Regex.Match m;
        global::TemperLang.Std.Regex.Match? subject = regex.Find(text);
        global::TemperLang.Std.Regex.Match match;
        if (subject == null)
        {
            throw Core.Panic("panic");
        }
        else
        {
            match = subject;
        }
        m = match;
        string line = "[" + m.Full.Value + "]";
        void fn(string name, Group group)
        {
            int at = StringUtil.CountBetween(text, 0, group.Begin);
            line = line + " " + name + "=" + group.Value + "@" + at.ToString(CultureInfo.InvariantCulture);
        }
        Mapped.ForEach(m.Groups, (Action<string, Group>)fn);
        console.Log(line);
    }

    static MatchGlobal()
    {
        console = Support.Logging.LoggingConsoleFactory.CreateConsole("Match");
        Regex regex;
        try
        {
            regex = ((IRegexNode)new Sequence(Listed.CreateReadOnlyList<IRegexNode>(RegexGlobal.OneOrMore(new CodeSet(Listed.CreateReadOnlyList<ICodePart>(new CodePoints("ab")))), new CodePoints("c")))).Compiled();
        }
        catch (RegexException failure)
        {
            throw Core.Panic("panic", failure);
        }
        Regex full;
        try
        {
            full = RegexGlobal.Entire(regex.Data).Compiled();
        }
        catch (RegexException failure2)
        {
            throw Core.Panic("panic", failure2);
        }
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
        Regex catcher = new Regex(new Sequence(Listed.CreateReadOnlyList<IRegexNode>(new Repeat(new CodePoints("a"), 1, null, false), new Capture("intro", new Repeat(new CodePoints("b"), 1, null, false)), new CodePoints("c"), new Or(Listed.CreateReadOnlyList<IRegexNode>(new Capture("option1", new CodePoints("d")), new Capture("alphaOption2", new CodePoints("e")))))));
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
        Regex thing = new Regex(new Repeat(new CodeSet(Listed.CreateReadOnlyList<ICodePart>(new CodeRange(97, 122)), false), 1, null, false));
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
        IRegexNode or = new Regex(new Or(Listed.CreateReadOnlyList<IRegexNode>(new CodePoints("ab"), new CodePoints("bc")))).Data;
        string option1 = "ab";
        string option2 = "bc";
        string optionNone = "cb";
        bool t1;
        try
        {
            t1 = or.Found(option1);
        }
        catch (RegexException failure3)
        {
            throw Core.Panic("panic", failure3);
        }
        console.Log("or option 1: " + (t1 ? "true" : "false"));
        bool t2;
        try
        {
            t2 = or.Found(option2);
        }
        catch (RegexException failure4)
        {
            throw Core.Panic("panic", failure4);
        }
        console.Log("or option 2: " + (t2 ? "true" : "false"));
        bool t3;
        try
        {
            t3 = or.Found(optionNone);
        }
        catch (RegexException failure5)
        {
            throw Core.Panic("panic", failure5);
        }
        console.Log("or option none: " + (t3 ? "true" : "false"));
        Regex begin = new Regex(new Sequence(Listed.CreateReadOnlyList<IRegexNode>(RegexGlobal.Begin, new CodePoints("a"))));
        string beginsWithATrue = "ab";
        string beginsWithAFalse = "bab";
        console.Log("begin true: " + (begin.Found(beginsWithATrue) ? "true" : "false"));
        console.Log("begin false: " + (begin.Found(beginsWithAFalse) ? "true" : "false"));
        Regex negatedBasic;
        try
        {
            negatedBasic = RegexGlobal.Entire(new Regex(new Sequence(Listed.CreateReadOnlyList<IRegexNode>(new CodePoints("a"), new CodeSet(Listed.CreateReadOnlyList<ICodePart>(new CodeRange(97, 99)), true)))).Data).Compiled();
        }
        catch (RegexException failure6)
        {
            throw Core.Panic("panic", failure6);
        }
        string nbTrue = "a🌍";
        string nbFalse = "ac";
        console.Log("negated basic true: " + (negatedBasic.Found(nbTrue) ? "true" : "false"));
        console.Log("negated basic false: " + (negatedBasic.Found(nbFalse) ? "true" : "false"));
        string simplerLines = "It was the best of times.\nIt was the worst of times.";
        string? subject7;
        Group? subject8;
        global::TemperLang.Std.Regex.Match? subject9 = new Regex(new Repeat(new CodeSet(Listed.CreateReadOnlyList<ICodePart>(), true), 1, null, false)).Find(simplerLines);
        subject8 = subject9 == null ? null : subject9.Full;
        subject7 = subject8 == null ? null : subject8.Value;
        console.Log(subject7 == null ? "-" : subject7);
        string? subject10;
        Group? subject11;
        global::TemperLang.Std.Regex.Match? subject12 = new Regex(new Repeat(new CodeSet(Listed.CreateReadOnlyList<ICodePart>(), false), 1, null, false)).Find(simplerLines);
        subject11 = subject12 == null ? null : subject12.Full;
        subject10 = subject11 == null ? null : subject11.Value;
        console.Log(subject10 == null ? "-" : subject10);
        CodeSet anyCode = new CodeSet(Listed.CreateReadOnlyList<ICodePart>(), true);
        Regex oneCode;
        try
        {
            oneCode = RegexGlobal.Entire(anyCode).Compiled();
        }
        catch (RegexException failure7)
        {
            throw Core.Panic("panic", failure7);
        }
        Regex twoCodes;
        try
        {
            twoCodes = RegexGlobal.Entire(new Repeat(anyCode, 2, 2)).Compiled();
        }
        catch (RegexException failure8)
        {
            throw Core.Panic("panic", failure8);
        }
        Regex twoBasic;
        try
        {
            twoBasic = RegexGlobal.Entire(new Repeat(new CodeSet(Listed.CreateReadOnlyList<ICodePart>(new CodeRange(0, 65535))), 2, 2)).Compiled();
        }
        catch (RegexException failure9)
        {
            throw Core.Panic("panic", failure9);
        }
        console.Log("any: " + (new Regex(new Sequence(Listed.CreateReadOnlyList<IRegexNode>(RegexGlobal.Begin, new CodeSet(Listed.CreateReadOnlyList<ICodePart>(), true), RegexGlobal.End))).Found("🌍") ? "true" : "false") + " " + (oneCode.Found("🌍") ? "true" : "false") + " " + (twoCodes.Found("🌍") ? "true" : "false") + " " + (twoCodes.Found("a🌍") ? "true" : "false"));
        console.Log("halves: " + (new Regex(new Sequence(Listed.CreateReadOnlyList<IRegexNode>(RegexGlobal.Begin, new Repeat(RegexGlobal.Dot, 2, 2, false), RegexGlobal.End))).Found("🌍") ? "true" : "false") + " " + (twoBasic.Found("🌍") ? "true" : "false") + " " + (twoBasic.Found("ab") ? "true" : "false"));
        Regex notLow;
        try
        {
            notLow = ((IRegexNode)RegexGlobal.OneOrMore(new CodeSet(Listed.CreateReadOnlyList<ICodePart>(new CodeRange(0, 47)), true))).Compiled();
        }
        catch (RegexException failure10)
        {
            throw Core.Panic("panic", failure10);
        }
        string? subject13;
        Group? subject14;
        global::TemperLang.Std.Regex.Match? subject15 = notLow.Find("-/a🌍-");
        subject14 = subject15 == null ? null : subject15.Full;
        subject13 = subject14 == null ? null : subject14.Value;
        console.Log("not low: " + (subject13 == null ? "-" : subject13));
        string? subject16;
        Group? subject17;
        global::TemperLang.Std.Regex.Match? subject18 = new Regex(new Repeat(new CodeSet(Listed.CreateReadOnlyList<ICodePart>(new CodePoints("\t"), new CodePoints("\n"), new CodePoints(" "), new CodePoints(">")), true), 1, null, false)).Find("ab>c");
        subject17 = subject18 == null ? null : subject18.Full;
        subject16 = subject17 == null ? null : subject17.Value;
        console.Log("not space or >: " + (subject16 == null ? "-" : subject16));
        IRegexNode idStart = new Regex(new CodeSet(Listed.CreateReadOnlyList<ICodePart>(new CodeRange(97, 122), new CodeRange(65, 90), new CodePoints("_")), false)).Data;
        Or idContinue = new Or(Listed.CreateReadOnlyList<IRegexNode>(idStart, new Regex(new CodeSet(Listed.CreateReadOnlyList<ICodePart>(new CodeRange(48, 57)), false)).Data));
        Regex word;
        try
        {
            word = ((IRegexNode)new Sequence(Listed.CreateReadOnlyList<IRegexNode>(RegexGlobal.WordBoundary, idStart, new Repeat(idContinue, 0, null), RegexGlobal.WordBoundary))).Compiled();
        }
        catch (RegexException failure11)
        {
            throw Core.Panic("panic", failure11);
        }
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
        Regex regexWithInterpolatedString = new Regex(new Sequence(Listed.CreateReadOnlyList<IRegexNode>(RegexGlobal.Dot, new Repeat(new CodePoints(stringToEscape), 1, null, false), RegexGlobal.Dot)));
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
        global::TemperLang.Std.Regex.Match? subject23 = new Regex(new Sequence(Listed.CreateReadOnlyList<IRegexNode>(RegexGlobal.Dot, new Capture("full", RegexGlobal.Dot)))).Find("ab");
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
            IReadOnlyList<string> list = new Regex(new Or(Listed.CreateReadOnlyList<IRegexNode>(new CodePoints("\n"), new Sequence(Listed.CreateReadOnlyList<IRegexNode>(new CodePoints("\r"), new Repeat(new CodePoints("\n"), 0, 1, false)))))).Split(comboLines);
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
        global::TemperLang.Std.Regex.Match? subject26 = new Regex(new Sequence(Listed.CreateReadOnlyList<IRegexNode>(RegexGlobal.Begin, new CodePoints("b")))).Find(abc, afterA);
        subject25 = subject26 == null ? null : subject26.Full;
        subject24 = subject25 == null ? null : subject25.Value;
        caret = subject24 == null ? "-" : subject24;
        string edge;
        string? subject27;
        Group? subject28;
        global::TemperLang.Std.Regex.Match? subject29 = new Regex(new Sequence(Listed.CreateReadOnlyList<IRegexNode>(RegexGlobal.WordBoundary, new CodePoints("b")))).Find(abc, afterA);
        subject28 = subject29 == null ? null : subject29.Full;
        subject27 = subject28 == null ? null : subject28.Value;
        edge = subject27 == null ? "-" : subject27;
        global::TemperLang.Std.Regex.Match later;
        global::TemperLang.Std.Regex.Match? subject30 = new Regex(new Sequence(Listed.CreateReadOnlyList<IRegexNode>(new CodePoints("b"), new Capture("c", new CodePoints("c"))))).Find(abc, StringUtil.Next(abc, afterA));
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
        Regex topBasic;
        try
        {
            topBasic = ((IRegexNode)new CodeSet(Listed.CreateReadOnlyList<ICodePart>(new CodeRange(65520, 65535)))).Compiled();
        }
        catch (RegexException failure12)
        {
            throw Core.Panic("panic", failure12);
        }
        bool ffff;
        try
        {
            ffff = ((IRegexNode)new CodePoints("\uFFFF")).Found("\uFFFF");
        }
        catch (RegexException failure13)
        {
            throw Core.Panic("panic", failure13);
        }
        console.Log("U+FFFF: " + (topBasic.Found("x\uFFFF") ? "true" : "false") + " " + (ffff ? "true" : "false"));
        global::TemperLang.Std.Regex.Match named;
        global::TemperLang.Std.Regex.Match? subject31 = new Regex(new Sequence(Listed.CreateReadOnlyList<IRegexNode>(new Capture("a", new CodePoints("x")), new Repeat(new Capture("b", new CodePoints("y")), 0, 1, false), new Capture("c", new CodePoints("z"))))).Find("xz");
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
        ShowSplit(new Regex(new Capture("d", new CodeSet(Listed.CreateReadOnlyList<ICodePart>(new CodeRange(48, 57)), false))), "a1b2c");
        ShowSplit(new Regex(new Or(Listed.CreateReadOnlyList<IRegexNode>(new Capture("x", new CodePoints("-")), new CodePoints(",")))), "a-b,c");
        ShowSplit(new Regex(new Repeat(new CodePoints("x"), 0, null, false)), "axb");
        ShowSplit(new Regex(new CodePoints(",")), ",a,b,");
        ShowSplit(new Regex(new CodePoints(",")), "");
        ShowSplit(new Regex(new Repeat(new CodePoints("x"), 0, null, false)), "");
        console.Log("replaced: [" + new Regex(new CodePoints("a")).Replace("ab", (global::TemperLang.Std.Regex.Match m) => "") + "]");
        string dotText = "a\rb\u2028c\u0085d🌍";
        IReadOnlyList<string> dots = new Regex(new Repeat(RegexGlobal.Dot, 1, null, false)).Split(dotText);
        string @string2 = "dot: " + dots.Count.ToString(CultureInfo.InvariantCulture) + " " + (new Regex(new Sequence(Listed.CreateReadOnlyList<IRegexNode>(RegexGlobal.Begin, RegexGlobal.Dot, RegexGlobal.End))).Found("🌍") ? "true" : "false") + " " + (new Regex(new Sequence(Listed.CreateReadOnlyList<IRegexNode>(RegexGlobal.Begin, RegexGlobal.Dot, RegexGlobal.End))).Found("\u0085") ? "true" : "false") + " ";
        string? subject32;
        Group? subject33;
        global::TemperLang.Std.Regex.Match? subject34 = new Regex(RegexGlobal.Dot).Find("🌍");
        subject33 = subject34 == null ? null : subject34.Full;
        subject32 = subject33 == null ? null : subject33.Value;
        console.Log(@string2 + (subject32 == null ? "-" : subject32));
        console.Log("end: " + (new Regex(new Sequence(Listed.CreateReadOnlyList<IRegexNode>(new CodePoints("a"), RegexGlobal.End))).Found("a\n") ? "true" : "false") + " " + (new Regex(new Sequence(Listed.CreateReadOnlyList<IRegexNode>(new CodePoints("a"), RegexGlobal.End))).Found("a") ? "true" : "false"));
        console.Log("digit: " + (new Regex(RegexGlobal.Digit).Found("٣") ? "true" : "false") + " " + (new Regex(new CodeSet(Listed.CreateReadOnlyList<ICodePart>(RegexGlobal.Digit), false)).Found("٣") ? "true" : "false"));
        console.Log("word: " + (new Regex(RegexGlobal.Word).Found("é") ? "true" : "false") + " " + (new Regex(new CodeSet(Listed.CreateReadOnlyList<ICodePart>(RegexGlobal.Word), true)).Found("é") ? "true" : "false"));
        console.Log("boundary: " + (new Regex(new Sequence(Listed.CreateReadOnlyList<IRegexNode>(new CodePoints("a"), RegexGlobal.WordBoundary))).Found("aπ") ? "true" : "false") + " " + (new Regex(new Sequence(Listed.CreateReadOnlyList<IRegexNode>(RegexGlobal.WordBoundary, new CodePoints("π")))).Found("π") ? "true" : "false"));
        string spaces = "\t\n\u000B\u000C\r     \u2028\u2029  　\uFEFF";
        console.Log("space: " + (new Regex(new Sequence(Listed.CreateReadOnlyList<IRegexNode>(RegexGlobal.Begin, new Repeat(RegexGlobal.Space, 1, null, false), RegexGlobal.End))).Found(spaces) ? "true" : "false") + " " + (new Regex(new Sequence(Listed.CreateReadOnlyList<IRegexNode>(RegexGlobal.Begin, new Repeat(new CodeSet(Listed.CreateReadOnlyList<ICodePart>(RegexGlobal.Space), false), 1, null, false), RegexGlobal.End))).Found(spaces) ? "true" : "false") + " " + (new Regex(new CodeSet(Listed.CreateReadOnlyList<ICodePart>(RegexGlobal.Space), true)).Found(" ") ? "true" : "false"));
        string @string3 = "not space: " + (new Regex(RegexGlobal.Space).Found("\u000E\u0085᠎\u200B") ? "true" : "false") + " ";
        string? subject35;
        Group? subject36;
        global::TemperLang.Std.Regex.Match? subject37 = new Regex(new Repeat(new CodeSet(Listed.CreateReadOnlyList<ICodePart>(RegexGlobal.Space), true), 1, null, false)).Find(" x　");
        subject36 = subject37 == null ? null : subject37.Full;
        subject35 = subject36 == null ? null : subject36.Value;
        console.Log(@string3 + (subject35 == null ? "-" : subject35));
        ShowCaptures(new Regex(new Repeat(new Capture("a", new Repeat(new CodePoints("a"), 1, null, false)), 0, null, false)), "aab");
        ShowCaptures(new Regex(new Repeat(new Repeat(new CodePoints("a"), 0, 1, false), 0, null, false)), "aab");
        ShowCaptures(new Regex(new Repeat(new Capture("a", new CodePoints("ab")), 1, null, false)), "ababx");
        ShowCaptures(new Regex(new Repeat(new Sequence(Listed.CreateReadOnlyList<IRegexNode>(new Capture("a", new CodePoints("a")), new Capture("b", new CodePoints("b")))), 1, null, false)), "abab");
        ShowCaptures(new Regex(new Repeat(new Capture("a", new CodePoints("a")), 0, 1, false)), "b");
        ShowCaptures(new Regex(new Repeat(new Capture("a", new CodePoints("a")), 0, 1, false)), "a");
        ShowCaptures(new Regex(new Repeat(new Sequence(Listed.CreateReadOnlyList<IRegexNode>(new Capture("key", new Repeat(new CodeSet(Listed.CreateReadOnlyList<ICodePart>(new CodeRange(97, 122)), false), 1, null, false)), new CodePoints("="), new Capture("value", new Repeat(new CodeSet(Listed.CreateReadOnlyList<ICodePart>(new CodeRange(48, 57)), false), 1, null, false)), new CodePoints(";"))), 0, null, false)), "x=1;yy=22;");
        ShowCaptures(new Regex(new Repeat(new Sequence(Listed.CreateReadOnlyList<IRegexNode>(new Repeat(new Capture("a", new CodePoints("a")), 1, null, false), new CodePoints("c"))), 1, null, false)), "aacac");
        ShowCaptures(new Regex(new Repeat(new Capture("outer", new Sequence(Listed.CreateReadOnlyList<IRegexNode>(new Repeat(new Capture("inner", new CodeSet(Listed.CreateReadOnlyList<ICodePart>(new CodeRange(48, 57)), false)), 1, null, false), new CodePoints(",")))), 1, null, false)), "1,23,");
        ShowSplit(new Regex(new Repeat(new Sequence(Listed.CreateReadOnlyList<IRegexNode>(new CodePoints("-"), new Capture("d", new CodeSet(Listed.CreateReadOnlyList<ICodePart>(new CodeRange(48, 57)), false)))), 1, null, false)), "a-1-2b-3c");
        CodePoints a = new CodePoints("a");
        CodePoints b = new CodePoints("b");
        IReadOnlyList<Repeat> rejected = Listed.CreateReadOnlyList<Repeat>(new Repeat(new Capture("a", RegexGlobal.Optional(a)), 0, null), RegexGlobal.OneOrMore(new Capture("a", new Or(Listed.CreateReadOnlyList<IRegexNode>(a, RegexGlobal.Optional(b))))), RegexGlobal.OneOrMore(new Or(Listed.CreateReadOnlyList<IRegexNode>(new Capture("a", a), b))), RegexGlobal.OneOrMore(new Capture("a", new Or(Listed.CreateReadOnlyList<IRegexNode>(a, new Capture("b", b))))), RegexGlobal.OneOrMore(new Sequence(Listed.CreateReadOnlyList<IRegexNode>(new CodePoints("x"), RegexGlobal.Optional(new Capture("a", a))))));
        {
            int length3 = rejected.Count;
            int i3 = 0;
            while (i3 < length3)
            {
                Repeat node = Listed.Get(rejected, i3);
                i3 = i3 + 1;
                string problem;
                try
                {
                    ((IRegexNode)node).Compiled();
                    problem = "compiled";
                }
                catch (RegexException e)
                {
                    problem = e is RegexCaptureException ? ((RegexCaptureException)e).Problem : "other";
                }
                console.Log("rejected: " + problem);
            }
        }
    }
}
