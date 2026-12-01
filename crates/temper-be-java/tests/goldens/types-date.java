package date;

import java.time.LocalDate;
import java.time.ZoneOffset;
import java.time.temporal.ChronoUnit;
import java.util.List;
import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.Console;
import temper.core.Nullable;

public final class DateGlobal {
    private DateGlobal() {}

    static LocalDate date(int year, int month, int day) {
        {
            @Nullable LocalDate subject = temper.std.temporal.Core.dateFromYmd(year, month, day);
            if (subject == null) {
                throw new AssertionError("panic");
            } else {
                return subject;
            }
        }
    }

    static String check(int year, int month, int day) {
        {
            @Nullable LocalDate subject2 = temper.std.temporal.Core.dateFromYmd(year, month, day);
            @Nullable String subject = subject2 == null ? null : subject2.toString();
            if (subject == null) {
                return "none";
            } else {
                return subject;
            }
        }
    }

    static {
        Console console = Core.getConsole(Logger.getLogger("date"));
        LocalDate d = date(2023, 6, 29);
        console.log("year    = " + d.getYear() + "\nmonth   = " + d.getMonthValue() + "\nday     = " + d.getDayOfMonth() + "\nweekday = " + d.getDayOfWeek().getValue());
        console.log("ISO 8601: " + d.toString());
        LocalDate yonksAgo = date(12, 11, 10);
        console.log("ISO 8601 yonks: " + yonksAgo.toString());
        console.log("yonksAgo.year = " + yonksAgo.getYear());
        {
            List<Integer> list = List.<Integer>of(1700, 1800, 1900, 2000, 2100, 2400);
            int length = list.size();
            int i = 0;
            while (i < length) {
                int y = Core.listGet(list, i);
                i = i + 1;
                console.log(y + ": Jan 1 weekday " + date(y, 1, 1).getDayOfWeek().getValue() + ", Mar 1 weekday " + date(y, 3, 1).getDayOfWeek().getValue());
            }
        }
        console.log(check(2024, 2, 29) + " " + check(2023, 2, 29) + " " + check(1900, 2, 29) + " " + check(2023, 4, 31) + " " + check(2023, 13, 1) + " " + check(2023, 0, 1) + " " + check(2023, 1, 0) + " " + check(2023, 12, 31));
        LocalDate.now(ZoneOffset.UTC);
        LocalDate start = date(2010, 3, 21);
        int firstYears = (int) ChronoUnit.YEARS.between(start, date(2012, 3, 20));
        console.log("First years between: " + firstYears);
        int secondYears = (int) ChronoUnit.YEARS.between(start, date(2012, 3, 21));
        console.log("Second years between: " + secondYears);
        @Nullable LocalDate subject = temper.std.temporal.Core.dateFromIsoString("1596-03-31");
        LocalDate rdc = subject == null ? Core.<LocalDate>throwAssertionError("panic") : subject;
        console.log("Happy birthday, René: day=" + rdc.getDayOfMonth() + ", month=" + rdc.getMonthValue() + ", year=" + rdc.getYear());
    }
}
