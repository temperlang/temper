package temper.core;

import java.io.UnsupportedEncodingException;
import java.nio.ByteBuffer;
import java.nio.CharBuffer;
import java.nio.charset.CharacterCodingException;
import java.nio.charset.CharsetDecoder;
import java.nio.charset.CharsetEncoder;
import java.nio.charset.CoderResult;
import java.nio.charset.StandardCharsets;
import java.util.AbstractList;
import java.util.AbstractMap.SimpleImmutableEntry;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.BitSet;
import java.util.Collection;
import java.util.Deque;
import java.util.Iterator;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.NoSuchElementException;
import java.util.Optional;
import java.util.RandomAccess;
import java.util.concurrent.CompletableFuture;
import java.util.concurrent.ExecutionException;
import java.util.concurrent.Executor;
import java.util.concurrent.ForkJoinPool;
import java.util.concurrent.Future;
import java.util.concurrent.LinkedBlockingQueue;
import java.util.concurrent.ThreadPoolExecutor;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.locks.ReentrantLock;
import java.util.function.BiConsumer;
import java.util.function.BiFunction;
import java.util.function.BinaryOperator;
import java.util.function.DoubleBinaryOperator;
import java.util.function.DoubleFunction;
import java.util.function.DoublePredicate;
import java.util.function.DoubleToIntFunction;
import java.util.function.DoubleUnaryOperator;
import java.util.function.Function;
import java.util.function.IntBinaryOperator;
import java.util.function.IntConsumer;
import java.util.function.IntFunction;
import java.util.function.IntPredicate;
import java.util.function.IntToDoubleFunction;
import java.util.function.IntUnaryOperator;
import java.util.function.Predicate;
import java.util.function.Supplier;
import java.util.function.ToDoubleFunction;
import java.util.function.ToIntBiFunction;
import java.util.function.ToIntFunction;
import java.util.logging.Formatter;
import java.util.logging.Handler;
import java.util.logging.Level;
import java.util.logging.LogRecord;
import java.util.logging.Logger;
import java.util.logging.StreamHandler;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

import static java.lang.Math.copySign;
import static java.util.Collections.emptyList;
import static java.util.Collections.emptyMap;
import static java.util.Collections.singletonList;
import static java.util.Collections.singletonMap;
import static java.util.Collections.unmodifiableList;
import static java.util.Collections.unmodifiableMap;
import static java.util.Objects.requireNonNull;

/**
 * A support class for the temper core libraries.
 */
public final class Core {
    private Core() {
    }

    /** Do nothing with a value. */
    public static void doNothing(Object val) {}

    /**
     * @param klass the class literal to cast to
     * @param value the value to cast
     * @return the value cast to the new type, null if it's null
     * @param <T> the governing type
     */
    public static <T extends @Nullable Object> @Nullable T cast(Class<? extends T> klass, @Nullable Object value) {
        // TODO Inline?
        return klass.cast(value);
    }

    /**
     * Casts but throws [{@link NullPointerException}] if value is null.
     * @param klass the class literal to cast to
     * @param value the value to cast
     * @return the value cast to the new type, never null
     * @param <T> the governing type
     */
    public static <T extends @Nullable Object> @NonNull T castToNonNull(Class<? extends T> klass, @Nullable Object value) {
        if (value == null) {
            throw new NullPointerException();
        }
        return klass.cast(value);
    }

    /**
     * Checked cast from Temper *StringIndexOption* to Temper *NoStringIndex*
     * @return -1, the representation of Temper *StringIndex.none*.
     */
    public static int requireNoStringIndex(int i) {
        if (i < 0) { return -1; }
        throw new IllegalArgumentException("Required NoStringIndex but got " + i);
    }

    /**
     * Checked cast from Temper *StringIndexOption* to Temper *StringIndex*
     * @return A valid string index, &gt;= 0
     */
    public static int requireStringIndex(int i) {
        if (i >= 0) { return i; }
        throw new IllegalArgumentException("Required StringIndex but got " + i);
    }

    /**
     * A simple print command.
     * @param text the text to print.
     */
    public static void print(String text) {
        System.out.println(text);
    }

    /** A visible interface for the console. */
    public interface Console {
        /**
         * Log a message to the console.
         * @param message Has to be a String for now, but typing info sometimes requires Object, but we likely want to
         *                support general Object values in the future at some point, anyway, so eh?
         */
        void log(String message);
    }

    /** A pseudo-global console associated with a logger. */
    public static final class GlobalConsole implements Console {
        private final Logger logger;

        public GlobalConsole(Logger logger) {
            this.logger = logger;
        }

        /** 0 is getStackTrace, 1 is this log helper, and 2 is our caller, which we want. */
        private static final int CALLER_FRAME_INDEX = 2;

        @Override
        public void log(String message) {
            if (logger.isLoggable(Level.INFO)) {
                // If left null, these aren't included by Java-builtin formatters.
                String sourceClass = null;
                String sourceMethod = null;
                try {
                    StackTraceElement[] trace = Thread.currentThread().getStackTrace();
                    if (trace.length > CALLER_FRAME_INDEX) {
                        // Alternatively, pre-configure property jdk.logger.packages,
                        // but that's officially nonstandard and subject to change.
                        StackTraceElement frame = trace[CALLER_FRAME_INDEX];
                        sourceClass = frame.getClassName();
                        sourceMethod = frame.getMethodName();
                    }
                } catch (SecurityException ignore) {
                    // Ignore.
                }
                logger.logp(Level.INFO, sourceClass, sourceMethod, message);
            }
        }
    }

    /**
     * Configure java.util.logging to log simple messages directly to System.out.
     * Designed for simple test situations, not robust usage.
     */
    public static void initSimpleLogging() {
        Logger root = Logger.getLogger("");
        // We get an array from getHandlers, so the loop should be fine.
        for (Handler handler : root.getHandlers()) {
            root.removeHandler(handler);
        }
        Formatter formatter = new Formatter() {
            @Override
            public String format(LogRecord record) {
                return record.getMessage() + "\n";
            }
        };
        StreamHandler handler = new StreamHandler(System.out, formatter) {
            @Override
            public void publish(LogRecord record) {
                super.publish(record);
                flush();
            }
        };
        try {
            handler.setEncoding(System.getProperty("file.encoding"));
        } catch (UnsupportedEncodingException e) {
            throw new RuntimeException(e);
        }
        root.addHandler(handler);
    }

    /**
     * Create a pseudo-global console for a given logger.
     * @param logger the Logger instance to use
     */
    public static GlobalConsole getConsole(Logger logger) {
        return new GlobalConsole(logger);
    }

    /**
     * Integer division, rethrowing.
     * @param left the numerator
     * @param right the denominator
     * @return the quotient
     */
    public static int divIntInt(int left, int right) {
        if (right == 0) {
            throw bubble();
        }
        return left / right;
    }

    /**
     * 64-bit integer division, rethrowing.
     * @param left the numerator
     * @param right the denominator
     * @return the quotient
     */
    public static long divIntInt(long left, long right) {
        if (right == 0) {
            throw bubble();
        }
        return left / right;
    }

    /**
     * Integer modulo, rethrowing.
     * @param left the numerator
     * @param right the denominator
     * @return the quotient
     */
    public static int modIntInt(int left, int right) {
        if (right == 0) {
            throw bubble();
        }
        return left % right;
    }

    /**
     * 64-bit integer modulo, rethrowing.
     * @param left the numerator
     * @param right the denominator
     * @return the quotient
     */
    public static long modIntInt(long left, long right) {
        if (right == 0) {
            throw bubble();
        }
        return left % right;
    }

    /**
     * <p>Generic comparison; assumes elements implements Comparable.
     * </p>
     * @param left an instance of Comparable
     * @param right an instance of Comparable
     * @return the result of comparing per the standard Comparator contract.
     */
    @SuppressWarnings({"unchecked", "rawtypes"})
    public static int genericCmp(Object left, Object right) {
        if (left == null) {
            return -1;
        } else if (right == null) {
            return 1;
        } else {
            return ((Comparable) left).compareTo(right);
        }
    }

    /**
     * <p>Obtain or create an exception that can be thrown for Temper bubbling.
     * </p>
     * <p>This must be `throw`n by the caller, to help the compiler with flow analysis.
     * </p>
     */
    public static RuntimeException bubble() {
        return new RuntimeException();
    }

    /**
     * <p>Throws an exception for Temper bubbling.
     * </p>
     * @param <T> an arbitrary type; allows this expression to effectively return bottom
     */
    public static <T extends @Nullable Object> T throwBubble() {
        throw bubble();
    }

    /** Convenience for throwing assertion errors as an expression.  */
    public static <T extends @Nullable Object> T throwAssertionError(@Nullable String message) { throw new AssertionError(message); }

    private static final Pattern floatExponent = Pattern.compile("E([+-]?)");

    /**
     * @param x the value to compare
     * @param y the value to compare with
     * @return whether the values are within tolerances
     */
    public static boolean float64Near(double x, double y) {
        return float64Near(x, y, null, null);
    }

    /**
     * @param x the value to compare
     * @param y the value to compare with
     * @param relTol the tolerance relative to the max of x and y
     * @return whether the values are within tolerances
     */
    public static boolean float64Near(double x, double y, @Nullable Double relTol) {
        return float64Near(x, y, relTol, null);
    }

    /**
     * @param x the value to compare
     * @param y the value to compare with
     * @param relTol the tolerance relative to the max of x and y
     * @param absTol the absolute tolerance allowed if outside relTol
     * @return whether the values are within tolerances
     */
    public static boolean float64Near(
        double x,
        double y,
        @Nullable Double relTol,
        @Nullable Double absTol
    ) {
        double rel = relTol == null ? 1e-9 : relTol;
        double abs = absTol == null ? 0.0 : absTol;
        // Equal by Temper's `==`, so NaN is near NaN, or finite and within
        // the margin, which a NaN margin never is: `Math.max` keeps NaN.
        double margin = Math.max(Math.max(Math.abs(x), Math.abs(y)) * rel, abs);
        return Double.compare(x, y) == 0
            || (Double.isFinite(x) && Double.isFinite(y) && Math.abs(x - y) <= margin);
    }

    /**
     * @param n the value to convert to an int
     * @throws RuntimeException if the result can't be expressed with less than an error of 1
     * @return the value as an int
     */
    public static int float64ToInt(double n) {
        // Use double 1.0 here for immediate promotion.
        if (n > Integer.MIN_VALUE - 1.0 && n < Integer.MAX_VALUE + 1.0) {
            return (int) n;
        } else {
            // NaN should also end up here due to false comparison above.
            throw bubble();
        }
    }

    /**
     * @param n the value to convert to a long
     * @throws RuntimeException if the result can't be expressed with less than an error of 1
     * @return the value as a long
     */
    public static long float64ToInt64(double n) {
        if (n >= -MANTISSA_LIMIT && n <= MANTISSA_LIMIT) {
            return (long) n;
        } else {
            // NaN should also end up here due to false comparison above.
            throw bubble();
        }
    }

    /**
     * Implements connected method {@code core.type Float64.toString()}.
     * TODO It might be possible to do this more succinctly with DecimalFormat.
     */
    public static String float64ToString(double n) {
        if (n == 0.0) {
            if (copySign(1.0d, n) > 0.0) {
                return "0.0";
            } else {
                return "-0.0";
            }
        } else {
            String d = Double.toString(n);
            Matcher m = floatExponent.matcher(d);
            // Matcher.replaceFirst is 9+
            if (m.find()) {
                String sign = m.group(1);
                if (sign.isEmpty()) {
                    sign = "+";
                }
                return d.substring(0, m.start()) + "e" + sign + d.substring(m.end());
            } else {
                return d;
            }
        }
    }

    /**
     * @param n the value to convert to a double
     * @throws RuntimeException if the result can't be expressed
     * @return the value as a double
     */
    public static double int64ToFloat64(long n) {
        if (n >= -MANTISSA_LIMIT && n <= MANTISSA_LIMIT) {
            return (double) n;
        } else {
            throw bubble();
        }
    }

    private static final long MANTISSA_LIMIT = (1L << 53) - 1;

    /**
     * @param n the value to convert to an int
     * @throws RuntimeException if the result can't be expressed
     * @return the value as an int
     */
    public static int int64ToInt(long n) {
        if (n >= Integer.MIN_VALUE && n <= Integer.MAX_VALUE) {
            return (int) n;
        } else {
            throw bubble();
        }
    }

    private static void denySurrogate(int codePoint) {
        // Use custom logic because Character.isSurrogate works on char, not int.
        if (codePoint >= Character.MIN_SURROGATE && codePoint <= Character.MAX_SURROGATE) {
            // Use error message similar to code point bounds message, which is checked elsewhere.
            // Focus on Unicode scalar value wording, because it might explain motive better than avoiding surrogates.
            throw new IllegalArgumentException(String.format("Not a valid Unicode scalar value: 0x%X", codePoint));
        }
    }

    /**
     * Decode a string from a section of a ByteBuffer.
     * The caller is responsible for knowing that the slice exists.
     * Default to UTF8 for null decoder.
     */
    public static String decodeFromSlice(
        ByteBuffer source,
        int sourceStart,
        int sourceLength,
        CharsetDecoder decoder
    ) throws CharacterCodingException {
        if (decoder == null) {
            decoder = StandardCharsets.UTF_8.newDecoder();
        }
        // Limit slice.
        int oldLimit = source.limit();
        int oldPosition = source.position();
        try {
            source.position(sourceStart);
            source.limit(sourceStart + sourceLength);
            // Decode.
            decoder.reset();
            return decoder.decode(source).toString();
        } finally {
            // Restore.
            source.limit(oldLimit);
            source.position(oldPosition);
        }
    }

    /**
     * Encode a string into a section of a ByteBuffer, returning the number of bytes written.
     * The caller is responsible for knowing that the slice exists.
     * Default to UTF8 for null encoder.
     */
    public static int encodeIntoSlice(
        String s,
        ByteBuffer target,
        int targetStart,
        int targetLength,
        CharsetEncoder encoder,
        byte padByte
    ) {
        if (encoder == null) {
            encoder = StandardCharsets.UTF_8.newEncoder();
        }
        // Limit slice.
        int oldLimit = target.limit();
        int oldPosition = target.position();
        try {
            target.position(targetStart);
            target.limit(targetStart + targetLength);
            // Encode.
            encoder.reset();
            CoderResult result = encoder.encode(CharBuffer.wrap(s), target, true);
            encoder.flush(target);
            // Pad.
            int written = target.position() - targetStart;
            while (target.hasRemaining()) {
                target.put(padByte);
            }
            return written;
        } finally {
            // Restore.
            target.limit(oldLimit);
            target.position(oldPosition);
        }
    }

    public static String stringFromCodePoint(int codePoint) {
        denySurrogate(codePoint);
        return new String(Character.toChars(codePoint));
    }

    public static String stringFromCodePoints(List<Integer> codePoints) {
        StringBuilder builder = new StringBuilder();
        for (int codePoint : codePoints) {
            denySurrogate(codePoint);
            builder.appendCodePoint(codePoint);
        }
        return builder.toString();
    }

    /**
     * Implements {@code core.type String.get()}: the code point at
     * {@code i}, panicking out of bounds, where
     * {@link String#codePointAt} throws.
     * @param s the string
     * @param i the index
     * @return the code point
     */
    public static int stringGet(String s, int i) {
        if (i < 0 || i >= s.length()) {
            throw indexOutOfBounds(i, s.length());
        }
        return s.codePointAt(i);
    }

    public static int stringCountBetween(String s, int begin, int end) {
        int length = s.length();
        begin = Math.min(begin, length);
        end = Math.max(begin, Math.min(end, length));
        int count = 0;
        for (int i = begin; i < end;) {
            int cp = s.codePointAt(i);
            count += 1;
            i += Character.charCount(cp);
        }
        return count;
    }

    public static boolean stringHasAtLeast(String s, int begin, int end, int minCount) {
        int length = s.length();
        begin = Math.min(begin, length);
        end = Math.max(begin, Math.min(end, length));
        int nUtf16 = end - begin;
        if (nUtf16 < minCount) { return false; }
        if (nUtf16 >= minCount * 2) { return true; }
        // Fall back to an early-outing version of countBetween.
        int count = 0;
        for (int i = begin; i < end;) {
            int cp = s.codePointAt(i);
            count += 1;
            if (count >= minCount) { return true; }
            i += Character.charCount(cp);
        }
        return count >= minCount;
    }

    public static boolean stringHasIndex(String s, int i) {
        return i < s.length();
    }

    public static int stringNext(String s, int i) {
        int length = s.length();
        if (i >= length) { return length; }
        return i + Character.charCount(s.codePointAt(i));
    }

    public static int stringPrev(String s, int i) {
        int length = s.length();
        if (i <= 1) { return 0; } // Can't be a surrogate pair before.
        if (i > length) { return length; }
        int cp = s.codePointAt(i - 2);
        return (cp >= 0x1_0000) ? i - 2 : i - 1;
    }

    public static int stringStep(String s, int i, int by) {
        int newI = i;
        if (by >= 0) {
            steps: for (int j = 0; j < by; j += 1) {
                int oldI = newI;
                newI = stringNext(s, newI);
                if (newI == oldI) {
                    break steps;
                }
            }
        } else {
            steps: for (int j = 0; j > by; j -= 1) {
                int oldI = newI;
                newI = stringPrev(s, newI);
                if (newI == oldI) {
                    break steps;
                }
            }
        }
        return newI;
    }

    public static void stringForEach(String s, IntConsumer f) {
        for (int i = 0, length = s.length(); i < length;) {
            int cp = s.codePointAt(i);
            f.accept(cp);
            i += Character.charCount(cp);
        }
    }

    public static void stringBuilderAppendBetween(StringBuilder sb, String s, int begin, int end) {
        int length = s.length();
        begin = Math.min(begin, length);
        end = Math.max(begin, Math.min(end, length));
        sb.append(s, begin, end);
    }

    public static void stringBuilderAppendCodePoint(StringBuilder sb, int codePoint) {
        denySurrogate(codePoint);
        sb.appendCodePoint(codePoint);
    }

    public static String stringSlice(String s, int begin, int end) {
        int length = s.length();
        begin = Math.min(begin, length);
        end = Math.max(begin, Math.min(end, length));
        return s.substring(begin, end);
    }

    /**
     * Split a string over a delimiter.
     * @param source a well-formed string
     * @param delimiter a well-formed delimiter
     * @return an immutable list of strings
     */
    public static List<String> stringSplit(String source, String delimiter) {

        int sourceLen = source.length();
        int delimLen = delimiter.length();
        if (delimLen == 0) {
            ArrayList<String> result = new ArrayList<>(source.length());
            int i = 0;
            while (i < sourceLen) {
                int j = i + Character.charCount(source.codePointAt(i));
                result.add(source.substring(i, j));
                i = j;
            }
            result.trimToSize();
            return listCopyOfTrusted(result);
        }

        int count = 1; // Include the substring trailing the last delimiter.
        int index = 0;
        int nextDelim;

        while((nextDelim = source.indexOf(delimiter, index)) >= 0) {
            count ++;
            index = nextDelim + delimLen;
        }
        ArrayList<String> result = new ArrayList<>(count);
        index = 0;
        while((nextDelim = source.indexOf(delimiter, index)) >= 0) {
            result.add(source.substring(index, nextDelim));
            index = nextDelim + delimLen;
        }
        result.add(source.substring(index));
        result.trimToSize();
        return listCopyOfTrusted(result);
    }

    public static double stringToFloat64(String s) {
        String trimmed = s.trim();
        if (trimmed.startsWith(".") || trimmed.endsWith(".")) {
            throw bubble();
        }
        return Double.parseDouble(s);
    }

    public static int stringToInt(String s) {
        return stringToInt(s, 10);
    }

    public static int stringToInt(String s, int radix) {
        return Integer.parseInt(s.trim(), radix);
    }

    public static long stringToInt64(String s) {
        return stringToInt64(s, 10);
    }

    public static long stringToInt64(String s, int radix) {
        return Long.parseLong(s.trim(), radix);
    }

    /**
     * Emulates List.of() in Java 9+.
     * @return an empty immutable list.
     * @param <E> the element type
     */
    public static <E extends @Nullable Object> List<E> listOf() {
        return emptyList();
    }

    /**
     * Emulates List.of() in Java 9+.
     * @return a singleton immutable list
     * @param <E> the element type
     */
    public static <E extends @Nullable Object> List<E> listOf(E elem) {
        return singletonList(elem);
    }

    /**
     * Emulates List.of() in Java 9+.
     * @return an immutable list
     * @param <E> the element type
     */
    @SafeVarargs
    public static <E extends @Nullable Object> List<E> listOf(E ... elem) {
        return listCopyOfTrusted(Arrays.asList(elem));
    }

    /**
     * A list literal too big for one method, as its parts in order, each
     * made by a method of its own.
     * @return an immutable list of every part's elements
     * @param <E> the element type
     */
    @SafeVarargs
    public static <E extends @Nullable Object> List<E> listOfParts(List<? extends E> ... parts) {
        ArrayList<E> all = new ArrayList<>();
        for (List<? extends E> part : parts) {
            all.addAll(part);
        }
        return listCopyOfTrusted(all);
    }

    /**
     * Emulates List.copyOf() in Java 9+.
     * @return an immutable list
     * @param <E> the element type
     */
    public static <E extends @Nullable Object> List<E> listCopyOf(Collection<E> elems) {
        return listCopyOfTrusted(new ArrayList<>(elems));
    }

    /**
     * @param elems a trusted list that won't be modified
     * @return an immutable list
     * @param <E> the element type
     */
    private static <E extends @Nullable Object> List<E> listCopyOfTrusted(List<E> elems) {
        switch(elems.size()) {
            case 0:
                return emptyList();
            case 1:
                return singletonList(elems.iterator().next());
            default:
                return unmodifiableList(elems);
        }
    }

    /**
     * @param target a ListBuilder instance
     * @param elem the element to add
     * @param <E> the element type
     */
    public static <E extends @Nullable Object> void listAdd(List<E> target, E elem) {
        target.add(elem);
    }

    /**
     * @param target a ListBuilder instance
     * @param elem the element to add
     * @param at where to insert the element
     * @param <E> the element type
     */
    public static <E extends @Nullable Object> void listAdd(List<E> target, E elem, int at) {
        if (at < 0 || at > target.size()) {
            throw indexOutOfBounds(at, target.size());
        }
        target.add(at, elem);
    }

    /**
     * @param target a ListBuilder instance
     * @param source the source of the elements to add
     * @param <E> the element type
     */
    public static <E extends @Nullable Object> void listAddAll(List<E> target, Collection<? extends E> source) {
        target.addAll(source);
    }

    /**
     * @param target a ListBuilder instance
     * @param source the source of the elements to add
     * @param at where to insert the elements
     * @param <E> the element type
     */
    public static <E extends @Nullable Object> void listAddAll(List<E> target, Collection<? extends E> source, int at) {
        if (at < 0 || at > target.size()) {
            throw indexOutOfBounds(at, target.size());
        }
        target.addAll(at, source);
    }

    /**
     * @param target a ListBuilder instance
     * @return the removed element
     * @param <E> the element type
     */
    public static <E extends @Nullable Object> E listRemoveLast(List<E> target) {
        if (target.isEmpty()) {
            throw indexOutOfBounds(-1, 0);
        }
        return target.remove(target.size() - 1);
    }

    /**
     * Implements {@code core.type ListBuilder.set()}, panicking out of
     * bounds, where {@link List#set} throws.
     * @param target a ListBuilder instance
     * @param index where to set the element
     * @param elem the new element
     * @param <E> the element type
     */
    public static <E extends @Nullable Object> void listSet(List<E> target, int index, E elem) {
        if (index < 0 || index >= target.size()) {
            throw indexOutOfBounds(index, target.size());
        }
        target.set(index, elem);
    }

    /**
     * A panic for an index out of bounds of a list or string of
     * {@code length}, as core's docs say reading or writing there does: an
     * {@code Error} that no {@code orelse} catches, as {@code panic()}
     * throws, with the message every backend gives for a list; for a
     * string, in its own units (UTF-16).
     * @param index the index
     * @param length the list's or string's length
     * @return the error to throw
     */
    public static AssertionError indexOutOfBounds(int index, int length) {
        return new AssertionError("index " + index + " out of bounds for length " + length);
    }

    /**
     * Sorts a copy, as other backends do, so a comparison may read the
     * builder and change it: the sorted copy replaces a change that keeps
     * its length, and one that changes its length panics, as
     * {@code panic()} does, with an {@code Error} that no {@code orelse}
     * catches.
     *
     * @param target a ListBuilder instance
     * @param <E> the element type
     */
    public static <E extends @Nullable Object> void listSort(List<E> target, ToIntBiFunction<E, E> compare) {
        List<E> items = new ArrayList<>(target);
        items.sort((a, b) -> compare.applyAsInt(a, b));
        replaceSorted(target, items);
    }

    /**
     * As {@link #listSort}.
     *
     * @param target a ListBuilder instance
     */
    public static void listSortInt(List<Integer> target, IntBinaryOperator compare) {
        List<Integer> items = new ArrayList<>(target);
        items.sort((a, b) -> compare.applyAsInt(a, b));
        replaceSorted(target, items);
    }

    private static <E extends @Nullable Object> void replaceSorted(List<E> target, List<E> sorted) {
        if (target.size() != sorted.size()) {
            throw new AssertionError("ListBuilder changed length during sort");
        }
        for (int i = 0; i < sorted.size(); i++) {
            target.set(i, sorted.get(i));
        }
    }

    /**
     * @param target a Listed instance
     * @return the sorted list
     * @param <E> the element type
     */
    public static <E extends @Nullable Object> List<E> listSorted(List<E> target, ToIntBiFunction<E, E> compare) {
        List<E> result = new ArrayList<>(target);
        listSort(result, compare);
        return listCopyOfTrusted(result);
    }

    /**
     * @param target a Listed instance
     * @return the sorted list
     */
    public static List<Integer> listSortedInt(List<Integer> target, IntBinaryOperator compare) {
        List<Integer> result = new ArrayList<>(target);
        listSortInt(result, compare);
        return listCopyOfTrusted(result);
    }

    /**
     * @param target a ListBuilder instance
     * @return the removed list
     * @param <E> the element type
     */
    public static <E extends @Nullable Object> List<E> listSplice(List<E> target) {
        return listSplice(target, null, null, null);
    }

    /**
     * @param target a ListBuilder instance
     * @param index where to start removing from, defaulting to 0
     * @return the removed list
     * @param <E> the element type
     */
    public static <E extends @Nullable Object> List<E> listSplice(List<E> target, @Nullable Integer index) {
        return listSplice(target, index, null, null);
    }

    /**
     * @param target a ListBuilder instance
     * @param index where to start removing from, defaulting to 0
     * @param removeCount how many to remove from, defaulting to all after index
     * @return the removed list
     * @param <E> the element type
     */
    public static <E extends @Nullable Object> List<E> listSplice(
        List<E> target,
        @Nullable Integer index,
        @Nullable Integer removeCount
    ) {
        return listSplice(target, index, removeCount, null);
    }

    /**
     * @param target a ListBuilder instance
     * @param index where to start removing from, defaulting to 0
     * @param removeCount how many to remove from, defaulting to all after index
     * @param newElems the elements to put in place of removed elements, defaulting to none
     * @return the removed elements as an immutable list
     * @param <E> the element type
     */
    public static <E extends @Nullable Object> List<E> listSplice(
        List<E> target,
        @Nullable Integer index,
        @Nullable Integer removeCount,
        @Nullable List<E> newElems
    ) {
        int size = target.size();
        int sliceStart = index != null ? clamp(index, 0, size) : 0;
        int removeClamped = removeCount != null ? clamp(removeCount, 0, size) : size;
        int sliceEnd = Math.min(sliceStart + removeClamped, size);
        // Given the builder itself, its elements as they were go in.
        List<E> added = newElems == target ? listCopyOf(target) : newElems;
        List<E> slice = target.subList(sliceStart, sliceEnd);
        List<E> result = listCopyOf(slice);
        slice.clear();
        if (added != null) {
            slice.addAll(added);
        }
        return result;
    }

    /**
     * <p>Implements {@code core.type List.filter()}.
     * </p>
     * @param source walked as {@link #walk(List)} walks it
     * @param predicate result has values for which this returns true
     * @return the filtered list
     * @param <E> the element type
     */
    public static <E extends @Nullable Object> List<E> listFilterObj(List<E> source, Predicate<E> predicate) {
        ArrayList<E> result = new ArrayList<>(source.size());
        for (E elem : walk(source)) {
            if (predicate.test(elem)) {
                result.add(elem);
            }
        }
        result.trimToSize();
        return listCopyOfTrusted(result);
    }

    /**
     * <p>Implements {@code core.type List.filter()}.
     * </p>
     * @param source walked as {@link #walk(List)} walks it
     * @param predicate result has values for which this returns true
     * @return the filtered list
     */
    public static List<Boolean> listFilterBool(List<Boolean> source, Predicate<Boolean> predicate) {
        ArrayList<Boolean> result = new ArrayList<>(source.size());
        for (Boolean elem : walk(source)) {
            if (predicate.test(elem)) {
                result.add(elem);
            }
        }
        result.trimToSize();
        return listCopyOfTrusted(result);
    }


    /**
     * <p>Implements {@code core.type List.filter()}.
     * </p>
     * @param source walked as {@link #walk(List)} walks it
     * @param predicate result has values for which this returns true
     * @return the filtered list
     */
    public static List<Integer> listFilterInt(List<Integer> source, IntPredicate predicate) {
        ArrayList<Integer> result = new ArrayList<>(source.size());
        for (int elem : walk(source)) {
            if (predicate.test(elem)) {
                result.add(elem);
            }
        }
        result.trimToSize();
        return listCopyOfTrusted(result);
    }

    /**
     * <p>Implements {@code core.type List.filter()}.
     * </p>
     * @param source walked as {@link #walk(List)} walks it
     * @param predicate result has values for which this returns true
     * @return the filtered list
     */
    public static List<Double> listFilterDouble(List<Double> source, DoublePredicate predicate) {
        ArrayList<Double> result = new ArrayList<>(source.size());
        for (double elem : walk(source)) {
            if (predicate.test(elem)) {
                result.add(elem);
            }
        }
        result.trimToSize();
        return listCopyOfTrusted(result);
    }

    /**
     * @param source accessed randomly for the element
     * @param index the index to the element
     * @return the element, panicking out of bounds
     * @param <E> the element type
     */
    public static <E extends @Nullable Object> E listGet(List<E> source, int index) {
        if (index < 0 || index >= source.size()) {
            throw indexOutOfBounds(index, source.size());
        }
        return source.get(index);
    }

    /**
     * @param source accessed randomly for the element
     * @param index the index to the element
     * @param defaultValue a fallback value if the index is out of bounds
     * @return the element or defaultValue
     * @param <E> the element type
     */
    public static <E extends @Nullable Object> E listGetOr(List<E> source, int index, E defaultValue) {
        if (index < 0 || index >= source.size()) {
            return defaultValue;
        }
        return source.get(index);
    }

    /**
     * <p>Implements {@code core.type List.join()}.
     * </p>
     * @param source walked as {@link #walk(List)} walks it
     * @param delimiter the delimiter inserted between values
     * @param function a function to convert source values to strings
     * @return the combined string
     * @param <E> the source element type
     */
    public static <E extends @Nullable Object> String listJoinObj(List<E> source, String delimiter, Function<E, String> function) {
        StringBuilder sb = new StringBuilder();
        String before = "";
        for (E elem : walk(source)) {
            sb.append(before);
            sb.append(function.apply(elem));
            before = delimiter;
        }
        return sb.toString();
    }

    /**
     * <p>Implements {@code core.type List.join()}.
     * </p>
     * @param source walked as {@link #walk(List)} walks it
     * @param delimiter the delimiter inserted between values
     * @param function a function to convert source values to strings
     * @return the combined string
     */
    public static String listJoinBool(List<Boolean> source, String delimiter, Function<Boolean, String> function) {
        StringBuilder sb = new StringBuilder();
        String before = "";
        for (Boolean elem : walk(source)) {
            sb.append(before);
            sb.append(function.apply(elem));
            before = delimiter;
        }
        return sb.toString();
    }

    /**
     * <p>Implements {@code core.type List.join()}.
     * </p>
     * @param source walked as {@link #walk(List)} walks it
     * @param delimiter the delimiter inserted between values
     * @param function a function to convert source values to strings
     * @return the combined string
     */
    public static String listJoinInt(List<Integer> source, String delimiter, IntFunction<String> function) {
        StringBuilder sb = new StringBuilder();
        String before = "";
        for (int elem : walk(source)) {
            sb.append(before);
            sb.append(function.apply(elem));
            before = delimiter;
        }
        return sb.toString();
    }

    /**
     * <p>Implements {@code core.type List.join()}.
     * </p>
     * @param source walked as {@link #walk(List)} walks it
     * @param delimiter the delimiter inserted between values
     * @param function a function to convert source values to strings
     * @return the combined string
     */
    public static String listJoinDouble(List<Double> source, String delimiter, DoubleFunction<String> function) {
        StringBuilder sb = new StringBuilder();
        String before = "";
        for (double elem : walk(source)) {
            sb.append(before);
            sb.append(function.apply(elem));
            before = delimiter;
        }
        return sb.toString();
    }

    /**
     * <p>Implements {@code core.type Listed.map()}.
     * </p>
     * @param source walked as {@link #walk(List)} walks it
     * @param function converts source values to result values
     * @return the remapped list, with the same length
     * @param <E> the source element type
     * @param <F> the result element type
     */
    public static <E extends @Nullable Object, F extends @Nullable Object> List<F> listMapObjToObj(List<E> source, Function<E, F> function) {
        List<F> result = new ArrayList<>(source.size());
        for (E elem : walk(source)) {
            result.add(function.apply(elem));
        }
        return unmodifiableList(result);
    }

    /**
     * <p>Implements {@code core.type Listed.map()}.
     * </p>
     * @param source walked as {@link #walk(List)} walks it
     * @param function converts source values to result values
     * @return the remapped list, with the same length
     * @param <F> the result element type
     */
    public static <F extends @Nullable Object> List<F> listMapIntToObj(List<Integer> source, IntFunction<F> function) {
        List<F> result = new ArrayList<>(source.size());
        for (int elem : walk(source)) {
            result.add(function.apply(elem));
        }
        return unmodifiableList(result);
    }

    /**
     * <p>Implements {@code core.type Listed.map()}.
     * </p>
     * @param source walked as {@link #walk(List)} walks it
     * @param function converts source values to result values
     * @return the remapped list, with the same length
     * @param <F> the result element type
     */
    public static <F extends @Nullable Object> List<F> listMapDoubleToObj(List<Double> source, DoubleFunction<F> function) {
        List<F> result = new ArrayList<>(source.size());
        for (double elem : walk(source)) {
            result.add(function.apply(elem));
        }
        return unmodifiableList(result);
    }

    /**
     * <p>Implements {@code core.type Listed.map()}.
     * </p>
     * @param source walked as {@link #walk(List)} walks it
     * @param function converts source values to result values
     * @return the remapped list, with the same length
     * @param <E> the source element type
     */
    public static <E extends @Nullable Object> List<Boolean> listMapObjToBool(List<E> source, Predicate<E> function) {
        List<Boolean> result = new ArrayList<>(source.size());
        for (E elem : walk(source)) {
            result.add(function.test(elem));
        }
        return unmodifiableList(result);
    }

    /**
     * <p>Implements {@code core.type Listed.map()}.
     * </p>
     * @param source walked as {@link #walk(List)} walks it
     * @param function converts source values to result values
     * @return the remapped list, with the same length
     */
    public static List<Boolean> listMapIntToBool(List<Integer> source, IntPredicate function) {
        List<Boolean> result = new ArrayList<>(source.size());
        for (int elem : walk(source)) {
            result.add(function.test(elem));
        }
        return unmodifiableList(result);
    }

    /**
     * <p>Implements {@code core.type Listed.map()}.
     * </p>
     * @param source walked as {@link #walk(List)} walks it
     * @param function converts source values to result values
     * @return the remapped list, with the same length
     */
    public static List<Boolean> listMapDoubleToBool(List<Double> source, DoublePredicate function) {
        List<Boolean> result = new ArrayList<>(source.size());
        for (double elem : walk(source)) {
            result.add(function.test(elem));
        }
        return unmodifiableList(result);
    }
    /**
     * <p>Implements {@code core.type Listed.map()}.
     * </p>
     * @param source walked as {@link #walk(List)} walks it
     * @param function converts source values to result values
     * @return the remapped list, with the same length
     * @param <E> the source element type
     */

    public static <E extends @Nullable Object> List<Integer> listMapObjToInt(List<E> source, ToIntFunction<E> function) {
        List<Integer> result = new ArrayList<>(source.size());
        for (E elem : walk(source)) {
            result.add(function.applyAsInt(elem));
        }
        return unmodifiableList(result);
    }
    /**
     * <p>Implements {@code core.type Listed.map()}.
     * </p>
     * @param source walked as {@link #walk(List)} walks it
     * @param function converts source values to result values
     * @return the remapped list, with the same length
     */
    public static List<Integer> listMapIntToInt(List<Integer> source, IntUnaryOperator function) {
        List<Integer> result = new ArrayList<>(source.size());
        for (int elem : walk(source)) {
            result.add(function.applyAsInt(elem));
        }
        return unmodifiableList(result);
    }
    /**
     * <p>Implements {@code core.type Listed.map()}.
     * </p>
     * @param source walked as {@link #walk(List)} walks it
     * @param function converts source values to result values
     * @return the remapped list, with the same length
     */
    public static List<Integer> listMapDoubleToInt(List<Double> source, DoubleToIntFunction function) {
        List<Integer> result = new ArrayList<>(source.size());
        for (double elem : walk(source)) {
            result.add(function.applyAsInt(elem));
        }
        return unmodifiableList(result);
    }

    /**
     * <p>Implements {@code core.type Listed.map()}.
     * </p>
     * @param source walked as {@link #walk(List)} walks it
     * @param function converts source values to result values
     * @return the remapped list, with the same length
     * @param <E> the source element type
     */
    public static <E extends @Nullable Object> List<Double> listMapObjToDouble(List<E> source, ToDoubleFunction<E> function) {
        List<Double> result = new ArrayList<>(source.size());
        for (E elem : walk(source)) {
            result.add(function.applyAsDouble(elem));
        }
        return unmodifiableList(result);
    }
    /**
     * <p>Implements {@code core.type Listed.map()}.
     * </p>
     * @param source walked as {@link #walk(List)} walks it
     * @param function converts source values to result values
     * @return the remapped list, with the same length
     */
    public static List<Double> listMapIntToDouble(List<Integer> source, IntToDoubleFunction function) {
        List<Double> result = new ArrayList<>(source.size());
        for (int elem : walk(source)) {
            result.add(function.applyAsDouble(elem));
        }
        return unmodifiableList(result);
    }

    /**
     * <p>Implements {@code core.type Listed.map()}.
     * </p>
     * @param source walked as {@link #walk(List)} walks it
     * @param function converts source values to result values
     * @return the remapped list, with the same length
     */
    public static List<Double> listMapDoubleToDouble(List<Double> source, DoubleUnaryOperator function) {
        List<Double> result = new ArrayList<>(source.size());
        for (double elem : walk(source)) {
            result.add(function.applyAsDouble(elem));
        }
        return unmodifiableList(result);
    }

    public interface BooleanBiPredicate {
        boolean test(boolean left, boolean right);
    }

    /**
     * The items of a list, for a walk whose callback may change it:
     * item 0, 1, 2, ... while the index is less than the list's size at
     * that moment, for a {@code RandomAccess} list, as every list Temper
     * makes is, so the callback's changes are seen as they happen; else
     * the list's own iterator, whose own rules hold.
     *
     * @param list a Listed instance
     * @return its items, for a walk
     * @param <E> the element type
     */
    static <E extends @Nullable Object> Iterable<E> walk(List<E> list) {
        if (!(list instanceof RandomAccess)) {
            return list;
        }
        return () -> new Iterator<E>() {
            private int index = 0;

            @Override
            public boolean hasNext() {
                return index < list.size();
            }

            @Override
            public E next() {
                if (!hasNext()) {
                    throw new NoSuchElementException();
                }
                return list.get(index++);
            }
        };
    }

    /**
     * The items from {@code index}, none past the end, for
     * {@code core.listedReduceFromIndex()}: a view of a
     * {@code RandomAccess} list that follows its size, as
     * {@link #walk(List)} does, else the list's own {@code subList}. A
     * negative index fails as {@code list.get(index)} does, with an
     * {@code IndexOutOfBoundsException}.
     *
     * @param list a Listed instance
     * @param index where to start
     * @return a view of the items from there
     * @param <E> the element type
     */
    public static <E extends @Nullable Object> List<E> listFrom(List<E> list, int index) {
        if (index < 0 || !(list instanceof RandomAccess)) {
            return list.subList(Math.min(index, list.size()), list.size());
        }
        return new ListFrom<>(list, index);
    }

    /** {@link #listFrom(List, int)}'s view of a {@code RandomAccess} list. */
    private static final class ListFrom<E extends @Nullable Object> extends AbstractList<E> implements RandomAccess {
        private final List<E> list;
        private final int from;

        ListFrom(List<E> list, int from) {
            this.list = list;
            this.from = from;
        }

        @Override
        public E get(int index) {
            return list.get(from + index);
        }

        @Override
        public int size() {
            return Math.max(0, list.size() - from);
        }
    }

    /** <p>Implements {@code core.type Listed.reduce()}.</p> */
    public static boolean listedReduceBool(List<Boolean> source, BooleanBiPredicate reducer) {
        return listedReduceBoolToBool(listFrom(source, 1), listGet(source, 0), reducer);
    }

    /** <p>Implements {@code core.type Listed.reduceFrom()}.</p> */
    public static boolean listedReduceBoolToBool(List<Boolean> source, boolean initial, BooleanBiPredicate reducer) {
        boolean result = initial;
        for (boolean item : walk(source)) {
            result = reducer.test(result, item);
        }
        return result;
    }

    /** <p>Implements {@code core.type Listed.reduce()}.</p> */
    public static double listedReduceDouble(List<Double> source, DoubleBinaryOperator reducer) {
        return listedReduceDoubleToDouble(listFrom(source, 1), listGet(source, 0), reducer);
    }

    /** <p>Implements {@code core.type Listed.reduceFrom()}.</p> */
    public static double listedReduceDoubleToDouble(List<Double> source, double initial, DoubleBinaryOperator reducer) {
        double result = initial;
        for (double item : walk(source)) {
            result = reducer.applyAsDouble(result, item);
        }
        return result;
    }

    /** <p>Implements {@code core.type Listed.reduce()}.</p> */
    public static int listedReduceInt(List<Integer> source, IntBinaryOperator reducer) {
        return listedReduceIntToInt(listFrom(source, 1), listGet(source, 0), reducer);
    }

    /** <p>Implements {@code core.type Listed.reduceFrom()}.</p> */
    public static int listedReduceIntToInt(List<Integer> source, int initial, IntBinaryOperator reducer) {
        int result = initial;
        for (int item : walk(source)) {
            result = reducer.applyAsInt(result, item);
        }
        return result;
    }

    /** <p>Implements {@code core.type Listed.reduce()}.</p> */
    public static <R extends @Nullable Object> R listedReduceObj(List<R> source, BinaryOperator<R> reducer) {
        return listedReduceObjToObj(listFrom(source, 1), listGet(source, 0), reducer);
    }

    /** <p>Implements {@code core.type Listed.reduceFrom()}.</p> */
    public static <R extends @Nullable Object> R listedReduceObjToObj(List<R> source, R initial, BinaryOperator<R> reducer) {
        R result = initial;
        for (R item : walk(source)) {
            result = reducer.apply(result, item);
        }
        return result;
    }

    public interface BoolToDoubleReducer {
        double apply(double reduction, boolean element);
    }

    /** <p>Implements {@code core.type Listed.reduceFrom()}.</p> */
    public static double listedReduceBoolToDouble(List<Boolean> source, double initial, BoolToDoubleReducer reducer) {
        double result = initial;
        for (boolean item : walk(source)) {
            result = reducer.apply(result, item);
        }
        return result;
    }

    public interface BoolToIntReducer {
        int apply(int reduction, boolean element);
    }

    /** <p>Implements {@code core.type Listed.reduceFrom()}.</p> */
    public static int listedReduceBoolToInt(List<Boolean> source, int initial, BoolToIntReducer reducer) {
        int result = initial;
        for (boolean item : walk(source)) {
            result = reducer.apply(result, item);
        }
        return result;
    }

    public interface BoolToObjReducer<R extends @Nullable Object> {
        R apply(R reduction, boolean element);
    }

    /** <p>Implements {@code core.type Listed.reduceFrom()}.</p> */
    public static <R extends @Nullable Object> R listedReduceBoolToObj(List<Boolean> source, R initial, BoolToObjReducer<R> reducer) {
        R result = initial;
        for (boolean item : walk(source)) {
            result = reducer.apply(result, item);
        }
        return result;
    }

    public interface DoubleToBoolReducer {
        boolean apply(boolean reduction, double element);
    }

    /** <p>Implements {@code core.type Listed.reduceFrom()}.</p> */
    public static boolean listedReduceDoubleToBool(List<Double> source, boolean initial, DoubleToBoolReducer reducer) {
        boolean result = initial;
        for (double item : walk(source)) {
            result = reducer.apply(result, item);
        }
        return result;
    }

    public interface DoubleToIntReducer {
        int apply(int reduction, double element);
    }

    /** <p>Implements {@code core.type Listed.reduceFrom()}.</p> */
    public static int listedReduceDoubleToInt(List<Double> source, int initial, DoubleToIntReducer reducer) {
        int result = initial;
        for (double item : walk(source)) {
            result = reducer.apply(result, item);
        }
        return result;
    }

    public interface DoubleToObjReducer<R extends @Nullable Object> {
        R apply(R reduction, double element);
    }

    /** <p>Implements {@code core.type Listed.reduceFrom()}.</p> */
    public static <R extends @Nullable Object> R listedReduceDoubleToObj(List<Double> source, R initial, DoubleToObjReducer<R> reducer) {
        R result = initial;
        for (double item : walk(source)) {
            result = reducer.apply(result, item);
        }
        return result;
    }

    public interface IntToBoolReducer {
        boolean apply(boolean reduction, int element);
    }

    /** <p>Implements {@code core.type Listed.reduceFrom()}.</p> */
    public static boolean listedReduceIntToBool(List<Integer> source, boolean initial, IntToBoolReducer reducer) {
        boolean result = initial;
        for (int item : walk(source)) {
            result = reducer.apply(result, item);
        }
        return result;
    }

    public interface IntToDoubleReducer {
        double apply(double reduction, int element);
    }

    /** <p>Implements {@code core.type Listed.reduceFrom()}.</p> */
    public static double listedReduceIntToDouble(List<Integer> source, double initial, IntToDoubleReducer reducer) {
        double result = initial;
        for (int item : walk(source)) {
            result = reducer.apply(result, item);
        }
        return result;
    }

    public interface IntToObjReducer<R extends @Nullable Object> {
        R apply(R reduction, int element);
    }

    /** <p>Implements {@code core.type Listed.reduceFrom()}.</p> */
    public static <R extends @Nullable Object> R listedReduceIntToObj(List<Integer> source, R initial, IntToObjReducer<R> reducer) {
        R result = initial;
        for (int item : walk(source)) {
            result = reducer.apply(result, item);
        }
        return result;
    }

    public interface ObjToBoolReducer<R extends @Nullable Object> {
        boolean apply(boolean reduction, R element);
    }

    /** <p>Implements {@code core.type Listed.reduceFrom()}.</p> */
    public static <R extends @Nullable Object> boolean listedReduceObjToBool(List<R> source, boolean initial, ObjToBoolReducer<R> reducer) {
        boolean result = initial;
        for (R item : walk(source)) {
            result = reducer.apply(result, item);
        }
        return result;
    }

    public interface ObjToDoubleReducer<R extends @Nullable Object> {
        double apply(double reduction, R element);
    }

    /** <p>Implements {@code core.type Listed.reduceFrom()}.</p> */
    public static <R extends @Nullable Object> double listedReduceObjToDouble(List<R> source, double initial, ObjToDoubleReducer<R> reducer) {
        double result = initial;
        for (R item : walk(source)) {
            result = reducer.apply(result, item);
        }
        return result;
    }

    public interface ObjToIntReducer<R extends @Nullable Object> {
        int apply(int reduction, R element);
    }

    /** <p>Implements {@code core.type Listed.reduceFrom()}.</p> */
    public static <R extends @Nullable Object> int listedReduceObjToInt(List<R> source, int initial, ObjToIntReducer<R> reducer) {
        int result = initial;
        for (R item : walk(source)) {
            result = reducer.apply(result, item);
        }
        return result;
    }

    /**
     * <p>Extract a sublist from a source list. Per Temper semantics, this is a copy rather than a view.
     * </p>
     * @param source walked as {@link #walk(List)} walks it
     * @param startInclusive the starting index, clamped to valid indices
     * @param endExclusive the stopping index, clamped to valid indices
     * @return a slice of the source list
     * @param <E> the list element type
     */
    public static <E extends @Nullable Object> List<E> listSlice(List<E> source, int startInclusive, int endExclusive) {
        int len = source.size();
        int start = clamp(startInclusive, 0, len);
        int end = clamp(endExclusive, start, len);
        int sliceLen = end - start;
        switch(sliceLen) {
            case 0:
                return emptyList();
            case 1:
                return singletonList(source.get(start));
            default:
                return unmodifiableList(new ArrayList<>(source.subList(start, end)));
        }
    }

    /**
     * <p>Return an immutable list for a maybe immutable one, returning just the original if known immutable.
     * </p>
     * @param source to return an immutable list for
     * @return a slice of the source list
     * @param <E> the list element type
     */
    public static <E extends @Nullable Object> List<E> listedToList(List<E> source) {
        if (
            // Check in the order that seems most likely to happen.
            // Technically, an unmodifiable might wrap a modifiable, but not expected from Temper-made lists.
            // And we can only check so far.
            unmodifiableListClass.isInstance(source) ||
                emptyListClass.isInstance(source) ||
                singletonListClass.isInstance(source)
        ) {
            return source;
        } else {
            return listCopyOf(source);
        }
    }

    // For checking instance of private class types.
    @SuppressWarnings("rawtypes")
    private final static Class emptyListClass = emptyList().getClass();
    @SuppressWarnings("rawtypes")
    private final static Class singletonListClass = singletonList(null).getClass();
    @SuppressWarnings("rawtypes")
    private final static Class unmodifiableListClass = unmodifiableList(emptyList()).getClass();

    private static int clamp(int value, int low, int high) {
        if (value < low) {
            return low;
        } else if (value > high) {
            return high;
        } else {
            return value;
        }
    }

    /**
     * std's {@code BitVector.get}: false for a negative index, which
     * {@link BitSet#get} rejects.
     * @param bits the bits
     * @param index the bit's index
     * @return whether the bit is set
     */
    public static boolean bitVectorGet(BitSet bits, int index) {
        return index >= 0 && bits.get(index);
    }

    /**
     * std's {@code BitVector.set}: panics for a negative index, even to
     * set false, as a list's set out of bounds does, where
     * {@link BitSet#set} throws.
     * @param bits the bits
     * @param index the bit's index
     * @param value whether to set the bit
     */
    public static void bitVectorSet(BitSet bits, int index, boolean value) {
        if (index < 0) {
            // For length 0: a bit vector has none.
            throw indexOutOfBounds(index, 0);
        }
        bits.set(index, value);
    }

    /**
     * std's {@code Queue.removeFirst}: panics if empty, where
     * {@link Deque#removeFirst} throws.
     * @param deque a deque instance
     * @return the first element removed from the deque
     * @param <E> the element type
     */
    public static <E extends @Nullable Object> E dequeRemoveFirst(Deque<E> deque) {
        if (deque.isEmpty()) {
            // Panics, as reading a list out of bounds does.
            throw indexOutOfBounds(0, 0);
        }
        return deque.removeFirst();
    }

    /**
     * @param entries a collection of key-value pairs
     * @return a read-only implementation of the Map interface containing the given entries
     * @param <K> the key type
     * @param <V> the value type
     */
    public static <K, V extends @Nullable Object> Map<K, V> mapConstructor(Collection<? extends Map.Entry<K, V>> entries) {
        switch(entries.size()) {
            case 0:
                return emptyMap();
            case 1:
                Map.Entry<K, V> first = entries.iterator().next();
                return singletonMap(first.getKey(), first.getValue());
            default:
                // Unfortunately, the entry set doesn't support addAll.
                Map<K, V> map = new LinkedHashMap<>(mapCalculateCapacity(entries.size()), MAP_LOAD_FACTOR);
                for (Map.Entry<K, V> entry : entries) {
                    map.put(entry.getKey(), entry.getValue());
                }
                return unmodifiableMap(map);
        }
    }

    /**
     * Calculate a capacity to avoid a HashMap resizing. This is similar to the calculation in `putAll` or the
     * `HashMap.newHashMap` function in JDK 19.
     *
     * @param numMappings the expected number of mappings
     * @return initial capacity for HashMap based classes.
     */
    private static int mapCalculateCapacity(int numMappings) {
        return (int) Math.ceil(numMappings / MAP_LOAD_FACTOR);
    }

    private static final float MAP_LOAD_FACTOR = 0.75f;

    /**
     * @param map a Mapped instance
     * @param key the key for the value to retrieve
     * @return the value, possibly null
     * @param <K> the key type
     * @param <V> the value type
     */
    // Null only where the map holds null, which `V` allows; NullAway
    // doesn't follow type arguments' nullness.
    @SuppressWarnings("NullAway")
    public static <K, V extends @Nullable Object> V mappedGet(Map<K, V> map, K key) {
        V value = map.get(key);
        if (value == null && !map.containsKey(key)) {
            throw bubble();
        }
        return value;
    }

    /**
     * @param map a source map
     * @return an immutable list of results
     * @param <K> the key type
     * @param <V> the value type
     */
    public static <K, V extends @Nullable Object> List<Map.Entry<K, V>> mappedToList(Map<K, V> map) {
        ArrayList<Map.Entry<K, V>> list = new ArrayList<>(map.size());
        for (Map.Entry<K, V> entry : map.entrySet()) {
            list.add(new SimpleImmutableEntry<K, V>(entry));
        }
        return listCopyOfTrusted(list);
    }

    /**
     * @param map a source map
     * @return a mutable list of results
     * @param <K> the key type
     * @param <V> the value type
     */
    public static <K, V extends @Nullable Object> ArrayList<Map.Entry<K, V>> mappedToListBuilder(Map<K, V> map) {
        ArrayList<Map.Entry<K, V>> list = new ArrayList<>(map.size());
        for (Map.Entry<K, V> entry : map.entrySet()) {
            list.add(new SimpleImmutableEntry<K, V>(entry));
        }
        return list;
    }


    /**
     * @param map a source map
     * @param fn a function to call on each key and value for result
     * @return an immutable list of results
     * @param <K> the key type
     * @param <V> the value type
     */
    public static <K, V extends @Nullable Object, T extends @Nullable Object> List<T> mappedToListWith(Map<K, V> map, BiFunction<K, V, T> fn) {
        ArrayList<T> list = new ArrayList<>(map.size());
        for (Map.Entry<K, V> entry : map.entrySet()) {
            list.add(fn.apply(entry.getKey(), entry.getValue()));
        }
        return listCopyOfTrusted(list);
    }

    /**
     * @param map a source map
     * @param fn a function to call on each key and value for result
     * @return a mutable list of results
     * @param <K> the key type
     * @param <V> the value type
     */
    public static <K, V extends @Nullable Object, T extends @Nullable Object> ArrayList<T> mappedToListBuilderWith(Map<K, V> map, BiFunction<K, V, T> fn) {
        ArrayList<T> list = new ArrayList<>(map.size());
        for (Map.Entry<K, V> entry : map.entrySet()) {
            list.add(fn.apply(entry.getKey(), entry.getValue()));
        }
        return list;
    }

    /**
     * @param map a source map
     * @param func a consumer to accept each key and value
     * @param <K> the key type
     * @param <V> the value type
     */
    public static <K, V extends @Nullable Object> void mappedForEach(Map<K, V> map, BiConsumer<K, V> func) {
        for (Map.Entry<K, V> entry : map.entrySet()) {
            func.accept(entry.getKey(), entry.getValue());
        }
    }

    /**
     * @param map a source map
     * @return the value that was mapped to the key
     * @param <K> the key type
     * @param <V> the value type
     */
    public static <K, V extends @Nullable Object> V mapBuilderRemove(Map<K, V> map, K key) {
        if(!map.containsKey(key)) {
            throw bubble();
        }
        return map.remove(key);
    }

    /**
     * @param map a source map
     * @return a readonly copy of the map
     * @param <K> the key type
     * @param <V> the value type
     */
    public static <K, V extends @Nullable Object> Map<K, V> mappedToMap(Map<K, V> map) {
        switch(map.size()) {
            case 0:
                return emptyMap();
            case 1:
                Map.Entry<K, V> entry = map.entrySet().iterator().next();
                return singletonMap(entry.getKey(), entry.getValue());
            default:
                return unmodifiableMap(new LinkedHashMap<>(map));
        }
    }

    /** Check equality between a boxed and primitive int with minimal unboxing. */
    public static boolean boxedEq(Integer left, int right) {
        return left != null && left == right;
    }

    /** Check equality between a boxed and primitive double with minimal unboxing. */
    public static boolean boxedEq(Double left, double right) {
        return left != null && Double.doubleToLongBits(left) == Double.doubleToLongBits(right);
    }

    /** Check equality between a boxed and primitive int with minimal unboxing. */
    public static boolean boxedEqRev(int left, Integer right) {
        return right != null && left == right;
    }

    /** Check equality between a boxed and primitive double with minimal unboxing. */
    public static boolean boxedEqRev(double left, Double right) {
        return right != null && Double.doubleToLongBits(left) == Double.doubleToLongBits(right);
    }

    /** Adapts a converted coroutine method reference or lambda to a Generator */
    public static <T extends @Nullable Object> Generator<T> adaptGeneratorFn(Function<Generator<T>, Generator.Result<T>> resultFunction) {
        return new WrapFunctionGenerator<T>(resultFunction);
    }

    /** Adapts a converted coroutine method reference or lambda to a Generator */
    public static <T extends @Nullable Object> Generator<T> safeAdaptGeneratorFn(Function<Generator<T>, Generator.Result<T>> resultFunction) {
        return new WrapFunctionGenerator<T>(resultFunction);
    }

    /**
     * The promise's result, waiting for it if need be.  Waiting inside a
     * turn, for a promise not yet settled, throws instead of deadlocking,
     * since what would settle it may need the turn.
     */
    public static <T extends @Nullable Object> T getPromiseResult(Future<T> future) {
        if (!future.isDone() && TURN.isHeldByCurrentThread()) {
            throw new IllegalStateException(
                "blocking on an unsettled Temper promise inside an async turn"
                    + " would deadlock; await it instead"
            );
        }
        try {
            return future.get();
        } catch (InterruptedException | ExecutionException e) {
            throw new RuntimeException(e);
        }
    }

    // Temper runs one async block at a time and switches only at `await`,
    // as the interpreter and JavaScript do (following Temper PR #532).
    // Every step of every coroutine, whether it is a launch or a resume
    // after a promise settles, is queued on the async runner: by default,
    // one single-threaded executor, or one that `setAsyncRunner` installs.
    // A promise may be completed on any thread (std/net completes them on
    // the common pool, host code anywhere); that only queues the waiter, so
    // `complete` returns before it runs.
    //
    // TURN is held while a step runs, whatever the runner.  The generated
    // main method holds it while module initialization runs top-level code,
    // so that no async block starts until that code is done.
    //
    // Generated code calls only the entry points (runAsync, awakeUpon, and
    // beginTopLevel and endTopLevel), never the queue, so the queue stays
    // swappable: one queue per isolate or actor, many on a thread pool,
    // would make today's single queue the one-isolate case.

    private static final ReentrantLock TURN = new ReentrantLock();
    private static final Object STEPS_LOCK = new Object();
    /** Guarded by STEPS_LOCK. */
    private static long stepsScheduled = 0;
    /** Guarded by STEPS_LOCK. */
    private static long stepsFinished = 0;
    /**
     * One worker at most, so steps run in order and never overlap.  The worker
     * exits when idle, so that a host which joins the threads a program
     * started, as `mvn exec:java` does for fifteen seconds, need not wait.
     */
    private static final ThreadPoolExecutor SCHEDULER;
    static {
        SCHEDULER = new ThreadPoolExecutor(
            1, 1, 100L, TimeUnit.MILLISECONDS, new LinkedBlockingQueue<>(),
            runnable -> {
                Thread thread = new Thread(runnable, "temper-async");
                thread.setDaemon(true);
                return thread;
            }
        );
        SCHEDULER.allowCoreThreadTimeOut(true);
    }
    private static volatile Executor runner = SCHEDULER;

    /**
     * Runs later async steps on {@code executor}, or on the default
     * {@code temper-async} thread if null.  Each step takes the turn, so
     * steps never overlap whatever the executor, but only an executor that
     * runs them one at a time in order keeps their order.
     */
    public static void setAsyncRunner(@Nullable Executor executor) {
        runner = executor != null ? executor : SCHEDULER;
    }

    private static void schedule(Runnable step) {
        synchronized (STEPS_LOCK) {
            stepsScheduled += 1;
        }
        runner.execute(
            () -> {
                TURN.lock();
                try {
                    step.run();
                } catch (Throwable e) {
                    // Report it, as an uncaught exception on a pool thread
                    // would be, but keep the scheduler thread for the others.
                    Thread thread = Thread.currentThread();
                    thread.getUncaughtExceptionHandler().uncaughtException(thread, e);
                } finally {
                    TURN.unlock();
                    synchronized (STEPS_LOCK) {
                        stepsFinished += 1;
                        STEPS_LOCK.notifyAll();
                    }
                }
            }
        );
    }

    /**
     * Queues the first step of an async block.
     *
     * If the generator uses Temper await, then it will reschedule itself when
     * a promise it's waiting on completes to deal with the resolution.
     */
    public static void runAsync(Supplier<Generator<Optional<? super Object>>> generatorSupplier) {
        Generator<Optional<? super Object>> generator = generatorSupplier.get();
        schedule(generator::get);
    }

    /**
     * Queues the next step of an awaiting coroutine once the promise settles.
     * Runs nothing inline, even if the promise has already settled.
     */
    public static void awakeUpon(CompletableFuture<?> promise, Generator<?> generator) {
        promise.whenComplete((ignoredResult, ignoredThrowable) -> schedule(generator::get));
    }

    /**
     * Called from a main method before it runs module top-level code.
     * Async blocks launched by that code wait for {@link #endTopLevel}.
     */
    public static void beginTopLevel() {
        TURN.lock();
    }

    /** Lets async blocks run after {@link #beginTopLevel}. */
    public static void endTopLevel() {
        TURN.unlock();
    }

    /**
     * Called from main method to wait for tasks,
     * like those scheduled via {@link #runAsync}, complete.
     *
     * Returns when no async step is queued or running and the common pool,
     * where std/net does its I/O, is quiescent, or after ten seconds.
     */
    public static void waitUntilTasksComplete() {
        ForkJoinPool commonPool = ForkJoinPool.commonPool();
        // This timeout is sufficient for functional tests.
        // If a long running main method needs more time, it should
        // negotiate promises for termination with the tasks it spawns.
        long deadline = System.nanoTime() + TimeUnit.SECONDS.toNanos(10L);
        while (true) {
            long scheduledBefore;
            long finishedBefore;
            synchronized (STEPS_LOCK) {
                while (stepsFinished != stepsScheduled) {
                    long remaining = deadline - System.nanoTime();
                    if (remaining <= 0) {
                        return;
                    }
                    try {
                        TimeUnit.NANOSECONDS.timedWait(STEPS_LOCK, remaining);
                    } catch (InterruptedException e) {
                        Thread.currentThread().interrupt();
                        return;
                    }
                }
                scheduledBefore = stepsScheduled;
                finishedBefore = stepsFinished;
            }
            long remaining = deadline - System.nanoTime();
            if (remaining <= 0) {
                return;
            }
            boolean poolQuiet = commonPool.awaitQuiescence(remaining, TimeUnit.NANOSECONDS);
            synchronized (STEPS_LOCK) {
                // Done only if nothing was scheduled or ran meanwhile.
                if (poolQuiet && stepsScheduled == scheduledBefore && stepsFinished == finishedBefore) {
                    return;
                }
            }
        }
    }

    public static final class BytesBuilder {
        private byte[] bytes = new byte[16];
        private int length = 0;

        public int length() {
            return length;
        }

        public void append(byte[] more) {
            int at = reserve(more.length);
            System.arraycopy(more, 0, bytes, at, more.length);
        }

        public byte[] toByteArray() {
            return Arrays.copyOf(bytes, length);
        }

        private int reserve(int size) {
            int at = length;
            int need = at + size;
            if (need > bytes.length) {
                bytes = Arrays.copyOf(bytes, Math.max(need, bytes.length * 2));
            }
            length = need;
            return at;
        }
    }

    private static void checkSpan(int length, int offset, int size) {
        if (offset < 0) {
            throw indexOutOfBounds(offset, length);
        }
        if (offset > length - size) {
            throw indexOutOfBounds(Math.max(offset, length), length);
        }
    }

    private static AssertionError outOfRange(long value, String width) {
        return new AssertionError("value " + value + " out of range for " + width);
    }

    private static int u8(byte[] b, int at) {
        return b[at] & 0xFF;
    }

    private static int u16Be(byte[] b, int at) {
        return u8(b, at) << 8 | u8(b, at + 1);
    }

    private static int u16Le(byte[] b, int at) {
        return u8(b, at) | u8(b, at + 1) << 8;
    }

    private static int i32Be(byte[] b, int at) {
        return u8(b, at) << 24 | u8(b, at + 1) << 16 | u8(b, at + 2) << 8 | u8(b, at + 3);
    }

    private static int i32Le(byte[] b, int at) {
        return u8(b, at) | u8(b, at + 1) << 8 | u8(b, at + 2) << 16 | u8(b, at + 3) << 24;
    }

    private static long i64Be(byte[] b, int at) {
        return (long) i32Be(b, at) << 32 | i32Be(b, at + 4) & 0xFFFF_FFFFL;
    }

    private static void writeBits(byte[] b, int at, long v, int size, boolean little) {
        if (little) {
            for (int i = 0; i < size; i += 1) {
                b[at + i] = (byte) (v >>> (8 * i));
            }
        } else {
            for (int i = 0; i < size; i += 1) {
                b[at + i] = (byte) (v >>> (8 * (size - 1 - i)));
            }
        }
    }

    private static long checked(long value, long low, long high, String width) {
        if (value < low || value > high) {
            throw outOfRange(value, width);
        }
        return value;
    }

    public static int float64ToFloat32Bits(double value) {
        if (Double.isNaN(value)) {
            return 0x7FC0_0000;
        }
        return Float.floatToRawIntBits((float) value);
    }

    public static double float64FromFloat32Bits(int bits) {
        return Float.intBitsToFloat(bits);
    }

    public static double float64RoundToFloat32(double value) {
        return (float) value;
    }

    private static long f32Bits(double value) {
        return float64ToFloat32Bits(value) & 0xFFFF_FFFFL;
    }

    private static void append(BytesBuilder bb, long bits, int size, boolean little) {
        int at = bb.reserve(size);
        writeBits(bb.bytes, at, bits, size, little);
    }

    public static int bytesLength(byte[] b) {
        return b.length;
    }

    public static int bytesGet(byte[] b, int index) {
        checkSpan(b.length, index, 1);
        return u8(b, index);
    }

    public static int bytesGetI8(byte[] b, int offset) {
        checkSpan(b.length, offset, 1);
        return b[offset];
    }

    public static int bytesGetU16Be(byte[] b, int offset) {
        checkSpan(b.length, offset, 2);
        return u16Be(b, offset);
    }

    public static int bytesGetU16Le(byte[] b, int offset) {
        checkSpan(b.length, offset, 2);
        return u16Le(b, offset);
    }

    public static int bytesGetI16Be(byte[] b, int offset) {
        checkSpan(b.length, offset, 2);
        return (short) u16Be(b, offset);
    }

    public static int bytesGetI16Le(byte[] b, int offset) {
        checkSpan(b.length, offset, 2);
        return (short) u16Le(b, offset);
    }

    public static int bytesGetI32Be(byte[] b, int offset) {
        checkSpan(b.length, offset, 4);
        return i32Be(b, offset);
    }

    public static int bytesGetI32Le(byte[] b, int offset) {
        checkSpan(b.length, offset, 4);
        return i32Le(b, offset);
    }

    public static long bytesGetU32Be(byte[] b, int offset) {
        return bytesGetI32Be(b, offset) & 0xFFFF_FFFFL;
    }

    public static long bytesGetU32Le(byte[] b, int offset) {
        return bytesGetI32Le(b, offset) & 0xFFFF_FFFFL;
    }

    public static long bytesGetI64Be(byte[] b, int offset) {
        checkSpan(b.length, offset, 8);
        return i64Be(b, offset);
    }

    public static long bytesGetI64Le(byte[] b, int offset) {
        checkSpan(b.length, offset, 8);
        return Long.reverseBytes(i64Be(b, offset));
    }

    public static double bytesGetF32Be(byte[] b, int offset) {
        return Float.intBitsToFloat(bytesGetI32Be(b, offset));
    }

    public static double bytesGetF32Le(byte[] b, int offset) {
        return Float.intBitsToFloat(bytesGetI32Le(b, offset));
    }

    public static double bytesGetF64Be(byte[] b, int offset) {
        return Double.longBitsToDouble(bytesGetI64Be(b, offset));
    }

    public static double bytesGetF64Le(byte[] b, int offset) {
        return Double.longBitsToDouble(bytesGetI64Le(b, offset));
    }

    public static byte[] bytesSlice(byte[] b, int begin, int end) {
        int length = b.length;
        begin = Math.min(Math.max(begin, 0), length);
        end = Math.max(begin, Math.min(Math.max(end, 0), length));
        return Arrays.copyOfRange(b, begin, end);
    }

    public static byte[] bytesConcat(List<byte[]> parts) {
        int total = 0;
        for (byte[] part : parts) {
            total += part.length;
        }
        byte[] out = new byte[total];
        int at = 0;
        for (byte[] part : parts) {
            System.arraycopy(part, 0, out, at, part.length);
            at += part.length;
        }
        return out;
    }

    public static boolean bytesEq(byte[] a, byte[] b) {
        return Arrays.equals(a, b);
    }

    public static BytesBuilder bytesBuilderConstructor() {
        return new BytesBuilder();
    }

    public static void bytesBuilderAppend(BytesBuilder bb, byte[] b) {
        bb.append(b);
    }

    public static void bytesBuilderAppendUtf8(BytesBuilder bb, String s) {
        bb.append(stringToUtf8(s));
    }

    public static byte[] bytesBuilderToBytes(BytesBuilder bb) {
        return bb.toByteArray();
    }

    public static void bytesBuilderAppendU8(BytesBuilder bb, int value) {
        append(bb, checked(value, 0, 0xFF, "u8"), 1, false);
    }

    public static void bytesBuilderAppendI8(BytesBuilder bb, int value) {
        append(bb, checked(value, -0x80, 0x7F, "i8"), 1, false);
    }

    public static void bytesBuilderAppendU16Be(BytesBuilder bb, int value) {
        append(bb, checked(value, 0, 0xFFFF, "u16"), 2, false);
    }

    public static void bytesBuilderAppendU16Le(BytesBuilder bb, int value) {
        append(bb, checked(value, 0, 0xFFFF, "u16"), 2, true);
    }

    public static void bytesBuilderAppendI16Be(BytesBuilder bb, int value) {
        append(bb, checked(value, -0x8000, 0x7FFF, "i16"), 2, false);
    }

    public static void bytesBuilderAppendI16Le(BytesBuilder bb, int value) {
        append(bb, checked(value, -0x8000, 0x7FFF, "i16"), 2, true);
    }

    public static void bytesBuilderAppendI32Be(BytesBuilder bb, int value) {
        append(bb, value, 4, false);
    }

    public static void bytesBuilderAppendI32Le(BytesBuilder bb, int value) {
        append(bb, value, 4, true);
    }

    public static void bytesBuilderAppendU32Be(BytesBuilder bb, long value) {
        append(bb, checked(value, 0, 0xFFFF_FFFFL, "u32"), 4, false);
    }

    public static void bytesBuilderAppendU32Le(BytesBuilder bb, long value) {
        append(bb, checked(value, 0, 0xFFFF_FFFFL, "u32"), 4, true);
    }

    public static void bytesBuilderAppendI64Be(BytesBuilder bb, long value) {
        append(bb, value, 8, false);
    }

    public static void bytesBuilderAppendI64Le(BytesBuilder bb, long value) {
        append(bb, value, 8, true);
    }

    public static void bytesBuilderAppendF32Be(BytesBuilder bb, double value) {
        append(bb, f32Bits(value), 4, false);
    }

    public static void bytesBuilderAppendF32Le(BytesBuilder bb, double value) {
        append(bb, f32Bits(value), 4, true);
    }

    public static void bytesBuilderAppendF64Be(BytesBuilder bb, double value) {
        append(bb, Double.doubleToLongBits(value), 8, false);
    }

    public static void bytesBuilderAppendF64Le(BytesBuilder bb, double value) {
        append(bb, Double.doubleToLongBits(value), 8, true);
    }

    public static void bytesBuilderSetU8(BytesBuilder bb, int offset, int value) {
        checkSpan(bb.length, offset, 1);
        writeBits(bb.bytes, offset, checked(value, 0, 0xFF, "u8"), 1, false);
    }

    public static void bytesBuilderSetI8(BytesBuilder bb, int offset, int value) {
        checkSpan(bb.length, offset, 1);
        writeBits(bb.bytes, offset, checked(value, -0x80, 0x7F, "i8"), 1, false);
    }

    public static void bytesBuilderSetU16Be(BytesBuilder bb, int offset, int value) {
        checkSpan(bb.length, offset, 2);
        writeBits(bb.bytes, offset, checked(value, 0, 0xFFFF, "u16"), 2, false);
    }

    public static void bytesBuilderSetU16Le(BytesBuilder bb, int offset, int value) {
        checkSpan(bb.length, offset, 2);
        writeBits(bb.bytes, offset, checked(value, 0, 0xFFFF, "u16"), 2, true);
    }

    public static void bytesBuilderSetI16Be(BytesBuilder bb, int offset, int value) {
        checkSpan(bb.length, offset, 2);
        writeBits(bb.bytes, offset, checked(value, -0x8000, 0x7FFF, "i16"), 2, false);
    }

    public static void bytesBuilderSetI16Le(BytesBuilder bb, int offset, int value) {
        checkSpan(bb.length, offset, 2);
        writeBits(bb.bytes, offset, checked(value, -0x8000, 0x7FFF, "i16"), 2, true);
    }

    public static void bytesBuilderSetI32Be(BytesBuilder bb, int offset, int value) {
        checkSpan(bb.length, offset, 4);
        writeBits(bb.bytes, offset, value, 4, false);
    }

    public static void bytesBuilderSetI32Le(BytesBuilder bb, int offset, int value) {
        checkSpan(bb.length, offset, 4);
        writeBits(bb.bytes, offset, value, 4, true);
    }

    public static void bytesBuilderSetU32Be(BytesBuilder bb, int offset, long value) {
        checkSpan(bb.length, offset, 4);
        writeBits(bb.bytes, offset, checked(value, 0, 0xFFFF_FFFFL, "u32"), 4, false);
    }

    public static void bytesBuilderSetU32Le(BytesBuilder bb, int offset, long value) {
        checkSpan(bb.length, offset, 4);
        writeBits(bb.bytes, offset, checked(value, 0, 0xFFFF_FFFFL, "u32"), 4, true);
    }

    public static void bytesBuilderSetI64Be(BytesBuilder bb, int offset, long value) {
        checkSpan(bb.length, offset, 8);
        writeBits(bb.bytes, offset, value, 8, false);
    }

    public static void bytesBuilderSetI64Le(BytesBuilder bb, int offset, long value) {
        checkSpan(bb.length, offset, 8);
        writeBits(bb.bytes, offset, value, 8, true);
    }

    public static void bytesBuilderSetF32Be(BytesBuilder bb, int offset, double value) {
        checkSpan(bb.length, offset, 4);
        writeBits(bb.bytes, offset, f32Bits(value), 4, false);
    }

    public static void bytesBuilderSetF32Le(BytesBuilder bb, int offset, double value) {
        checkSpan(bb.length, offset, 4);
        writeBits(bb.bytes, offset, f32Bits(value), 4, true);
    }

    public static void bytesBuilderSetF64Be(BytesBuilder bb, int offset, double value) {
        checkSpan(bb.length, offset, 8);
        writeBits(bb.bytes, offset, Double.doubleToLongBits(value), 8, false);
    }

    public static void bytesBuilderSetF64Le(BytesBuilder bb, int offset, double value) {
        checkSpan(bb.length, offset, 8);
        writeBits(bb.bytes, offset, Double.doubleToLongBits(value), 8, true);
    }

    public static byte[] stringToUtf8(String s) {
        int n = s.length();
        char[] chars = null;
        for (int i = 0; i < n; i += 1) {
            char c = s.charAt(i);
            if (Character.isHighSurrogate(c) && i + 1 < n && Character.isLowSurrogate(s.charAt(i + 1))) {
                i += 1;
            } else if (Character.isSurrogate(c)) {
                if (chars == null) {
                    chars = s.toCharArray();
                }
                chars[i] = '\uFFFD';
            }
        }
        if (chars == null) {
            return s.getBytes(StandardCharsets.UTF_8);
        }
        return new String(chars).getBytes(StandardCharsets.UTF_8);
    }

    public static String stringFromUtf8(byte[] b) {
        try {
            return StandardCharsets.UTF_8.newDecoder().decode(ByteBuffer.wrap(b)).toString();
        } catch (CharacterCodingException e) {
            throw bubble();
        }
    }

    public static String fromValidUtf8(byte[] b, int begin, int end) {
        return new String(b, begin, end - begin, StandardCharsets.UTF_8);
    }
}

final class WrapFunctionGenerator<T extends @Nullable Object> extends Generator<T> {
    private final Function<Generator<T>, Generator.Result<T>> resultFunction;
    WrapFunctionGenerator(Function<Generator<T>, Generator.Result<T>> resultFunction) {
        this.resultFunction = resultFunction;
    }

    @Override
    public Generator.Result<T> getNext() {
        return resultFunction.apply(this);
    }

    // TODO: reimplement close() to cause the converted coroutine to throw internally.
}
