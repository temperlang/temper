package match;

import java.util.List;
import java.util.Map;
import java.util.function.BiConsumer;
import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.Console;
import temper.core.LateInit;
import temper.core.MissingKey;
import temper.core.Nullable;
import temper.std.regex.Capture;
import temper.std.regex.CodePart;
import temper.std.regex.CodePoints;
import temper.std.regex.CodeRange;
import temper.std.regex.CodeSet;
import temper.std.regex.Group;
import temper.std.regex.Match;
import temper.std.regex.Or;
import temper.std.regex.Regex;
import temper.std.regex.RegexCaptureException;
import temper.std.regex.RegexException;
import temper.std.regex.RegexGlobal;
import temper.std.regex.RegexNode;
import temper.std.regex.Repeat;
import temper.std.regex.Replacer;
import temper.std.regex.Sequence;

public final class MatchGlobal {
    private MatchGlobal() {}

    static final Console console;
    static final String text;
    static final String moreText;
    static final String abc;

    static void checkGroup(Group group) {
        String name = group.name;
        String value = group.value;
        int begin = group.begin;
        int end = group.end;
        String size = Integer.toString(Core.stringCountBetween(text, begin, end));
        String begin2 = Integer.toString(Core.stringCountBetween(text, 0, begin));
        console.log("match group '" + name + "': '" + value + "' at " + begin2 + " size " + size);
    }

    static String at(int index) {
        return Integer.toString(Core.stringCountBetween(abc, 0, index));
    }

    static void showSplit(Regex regex, String text) {
        List<String> parts = regex.split(text);
        console.log("split " + text + ": " + parts.size() + " [" + Core.listJoinObj(parts, "|", it -> it) + "]");
    }

    static void showCaptures(Regex regex, String text) {
        @Nullable Match subject = regex.find(text);
        Match m = subject == null ? Core.throwAssertionError("panic") : subject;
        class LineCell {
            @LateInit String value;
        }
        final LineCell line = new LineCell();
        line.value = "[" + m.full.value + "]";
        BiConsumer<String, Group> fn = (name, group) -> {
            int at = Core.stringCountBetween(text, 0, group.begin);
            line.value = line.value + " " + name + "=" + group.value + "@" + at;
        };
        Core.mappedForEach(m.groups, fn);
        console.log(line.value);
    }

    static {
        console = Core.getConsole(Logger.getLogger("match"));
        Regex regex;
        try {
            regex = new Sequence(List.<RegexNode>of(RegexGlobal.oneOrMore(new CodeSet(List.<CodePart>of(new CodePoints("ab")))), new CodePoints("c"))).compiled();
        } catch (RegexException failure) {
            throw new AssertionError("panic", failure);
        }
        Regex full;
        try {
            full = RegexGlobal.entire(regex.data).compiled();
        } catch (RegexException failure2) {
            throw new AssertionError("panic", failure2);
        }
        List<String> strings = List.<String>of("abc", "ac", "bbabac", "ab", "dc", "acc", "cbc");
        {
            int length = strings.size();
            int i = 0;
            while (i < length) {
                String string = Core.listGet(strings, i);
                i = i + 1;
                console.log("found " + string + ": " + regex.found(string));
                console.log("matches " + string + ": " + full.found(string));
            }
        }
        Regex catcher = new Regex(new Sequence(List.<RegexNode>of(new Repeat(new CodePoints("a"), 1, null, false), new Capture("intro", new Repeat(new CodePoints("b"), 1, null, false)), new CodePoints("c"), new Or(List.<RegexNode>of(new Capture("option1", new CodePoints("d")), new Capture("alphaOption2", new CodePoints("e")))))));
        text = "🌍aaabbceef";
        @Nullable Match subject = catcher.find(text);
        Match match = subject == null ? Core.throwAssertionError("panic") : subject;
        checkGroup(match.full);
        checkGroup(Core.mappedGet(match.groups, "intro"));
        checkGroup(Core.mappedGet(match.groups, "alphaOption2"));
        Regex thing = new Regex(new Repeat(new CodeSet(List.<CodePart>of(new CodeRange(97, 122)), false), 1, null, false));
        String multiText = "---abc---xyz---";
        @Nullable Match subject2 = thing.find(multiText);
        Match first = subject2 == null ? Core.throwAssertionError("panic") : subject2;
        @Nullable Match subject3 = thing.find(multiText, first.full.end);
        Match second = subject3 == null ? Core.throwAssertionError("panic") : subject3;
        console.log("Found both " + first.full.value + " and " + second.full.value + ".");
        moreText = "🌍aaabbcee🌎abcd🌏";
        Replacer fn = match2 -> {
            Map<String, Group> groups = match2.groups;
            String option1_2;
            try {
                option1_2 = Core.mappedGet(groups, "option1").value;
            } catch (MissingKey ignored) {
                option1_2 = "";
            }
            String alphaOption2;
            try {
                alphaOption2 = Core.mappedGet(groups, "alphaOption2").value;
            } catch (MissingKey ignored2) {
                alphaOption2 = "";
            }
            int begin2 = Core.stringCountBetween(moreText, 0, match2.full.begin);
            return "-" + option1_2 + alphaOption2 + begin2 + "-";
        };
        String replaced = catcher.replace(moreText, fn);
        console.log("replaced: " + replaced);
        String notReplaced = catcher.replace("nope", match2 -> "hi");
        console.log("not replaced: " + notReplaced);
        @Nullable Match subject6 = catcher.find("not here");
        @Nullable Group subject5 = subject6 == null ? null : subject6.full;
        @Nullable String subject4 = subject5 == null ? null : subject5.value;
        String noMatch = subject4 == null ? "sorry" : subject4;
        console.log("No match says " + noMatch);
        RegexNode or = new Regex(new Or(List.<RegexNode>of(new CodePoints("ab"), new CodePoints("bc")))).data;
        String option1 = "ab";
        String option2 = "bc";
        String optionNone = "cb";
        boolean t;
        try {
            t = or.found(option1);
        } catch (RegexException failure3) {
            throw new AssertionError("panic", failure3);
        }
        console.log("or option 1: " + t);
        boolean t2;
        try {
            t2 = or.found(option2);
        } catch (RegexException failure4) {
            throw new AssertionError("panic", failure4);
        }
        console.log("or option 2: " + t2);
        boolean t3;
        try {
            t3 = or.found(optionNone);
        } catch (RegexException failure5) {
            throw new AssertionError("panic", failure5);
        }
        console.log("or option none: " + t3);
        Regex begin = new Regex(new Sequence(List.<RegexNode>of(RegexGlobal.Begin, new CodePoints("a"))));
        String beginsWithATrue = "ab";
        String beginsWithAFalse = "bab";
        console.log("begin true: " + begin.found(beginsWithATrue));
        console.log("begin false: " + begin.found(beginsWithAFalse));
        Regex negatedBasic;
        try {
            negatedBasic = RegexGlobal.entire(new Regex(new Sequence(List.<RegexNode>of(new CodePoints("a"), new CodeSet(List.<CodePart>of(new CodeRange(97, 99)), true)))).data).compiled();
        } catch (RegexException failure6) {
            throw new AssertionError("panic", failure6);
        }
        String nbTrue = "a🌍";
        String nbFalse = "ac";
        console.log("negated basic true: " + negatedBasic.found(nbTrue));
        console.log("negated basic false: " + negatedBasic.found(nbFalse));
        String simplerLines = "It was the best of times.\nIt was the worst of times.";
        @Nullable Match subject9 = new Regex(new Repeat(new CodeSet(List.<CodePart>of(), true), 1, null, false)).find(simplerLines);
        @Nullable Group subject8 = subject9 == null ? null : subject9.full;
        @Nullable String subject7 = subject8 == null ? null : subject8.value;
        console.log(subject7 == null ? "-" : subject7);
        @Nullable Match subject12 = new Regex(new Repeat(new CodeSet(List.<CodePart>of(), false), 1, null, false)).find(simplerLines);
        @Nullable Group subject11 = subject12 == null ? null : subject12.full;
        @Nullable String subject10 = subject11 == null ? null : subject11.value;
        console.log(subject10 == null ? "-" : subject10);
        CodeSet anyCode = new CodeSet(List.<CodePart>of(), true);
        Regex oneCode;
        try {
            oneCode = RegexGlobal.entire(anyCode).compiled();
        } catch (RegexException failure7) {
            throw new AssertionError("panic", failure7);
        }
        Regex twoCodes;
        try {
            twoCodes = RegexGlobal.entire(new Repeat(anyCode, 2, 2)).compiled();
        } catch (RegexException failure8) {
            throw new AssertionError("panic", failure8);
        }
        Regex twoBasic;
        try {
            twoBasic = RegexGlobal.entire(new Repeat(new CodeSet(List.<CodePart>of(new CodeRange(0, 65535))), 2, 2)).compiled();
        } catch (RegexException failure9) {
            throw new AssertionError("panic", failure9);
        }
        console.log("any: " + new Regex(new Sequence(List.<RegexNode>of(RegexGlobal.Begin, new CodeSet(List.<CodePart>of(), true), RegexGlobal.End))).found("🌍") + " " + oneCode.found("🌍") + " " + twoCodes.found("🌍") + " " + twoCodes.found("a🌍"));
        console.log("halves: " + new Regex(new Sequence(List.<RegexNode>of(RegexGlobal.Begin, new Repeat(RegexGlobal.Dot, 2, 2, false), RegexGlobal.End))).found("🌍") + " " + twoBasic.found("🌍") + " " + twoBasic.found("ab"));
        Regex notLow;
        try {
            notLow = RegexGlobal.oneOrMore(new CodeSet(List.<CodePart>of(new CodeRange(0, 47)), true)).compiled();
        } catch (RegexException failure10) {
            throw new AssertionError("panic", failure10);
        }
        @Nullable Match subject15 = notLow.find("-/a🌍-");
        @Nullable Group subject14 = subject15 == null ? null : subject15.full;
        @Nullable String subject13 = subject14 == null ? null : subject14.value;
        console.log("not low: " + (subject13 == null ? "-" : subject13));
        @Nullable Match subject18 = new Regex(new Repeat(new CodeSet(List.<CodePart>of(new CodePoints("\t"), new CodePoints("\n"), new CodePoints(" "), new CodePoints(">")), true), 1, null, false)).find("ab>c");
        @Nullable Group subject17 = subject18 == null ? null : subject18.full;
        @Nullable String subject16 = subject17 == null ? null : subject17.value;
        console.log("not space or >: " + (subject16 == null ? "-" : subject16));
        RegexNode idStart = new Regex(new CodeSet(List.<CodePart>of(new CodeRange(97, 122), new CodeRange(65, 90), new CodePoints("_")), false)).data;
        Or idContinue = new Or(List.<RegexNode>of(idStart, new Regex(new CodeSet(List.<CodePart>of(new CodeRange(48, 57)), false)).data));
        Regex word;
        try {
            word = new Sequence(List.<RegexNode>of(RegexGlobal.WordBoundary, idStart, new Repeat(idContinue, 0, null), RegexGlobal.WordBoundary)).compiled();
        } catch (RegexException failure11) {
            throw new AssertionError("panic", failure11);
        }
        String expected = "def_456";
        @Nullable Match subject21 = word.find("123_abc " + expected + " ghi_789");
        @Nullable Group subject20 = subject21 == null ? null : subject21.full;
        @Nullable String subject19 = subject20 == null ? null : subject20.value;
        String found = subject19 == null ? "-" : subject19;
        console.log("Found id: " + found);
        String stringToEscape = "$(*^";
        Regex regexWithInterpolatedString = new Regex(new Sequence(List.<RegexNode>of(RegexGlobal.Dot, new Repeat(new CodePoints(stringToEscape), 1, null, false), RegexGlobal.Dot)));
        String stringToEscapeAndMore = "a" + stringToEscape + stringToEscape + "b";
        @Nullable Match subject22 = regexWithInterpolatedString.find(stringToEscapeAndMore);
        Match escapedMatch = subject22 == null ? Core.throwAssertionError("panic") : subject22;
        console.log(escapedMatch.full.value);
        @Nullable Match subject23 = new Regex(new Sequence(List.<RegexNode>of(RegexGlobal.Dot, new Capture("full", RegexGlobal.Dot)))).find("ab");
        Match ownFullMatch = subject23 == null ? Core.throwAssertionError("panic") : subject23;
        String ownFull = Core.mappedGet(ownFullMatch.groups, "full").value;
        console.log("Own full: " + ownFull + " vs " + ownFullMatch.full.value);
        String comboLines = "It was the best\nof times.\r\n\rIt was the worst of times.";
        {
            List<String> list = new Regex(new Or(List.<RegexNode>of(new CodePoints("\n"), new Sequence(List.<RegexNode>of(new CodePoints("\r"), new Repeat(new CodePoints("\n"), 0, 1, false)))))).split(comboLines);
            int length2 = list.size();
            int i2 = 0;
            while (i2 < length2) {
                String line = Core.listGet(list, i2);
                i2 = i2 + 1;
                console.log(line + ";");
            }
        }
        abc = "abcbc";
        int afterA = Core.stringNext(abc, 0);
        @Nullable Match subject26 = new Regex(new Sequence(List.<RegexNode>of(RegexGlobal.Begin, new CodePoints("b")))).find(abc, afterA);
        @Nullable Group subject25 = subject26 == null ? null : subject26.full;
        @Nullable String subject24 = subject25 == null ? null : subject25.value;
        String caret = subject24 == null ? "-" : subject24;
        @Nullable Match subject29 = new Regex(new Sequence(List.<RegexNode>of(RegexGlobal.WordBoundary, new CodePoints("b")))).find(abc, afterA);
        @Nullable Group subject28 = subject29 == null ? null : subject29.full;
        @Nullable String subject27 = subject28 == null ? null : subject28.value;
        String edge = subject27 == null ? "-" : subject27;
        @Nullable Match subject30 = new Regex(new Sequence(List.<RegexNode>of(new CodePoints("b"), new Capture("c", new CodePoints("c"))))).find(abc, Core.stringNext(abc, afterA));
        Match later = subject30 == null ? Core.throwAssertionError("panic") : subject30;
        Group laterC = Core.mappedGet(later.groups, "c");
        console.log("from 1: ^b " + caret + ", \\bb " + edge);
        console.log("from 2: full at " + at(later.full.begin) + ", c at " + at(laterC.begin));
        Regex topBasic;
        try {
            topBasic = new CodeSet(List.<CodePart>of(new CodeRange(65520, 65535))).compiled();
        } catch (RegexException failure12) {
            throw new AssertionError("panic", failure12);
        }
        boolean ffff;
        try {
            ffff = new CodePoints("￿").found("￿");
        } catch (RegexException failure13) {
            throw new AssertionError("panic", failure13);
        }
        console.log("U+FFFF: " + topBasic.found("x￿") + " " + ffff);
        @Nullable Match subject31 = new Regex(new Sequence(List.<RegexNode>of(new Capture("a", new CodePoints("x")), new Repeat(new Capture("b", new CodePoints("y")), 0, 1, false), new Capture("c", new CodePoints("z"))))).find("xz");
        Match named = subject31 == null ? Core.throwAssertionError("panic") : subject31;
        console.log("groups: " + Core.listJoinObj(List.copyOf(named.groups.keySet()), ",", it -> it));
        showSplit(new Regex(new Capture("d", new CodeSet(List.<CodePart>of(new CodeRange(48, 57)), false))), "a1b2c");
        showSplit(new Regex(new Or(List.<RegexNode>of(new Capture("x", new CodePoints("-")), new CodePoints(",")))), "a-b,c");
        showSplit(new Regex(new Repeat(new CodePoints("x"), 0, null, false)), "axb");
        showSplit(new Regex(new CodePoints(",")), ",a,b,");
        showSplit(new Regex(new CodePoints(",")), "");
        showSplit(new Regex(new Repeat(new CodePoints("x"), 0, null, false)), "");
        console.log("replaced: [" + new Regex(new CodePoints("a")).replace("ab", m -> "") + "]");
        String dotText = "a\rb\u2028c\u0085d🌍";
        List<String> dots = new Regex(new Repeat(RegexGlobal.Dot, 1, null, false)).split(dotText);
        String t4 = "dot: " + dots.size() + " " + new Regex(new Sequence(List.<RegexNode>of(RegexGlobal.Begin, RegexGlobal.Dot, RegexGlobal.End))).found("🌍") + " " + new Regex(new Sequence(List.<RegexNode>of(RegexGlobal.Begin, RegexGlobal.Dot, RegexGlobal.End))).found("\u0085") + " ";
        @Nullable Match subject34 = new Regex(RegexGlobal.Dot).find("🌍");
        @Nullable Group subject33 = subject34 == null ? null : subject34.full;
        @Nullable String subject32 = subject33 == null ? null : subject33.value;
        console.log(t4 + (subject32 == null ? "-" : subject32));
        console.log("end: " + new Regex(new Sequence(List.<RegexNode>of(new CodePoints("a"), RegexGlobal.End))).found("a\n") + " " + new Regex(new Sequence(List.<RegexNode>of(new CodePoints("a"), RegexGlobal.End))).found("a"));
        console.log("digit: " + new Regex(RegexGlobal.Digit).found("٣") + " " + new Regex(new CodeSet(List.<CodePart>of(RegexGlobal.Digit), false)).found("٣"));
        console.log("word: " + new Regex(RegexGlobal.Word).found("é") + " " + new Regex(new CodeSet(List.<CodePart>of(RegexGlobal.Word), true)).found("é"));
        console.log("boundary: " + new Regex(new Sequence(List.<RegexNode>of(new CodePoints("a"), RegexGlobal.WordBoundary))).found("aπ") + " " + new Regex(new Sequence(List.<RegexNode>of(RegexGlobal.WordBoundary, new CodePoints("π")))).found("π"));
        String spaces = "\t\n\u000b\f\r     \u2028\u2029  　\ufeff";
        console.log("space: " + new Regex(new Sequence(List.<RegexNode>of(RegexGlobal.Begin, new Repeat(RegexGlobal.Space, 1, null, false), RegexGlobal.End))).found(spaces) + " " + new Regex(new Sequence(List.<RegexNode>of(RegexGlobal.Begin, new Repeat(new CodeSet(List.<CodePart>of(RegexGlobal.Space), false), 1, null, false), RegexGlobal.End))).found(spaces) + " " + new Regex(new CodeSet(List.<CodePart>of(RegexGlobal.Space), true)).found(" "));
        String t5 = "not space: " + new Regex(RegexGlobal.Space).found("\u000e\u0085᠎\u200b") + " ";
        @Nullable Match subject37 = new Regex(new Repeat(new CodeSet(List.<CodePart>of(RegexGlobal.Space), true), 1, null, false)).find(" x　");
        @Nullable Group subject36 = subject37 == null ? null : subject37.full;
        @Nullable String subject35 = subject36 == null ? null : subject36.value;
        console.log(t5 + (subject35 == null ? "-" : subject35));
        showCaptures(new Regex(new Repeat(new Capture("a", new Repeat(new CodePoints("a"), 1, null, false)), 0, null, false)), "aab");
        showCaptures(new Regex(new Repeat(new Repeat(new CodePoints("a"), 0, 1, false), 0, null, false)), "aab");
        showCaptures(new Regex(new Repeat(new Capture("a", new CodePoints("ab")), 1, null, false)), "ababx");
        showCaptures(new Regex(new Repeat(new Sequence(List.<RegexNode>of(new Capture("a", new CodePoints("a")), new Capture("b", new CodePoints("b")))), 1, null, false)), "abab");
        showCaptures(new Regex(new Repeat(new Capture("a", new CodePoints("a")), 0, 1, false)), "b");
        showCaptures(new Regex(new Repeat(new Capture("a", new CodePoints("a")), 0, 1, false)), "a");
        showCaptures(new Regex(new Repeat(new Sequence(List.<RegexNode>of(new Capture("key", new Repeat(new CodeSet(List.<CodePart>of(new CodeRange(97, 122)), false), 1, null, false)), new CodePoints("="), new Capture("value", new Repeat(new CodeSet(List.<CodePart>of(new CodeRange(48, 57)), false), 1, null, false)), new CodePoints(";"))), 0, null, false)), "x=1;yy=22;");
        showCaptures(new Regex(new Repeat(new Sequence(List.<RegexNode>of(new Repeat(new Capture("a", new CodePoints("a")), 1, null, false), new CodePoints("c"))), 1, null, false)), "aacac");
        showCaptures(new Regex(new Repeat(new Capture("outer", new Sequence(List.<RegexNode>of(new Repeat(new Capture("inner", new CodeSet(List.<CodePart>of(new CodeRange(48, 57)), false)), 1, null, false), new CodePoints(",")))), 1, null, false)), "1,23,");
        showSplit(new Regex(new Repeat(new Sequence(List.<RegexNode>of(new CodePoints("-"), new Capture("d", new CodeSet(List.<CodePart>of(new CodeRange(48, 57)), false)))), 1, null, false)), "a-1-2b-3c");
        CodePoints a = new CodePoints("a");
        CodePoints b = new CodePoints("b");
        List<Repeat> rejected = List.<Repeat>of(new Repeat(new Capture("a", RegexGlobal.optional(a)), 0, null), RegexGlobal.oneOrMore(new Capture("a", new Or(List.<RegexNode>of(a, RegexGlobal.optional(b))))), RegexGlobal.oneOrMore(new Or(List.<RegexNode>of(new Capture("a", a), b))), RegexGlobal.oneOrMore(new Capture("a", new Or(List.<RegexNode>of(a, new Capture("b", b))))), RegexGlobal.oneOrMore(new Sequence(List.<RegexNode>of(new CodePoints("x"), RegexGlobal.optional(new Capture("a", a))))));
        {
            int length3 = rejected.size();
            int i3 = 0;
            while (i3 < length3) {
                Repeat node = Core.listGet(rejected, i3);
                i3 = i3 + 1;
                String problem;
                try {
                    node.compiled();
                    problem = "compiled";
                } catch (RegexException e) {
                    problem = e instanceof RegexCaptureException ? ((RegexCaptureException) e).problem : "other";
                }
                console.log("rejected: " + problem);
            }
        }
    }
}
