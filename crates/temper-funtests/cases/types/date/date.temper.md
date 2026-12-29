# Date Operations

This tests common date operations.

A *Date* is a {year, month, day} triple representing a
day in the proleptic Gregorian calendar.

    let { Date, InvalidDate, InvalidIsoDate } = import("std/temporal");

Date values need to connect to target languages' backend
types.

https://hackmd.io/i26Rm3q0SPuMqQ0Lrpij8A collects some
standards efforts around *Date*s and other temporal values
and caveats around different languages' core libraries'
representations of dates.

There are a few sources of errors that we'd be
wise to look out for:

- timezone skew when there is no distinction between
  a *DateTime* and a *Date* leading to the day being
  one off.
- when a month field is represented differently, for example:
  `0` means January, so `1` means February instead of `2`.
- when a year field expects a two-digit year, so you need
  to adjust by 1900.

TODO: We need to allow Temper code to properly
stringify and compare dates per https://hackmd.io/@temper/ByBe5Ztco
but in the meantime, lets make sure we can at least
stringify them to an ISO date consistently across backends.

We can create a date:

    let d = { year: 2023, month: /* June */ 6, day: 29 };

Let's look at the fields programmatically:

    console.log(
      """
      "year    = ${d.year.toString()}
      "month   = ${d.month.toString()}
      "day     = ${d.day.toString()}
      ~weekday = ${d.dayOfWeek.toString()}
    );

```log
year    = 2023
month   = 6
day     = 29
weekday = 4
```

And then try to stringify it which should double-check those
assumptions:

    console.log("ISO 8601: ${d}");

```log
ISO 8601: 2023-06-29
```

Doing some stuff with a legitimately 2-digit year
flushes out a surprising number of bugs.

    let yonksAgo = { year: 12, month: 11, day: 10 };

    console.log("ISO 8601 yonks: ${yonksAgo}");

    // Make sure the year is 12 and not 1912 as by the
    // "add 1900" rule or 2012 as by the "add 1900 if in [50,99]
    // or add 2000 if in [0, 50)" rule.
    console.log("yonksAgo.year = ${yonksAgo.year}");

```log
ISO 8601 yonks: 0012-11-10
yonksAgo.year = 12
```

The weekday of a year ending in 00 needs the right century. A
January first or March first of 1900 or 2100 lands on a different day
than in 2000, since 2000 is a leap year and the others are not.

    for (let y of [1700, 1800, 1900, 2000, 2100, 2400]) {
      console.log(
        "${y}: Jan 1 weekday ${new Date(y, 1, 1).dayOfWeek}, Mar 1 weekday ${new Date(y, 3, 1).dayOfWeek}"
      );
    }

```log
1700: Jan 1 weekday 5, Mar 1 weekday 1
1800: Jan 1 weekday 3, Mar 1 weekday 6
1900: Jan 1 weekday 1, Mar 1 weekday 4
2000: Jan 1 weekday 6, Mar 1 weekday 3
2100: Jan 1 weekday 5, Mar 1 weekday 1
2400: Jan 1 weekday 6, Mar 1 weekday 3
```

TODO: test negative year support once we've got a
story for Python whose datetime.MIN_YEAR == 1.

## Days that don't exist

A year, month, and day that name no day of the calendar throw an
*InvalidDate*, under std temporal's *TemporalError*, and parsing text
that isn't a date throws an *InvalidIsoDate*. Neither says what it was
given.

    let checkDate(year: Int, month: Int, day: Int): String {
      new Date(year, month, day).toString() catch (e) { e.message }
    }
    console.log("${checkDate(2024, 2, 29)} ${checkDate(2023, 2, 29)}");
    let parsed = (["2024-02-29", "2023-02-29", "2023-2-1"]).map { (s): String =>
      Date.fromIsoString(s).toString() orelse "none"
    };
    console.log(parsed.join(" ") { it => it });

```log
2024-02-29 invalid date
2024-02-29 none none
```

Each says it throws only that error, so a handler's binding has its
type. Where the host's own date throws for no such day (C#, Java, and
Python), its exception is the *InvalidDate*'s cause, as a `throw new` in
a handler's would be. Where std's Temper code parses (C++, Rust, and
the interpreter), the *InvalidIsoDate*'s cause is what its handler
caught; a host's parser leaves none, as its message would echo the text:

    let dateCause(year: Int, month: Int, day: Int): String {
      new Date(year, month, day).toString() catch (e) {
        let invalid: InvalidDate = e;
        if (invalid.cause == null) { "no cause" } else { "a host cause" }
      }
    }
    let parseCause(s: String): String {
      Date.fromIsoString(s).toString() catch (e) {
        let invalid: InvalidIsoDate = e;
        invalid.cause?.message ?? "no cause"
      }
    }
    console.log("${dateCause(2023, 2, 30)}; parsed: ${parseCause("2023-02-30")}");

```log csharp java py
a host cause; parsed: no cause
```

```log js lua
no cause; parsed: no cause
```

```log cpp interp rust
no cause; parsed: invalid date
```

## Current date

Also, just prove we can get today's date. Hard to say much about what it should
be, though. Could test some bounds, but eh.

    Date.today();

## Date math

We don't have lots of date math yet, but test what we do have.

    let start = new Date(2010, 3, 21);
    let firstYears = Date.yearsBetween(start, new Date(2012, 3, 20));
    console.log("First years between: ${firstYears}");
    let secondYears = Date.yearsBetween(start, new Date(2012, 3, 21));
    console.log("Second years between: ${secondYears}");

```log
First years between: 1
Second years between: 2
```

## Date parsing

A static method parses dates from an ISO 8601 string.

    let rdc = Date.fromIsoString("1596-03-31") orelse panic();
    console.log(
      """
      ~Happy birthday, René: day=${rdc.day.toString()},
      ~ month=${rdc.month.toString()},
      ~ year=${rdc.year.toString()}
    )

```log
Happy birthday, René: day=31, month=3, year=1596
```
