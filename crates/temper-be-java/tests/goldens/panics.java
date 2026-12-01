package panics;

import java.time.LocalDate;
import java.util.List;
import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.Console;
import temper.core.Nullable;
import temper.std.json.JsonGlobal;
import temper.std.regex.CodePart;
import temper.std.regex.CodeRange;
import temper.std.regex.CodeSet;
import temper.std.regex.Group;
import temper.std.regex.Match;
import temper.std.regex.Regex;
import temper.std.regex.Repeat;

public final class PanicsGlobal {
    private PanicsGlobal() {}

    static @Nullable Integer positive(int n) {
        if (n > 0) {
            return null;
        }
        return n;
    }

    static int explode(int n) {
        if (n > 0) {
            throw new AssertionError("panic");
        }
        return n;
    }

    static {
        Console console = Core.getConsole(Logger.getLogger("panics"));
        @Nullable Integer subject = positive(0);
        int zero = subject == null ? -1 : subject;
        @Nullable Integer subject2 = positive(1);
        int a = subject2 == null ? -1 : subject2;
        @Nullable Integer subject3 = Core.stringToInt("nope");
        int e = subject3 == null ? -5 : subject3;
        @Nullable Double subject4 = Core.stringToFloat64("x");
        double f = subject4 == null ? -6.0 : subject4;
        Regex digits = new Repeat(new CodeSet(List.<CodePart>of(new CodeRange(48, 57)), false), 1, null, false).compiled();
        @Nullable Match subject7 = digits.find("none");
        @Nullable Group subject6 = subject7 == null ? null : subject7.full;
        @Nullable String subject5 = subject6 == null ? null : subject6.value;
        String h = subject5 == null ? "no digits" : subject5;
        console.log(zero + " " + a + " " + e + " " + (Double.compare(f, -6.0) == 0) + " " + h);
        @Nullable Long subject8 = Core.stringToInt64("zz");
        long k = subject8 == null ? -7L : subject8;
        @Nullable Integer subject9 = Core.stringToInt("99999999999");
        int l = subject9 == null ? -8 : subject9;
        @Nullable Integer subject10 = Core.float64ToInt(1e20);
        int m = subject10 == null ? -9 : subject10;
        @Nullable Integer subject11 = Core.int64ToInt(5000000000L);
        int n = subject11 == null ? -10 : subject11;
        @Nullable LocalDate subject13 = temper.std.temporal.Core.dateFromIsoString("2023-13-01");
        @Nullable String subject12 = subject13 == null ? null : subject13.toString();
        String t = subject12 == null ? "bad date" : subject12;
        String u = JsonGlobal.parseJson("[1,") == null ? "bad json" : "parsed";
        console.log(Long.toString(k) + " " + l + " " + m + " " + n + " " + t + " " + u);
        console.log("panicking");
        int p = explode(1);
        console.log("after the panic " + p);
    }
}
