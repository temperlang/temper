package trailing_quest;

import java.util.ArrayList;
import java.util.List;
import java.util.function.Function;
import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.Console;
import temper.core.Nullable;

public final class TrailingQuestGlobal {
    private TrailingQuestGlobal() {}

    static @Nullable Integer parse(String s) {
        return Core.stringToInt(s);
    }

    static @Nullable Integer sum(String a, String b) {
        int t;
        @Nullable Integer subject = parse(a);
        if (subject == null) {
            return null;
        } else {
            t = subject;
        }
        int t3 = t;
        int t2;
        @Nullable Integer subject2 = parse(b);
        if (subject2 == null) {
            return null;
        } else {
            t2 = subject2;
        }
        return t3 + t2;
    }

    static @Nullable String innerLabel(@Nullable Box box) {
        String t;
        @Nullable Box subject2 = box == null ? null : box.inner;
        @Nullable String subject = subject2 == null ? null : subject2.label;
        if (subject == null) {
            return null;
        } else {
            t = subject;
        }
        return "[" + t + "]";
    }

    static @Nullable List<Integer> firstDigits(List<String> texts) {
        List<Integer> out = new ArrayList<>();
        {
            int length = texts.size();
            int i = 0;
            while (i < length) {
                String text = Core.listGet(texts, i);
                i = i + 1;
                int t;
                @Nullable Integer subject = parse(text);
                if (subject == null) {
                    return null;
                } else {
                    t = subject;
                }
                out.add(t);
            }
        }
        return List.copyOf(out);
    }

    static String applied(String s, Function<@Nullable Integer, @Nullable Integer> f) {
        @Nullable Integer subject = f.apply(parse(s));
        return Integer.toString(subject == null ? -1 : subject);
    }

    static String show(@Nullable Integer x) {
        return Integer.toString(x == null ? -1 : x);
    }

    static @Nullable Integer double_(@Nullable Integer x) {
        int t;
        if (x == null) {
            return null;
        } else {
            t = x;
        }
        return t * 2;
    }

    static {
        Console console = Core.getConsole(Logger.getLogger("trailing_quest"));
        console.log("sum: " + show(sum("1", "2")) + " " + show(sum("1", "x")) + " " + show(sum("y", "2")));
        Box box = new Box("outer", new Box("in", null));
        @Nullable String subject = innerLabel(box);
        String t = "inner: " + (subject == null ? "none" : subject) + " ";
        @Nullable String subject2 = innerLabel(box.inner);
        String t2 = t + (subject2 == null ? "none" : subject2) + " ";
        @Nullable String subject3 = innerLabel(null);
        console.log(t2 + (subject3 == null ? "none" : subject3));
        console.log("depth: " + show(box.getDepth()) + " " + show(new Box("leaf", null).getDepth()));
        @Nullable List<Integer> subject4 = firstDigits(List.<String>of("1", "2"));
        console.log("digits: " + (subject4 == null ? List.<Integer>of() : subject4).size() + " " + (firstDigits(List.<String>of("1", "z")) == null));
        console.log("literal: " + applied("4", TrailingQuestGlobal::double_) + " " + applied("w", TrailingQuestGlobal::double_));
    }
}
