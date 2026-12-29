package temper.std.temporal;

import java.time.DateTimeException;
import java.time.LocalDate;

/**
 * Java native implementation for the temper.std.temporal package, public
 * as code outside std calls it for Date's members.
 */
public final class Core {
    private Core() {
    }

    /**
     * The date, throwing an {@link InvalidDate} where there's no such date,
     * caused by Java's {@link DateTimeException}, as Temper's {@code throw
     * new} in a handler would be.
     * @param year the year
     * @param month the month, from 1
     * @param day the day of the month, from 1
     * @return the date
     */
    public static LocalDate dateOf(int year, int month, int day) {
        try {
            return LocalDate.of(year, month, day);
        } catch (DateTimeException e) {
            throw temper.core.Core.withCause(new InvalidDate(), e);
        }
    }

    /**
     * The date an ISO 8601 date string gives, throwing an
     * {@link InvalidIsoDate} for other text, or no such day. It keeps no
     * cause, as Java's says the text, which Temper's errors never echo.
     * @param isoString a date such as "2000-12-31"
     * @return the date
     */
    public static LocalDate dateFromIsoString(String isoString) {
        try {
            return LocalDate.parse(isoString);
        } catch (DateTimeException e) {
            throw new InvalidIsoDate();
        }
    }
}
