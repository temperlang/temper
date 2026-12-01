using System;
using System.Collections.Generic;
using System.Globalization;
using TemperLang.Core;
using TemperLang.Std.Temporal;

namespace Date;

public static class DateGlobal
{
    internal static DateTime Date2(int year, int month, int day)
    {
        {
            DateTime? subject = TemporalSupport.FromYmd(year, month, day);
            if (subject == null)
            {
                throw Core.Panic("panic");
            }
            else
            {
                return subject.Value;
            }
        }
    }

    internal static string Check(int year, int month, int day)
    {
        {
            string? subject;
            DateTime? subject2 = TemporalSupport.FromYmd(year, month, day);
            subject = subject2 == null ? null : subject2.Value.ToString("yyyy-MM-dd", CultureInfo.InvariantCulture);
            if (subject == null)
            {
                return "none";
            }
            else
            {
                return subject;
            }
        }
    }

    static DateGlobal()
    {
        ILoggingConsole console = Support.Logging.LoggingConsoleFactory.CreateConsole("Date");
        DateTime d = Date2(2023, 6, 29);
        console.Log(string.Create(CultureInfo.InvariantCulture, $"year    = {d.Year}\nmonth   = {d.Month}\nday     = {d.Day}\nweekday = {(((int)d.DayOfWeek + 6) % 7) + 1}"));
        console.Log("ISO 8601: " + d.ToString("yyyy-MM-dd", CultureInfo.InvariantCulture));
        DateTime yonksAgo = Date2(12, 11, 10);
        console.Log("ISO 8601 yonks: " + yonksAgo.ToString("yyyy-MM-dd", CultureInfo.InvariantCulture));
        console.Log("yonksAgo.year = " + yonksAgo.Year.ToString(CultureInfo.InvariantCulture));
        {
            IReadOnlyList<int> list = Listed.CreateReadOnlyList<int>(1700, 1800, 1900, 2000, 2100, 2400);
            int length = list.Count;
            int i = 0;
            while (i < length)
            {
                int y = Listed.Get(list, i);
                i = i + 1;
                console.Log(string.Create(CultureInfo.InvariantCulture, $"{y}: Jan 1 weekday {(((int)Date2(y, 1, 1).DayOfWeek + 6) % 7) + 1}, Mar 1 weekday {(((int)Date2(y, 3, 1).DayOfWeek + 6) % 7) + 1}"));
            }
        }
        console.Log(Check(2024, 2, 29) + " " + Check(2023, 2, 29) + " " + Check(1900, 2, 29) + " " + Check(2023, 4, 31) + " " + Check(2023, 13, 1) + " " + Check(2023, 0, 1) + " " + Check(2023, 1, 0) + " " + Check(2023, 12, 31));
        TemporalSupport.Today();
        DateTime start = Date2(2010, 3, 21);
        int firstYears = TemporalSupport.YearsBetween(start, Date2(2012, 3, 20));
        console.Log("First years between: " + firstYears.ToString(CultureInfo.InvariantCulture));
        int secondYears = TemporalSupport.YearsBetween(start, Date2(2012, 3, 21));
        console.Log("Second years between: " + secondYears.ToString(CultureInfo.InvariantCulture));
        DateTime rdc;
        DateTime? subject = TemporalSupport.FromIsoString("1596-03-31");
        DateTime date;
        if (subject == null)
        {
            throw Core.Panic("panic");
        }
        else
        {
            date = subject.Value;
        }
        rdc = date;
        console.Log(string.Create(CultureInfo.InvariantCulture, $"Happy birthday, René: day={rdc.Day}, month={rdc.Month}, year={rdc.Year}"));
    }
}
