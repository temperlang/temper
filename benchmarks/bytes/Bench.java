package bench;

import bytesbench.BytesbenchGlobal;
import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.nio.charset.CharacterCodingException;
import java.nio.charset.CharsetDecoder;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.Base64;
import java.util.HexFormat;
import java.util.List;
import java.util.Objects;
import java.util.function.Supplier;

/**
 * Times the generated `bytes` benchmarks against hand-written Java doing
 * the same work, for temper-be-java's `bytes_benchmarks` test, as
 * bench.mjs does for JavaScript: a warm-up run of each side that checks
 * both give the same value, then 9 rounds, alternating which side goes
 * first, and each side's median.
 */
public final class Bench {
    private Bench() {}

    static final int ROUNDS = 9;
    static final int SIZE = 1 << 20;
    static final int RECORDS = SIZE / 7;
    static final int F32S = SIZE / 4;

    record Workload(String name, Supplier<Object> temper, Supplier<Object> hand) {}

    static int handSumI32Le(byte[] b) {
        ByteBuffer buffer = ByteBuffer.wrap(b).order(ByteOrder.LITTLE_ENDIAN);
        int sum = 0;
        for (int i = 0; i + 3 < b.length; i += 4) {
            sum += buffer.getInt(i);
        }
        return sum;
    }

    static long handSumU32Le(byte[] b) {
        ByteBuffer buffer = ByteBuffer.wrap(b).order(ByteOrder.LITTLE_ENDIAN);
        long sum = 0;
        for (int i = 0; i + 3 < b.length; i += 4) {
            sum += Integer.toUnsignedLong(buffer.getInt(i));
        }
        return sum;
    }

    static byte[] handBuildRecords(int count) {
        ByteBuffer out = ByteBuffer.allocate(count * 7);
        for (int i = 0; i < count; i++) {
            out.put((byte) i);
            out.order(ByteOrder.BIG_ENDIAN).putShort((short) i);
            out.order(ByteOrder.LITTLE_ENDIAN).putInt(i);
        }
        return out.array();
    }

    static byte[] handBuildF32s(int count) {
        ByteBuffer out = ByteBuffer.allocate(count * 4).order(ByteOrder.LITTLE_ENDIAN);
        for (int i = 0; i < count; i++) {
            out.putFloat((float) (i * 0.1));
        }
        return out.array();
    }

    static int handUtf8RoundTrips(String text, int times) {
        CharsetDecoder strict = StandardCharsets.UTF_8.newDecoder();
        int total = 0;
        for (int i = 0; i < times; i++) {
            try {
                String back = strict.decode(ByteBuffer.wrap(text.getBytes(StandardCharsets.UTF_8))).toString();
                total += back.getBytes(StandardCharsets.UTF_8).length;
            } catch (CharacterCodingException e) {
                throw new IllegalStateException(e);
            }
        }
        return total;
    }

    static boolean same(Object a, Object b) {
        if (a instanceof byte[] x && b instanceof byte[] y) {
            return Arrays.equals(x, y);
        }
        return Objects.equals(a, b);
    }

    static double ms(Supplier<Object> f) {
        long start = System.nanoTime();
        f.get();
        return (System.nanoTime() - start) / 1e6;
    }

    static double median(List<Double> xs) {
        List<Double> sorted = new ArrayList<>(xs);
        sorted.sort(null);
        return sorted.get(sorted.size() / 2);
    }

    static String shown(List<Double> xs) {
        List<String> parts = new ArrayList<>();
        for (double x : xs) {
            parts.add(String.format("%.2f", x));
        }
        return String.join(" ", parts);
    }

    public static void main(String[] args) {
        byte[] input = new byte[SIZE];
        for (int i = 0; i < SIZE; i++) {
            input[i] = (byte) (i * 31 + 7);
        }
        String text = "Temper é€😀 ".repeat(4096);
        byte[] valid = "Temper é€😀 ".repeat(61680).getBytes(StandardCharsets.UTF_8);
        // Every fourth byte 0xFF, which no UTF-8 has, so each is one
        // U+FFFD in every decoder.
        byte[] invalid = new byte[SIZE];
        for (int i = 0; i < SIZE; i++) {
            if (i % 4 == 3) {
                invalid[i] = (byte) 0xFF;
            } else {
                invalid[i] = (byte) (0x41 + i % 26);
            }
        }
        HexFormat hex = HexFormat.of();
        List<Workload> workloads = List.of(
            new Workload("typed reads, i32", () -> BytesbenchGlobal.sumI32Le(input), () -> handSumI32Le(input)),
            new Workload("typed reads, u32", () -> BytesbenchGlobal.sumU32Le(input), () -> handSumU32Le(input)),
            new Workload("an export that only reads 1 MiB", () -> BytesbenchGlobal.lengthOf(input), () -> input.length),
            new Workload("an export that stores 1 MiB", () -> BytesbenchGlobal.storeLength(input), () -> input.length),
            new Workload("builder appends", () -> BytesbenchGlobal.buildRecords(RECORDS), () -> handBuildRecords(RECORDS)),
            new Workload("f32 appends", () -> BytesbenchGlobal.buildFloats(F32S), () -> handBuildF32s(F32S)),
            new Workload("utf-8 round trips", () -> BytesbenchGlobal.utf8RoundTrips(text, 64), () -> handUtf8RoundTrips(text, 64)),
            new Workload("lossy decode, 1 MiB valid", () -> BytesbenchGlobal.decodeLossy(valid), () -> new String(valid, StandardCharsets.UTF_8)),
            new Workload("lossy decode, 1 MiB 25% invalid", () -> BytesbenchGlobal.decodeLossy(invalid), () -> new String(invalid, StandardCharsets.UTF_8)),
            new Workload("hex round trip, 1 MiB", () -> BytesbenchGlobal.hexRoundTrip(input), () -> hex.parseHex(hex.formatHex(input)).length),
            new Workload("base64 round trip, 1 MiB", () -> BytesbenchGlobal.base64RoundTrip(input), () -> Base64.getDecoder().decode(Base64.getEncoder().encodeToString(input)).length)
        );
        for (Workload w : workloads) {
            Object a = w.temper().get();
            Object b = w.hand().get();
            if (!same(a, b)) {
                throw new IllegalStateException(w.name() + ": Temper and hand-written values differ");
            }
            List<Double> temperTimes = new ArrayList<>();
            List<Double> handTimes = new ArrayList<>();
            for (int round = 0; round < ROUNDS; round++) {
                if (round % 2 == 0) {
                    temperTimes.add(ms(w.temper()));
                    handTimes.add(ms(w.hand()));
                } else {
                    handTimes.add(ms(w.hand()));
                    temperTimes.add(ms(w.temper()));
                }
            }
            double t = median(temperTimes);
            double h = median(handTimes);
            System.out.println(w.name() + ": temper ms " + shown(temperTimes));
            System.out.println(w.name() + ": hand ms " + shown(handTimes));
            System.out.println(String.format("%s: median temper %.2f hand %.2f ratio %.2f", w.name(), t, h, t / h));
        }
    }
}
