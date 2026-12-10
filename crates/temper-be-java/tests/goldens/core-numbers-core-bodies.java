package core_numbers;

import java.util.List;
import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.Console;

public final class CoreNumbersGlobal {
    private CoreNumbersGlobal() {}

    static final List<Integer> digits;

    static double float64FromFloat32Bits(int bits) {
        int exponent = (bits >> 23) & 255;
        double fraction = (double) (bits & 8388607);
        double magnitude = Double.POSITIVE_INFINITY;
        if (exponent == 255 && Double.compare(fraction, 0.0) != 0) {
            return Double.NaN;
        }
        if (exponent != 255) {
            double p1 = 2.0;
            double p2 = p1 * p1;
            double p4 = p2 * p2;
            double p8 = p4 * p4;
            double p16 = p8 * p8;
            double p32 = p16 * p16;
            double p64 = p32 * p32;
            double p128 = p64 * p64;
            double h1 = 0.5;
            double h4 = h1 * h1 * h1 * h1;
            double h16 = h4 * h4 * h4 * h4;
            double h128 = h16 * h16 * h16 * h16 * h16 * h16 * h16 * h16;
            int scale = exponent;
            magnitude = fraction;
            if (exponent != 0) {
                magnitude = fraction + p16 * p4 * p2 * p1;
                scale = scale - 1;
            }
            magnitude = magnitude * (h128 * h16 * h4 * h1);
            if (scale >= 128) {
                magnitude = magnitude * p128;
                scale = scale - 128;
            }
            if (scale >= 64) {
                magnitude = magnitude * p64;
                scale = scale - 64;
            }
            if (scale >= 32) {
                magnitude = magnitude * p32;
                scale = scale - 32;
            }
            if (scale >= 16) {
                magnitude = magnitude * p16;
                scale = scale - 16;
            }
            if (scale >= 8) {
                magnitude = magnitude * p8;
                scale = scale - 8;
            }
            if (scale >= 4) {
                magnitude = magnitude * p4;
                scale = scale - 4;
            }
            if (scale >= 2) {
                magnitude = magnitude * p2;
                scale = scale - 2;
            }
            if (scale >= 1) {
                magnitude = magnitude * p1;
            }
        }
        if (bits < 0) {
            return -magnitude;
        } else {
            return magnitude;
        }
    }

    static int float64ToFloat32Bits(double float64) {
        if (Double.compare(float64, Double.NaN) == 0) {
            return 2143289344;
        }
        int sign = 0;
        double a = float64;
        if (Double.compare(a, 0.0) < 0) {
            sign = -2147483647 - 1;
            a = -a;
        }
        double p1 = 2.0;
        double p2 = p1 * p1;
        double p4 = p2 * p2;
        double p8 = p4 * p4;
        double p16 = p8 * p8;
        double p32 = p16 * p16;
        double p64 = p32 * p32;
        double p128 = p64 * p64;
        if (Double.compare(a, p128) >= 0) {
            return sign | 2139095040;
        }
        double whole = p32 * p16 * p4;
        if (Double.compare(a * p128, p2) < 0) {
            double units = a * p128 * p16 * p4 * p1;
            return sign | (int) (units + whole - whole);
        }
        double h1 = 0.5;
        double h2 = h1 * h1;
        double h4 = h2 * h2;
        double h8 = h4 * h4;
        double h16 = h8 * h8;
        double h32 = h16 * h16;
        double h64 = h32 * h32;
        double h128 = h64 * h64;
        double m = a * p128 * h2;
        double exponent = -126.0;
        if (Double.compare(m, p128) >= 0) {
            m = m * h128;
            exponent = exponent + 128.0;
        }
        if (Double.compare(m, p64) >= 0) {
            m = m * h64;
            exponent = exponent + 64.0;
        }
        if (Double.compare(m, p32) >= 0) {
            m = m * h32;
            exponent = exponent + 32.0;
        }
        if (Double.compare(m, p16) >= 0) {
            m = m * h16;
            exponent = exponent + 16.0;
        }
        if (Double.compare(m, p8) >= 0) {
            m = m * h8;
            exponent = exponent + 8.0;
        }
        if (Double.compare(m, p4) >= 0) {
            m = m * h4;
            exponent = exponent + 4.0;
        }
        if (Double.compare(m, p2) >= 0) {
            m = m * h2;
            exponent = exponent + 2.0;
        }
        if (Double.compare(m, p1) >= 0) {
            m = m * h1;
            exponent = exponent + 1.0;
        }
        double unit = p16 * p4 * p2 * p1;
        double significand = m * unit + whole - whole;
        return sign | (int) ((exponent + 126.0) * unit + significand);
    }

    static double float64RoundToFloat32(double float64) {
        return float64FromFloat32Bits(float64ToFloat32Bits(float64));
    }

    static int from(int index) {
        return Core.listedReduceIntToInt(Core.listFrom(digits, index), 100, (s, n) -> s * 10 + n);
    }

    static String bitsHex(double x) {
        return Long.toString(Double.doubleToLongBits(x), 16);
    }

    static boolean backFromBits(double x) {
        return Double.compare(Double.longBitsToDouble(Double.doubleToLongBits(x)), x) == 0;
    }

    static {
        Console console = Core.getConsole(Logger.getLogger("core_numbers"));
        int one = 1;
        int big = 2147483647 * one;
        int small = -2147483648 * one;
        console.log((big + 1) + " " + (small - 1) + " " + (one + 1) + " " + (one - 1) + " " + (small + 1) + " " + (big - 1));
        long one64 = (long) one;
        long big64 = 9223372036854775807L * one64;
        long small64 = -big64 - one64;
        console.log(Long.toString(big64 + 1L) + " " + Long.toString(small64 - 1L) + " " + Long.toString(one64 - 1L));
        console.log(Long.toString(big64 * (one64 + one64)) + " " + Long.toString(small64 - one64) + " " + Long.toString(small64 * small64));
        int zero = one - one;
        console.log(Integer.signum(big) + " " + Integer.signum(small) + " " + Integer.signum(zero) + " " + Integer.signum(one) + " " + Integer.signum(zero - one) + " " + Integer.signum(small + 1));
        digits = List.<Integer>of(1, 2, 3);
        console.log(from(0) + " " + from(1) + " " + from(3) + " " + from(7));
        double inf = 1e308 * 10.0;
        double nan = inf - inf;
        double ninf = 0.0 - inf;
        console.log(Core.float64Near(nan, nan) + " " + Core.float64Near(inf, inf) + " " + Core.float64Near(ninf, ninf) + " " + Core.float64Near(nan, 1.0) + " " + Core.float64Near(1.0, nan));
        console.log(Core.float64Near(inf, 1.0) + " " + Core.float64Near(inf, ninf) + " " + Core.float64Near(inf, 1.0, 0.0, 0.0) + " " + Core.float64Near(inf, inf, 0.0, 0.0) + " " + Core.float64Near(inf, 1.0, 1.0, inf) + " " + Core.float64Near(1.0, ninf, 1.0, inf));
        console.log(Core.float64Near(1.0, 1.5, nan, 1.0) + " " + Core.float64Near(1.0, 1.5, 1.0, nan) + " " + Core.float64Near(1.0, 1.0, nan, nan) + " " + Core.float64Near(-0.0, 0.0, 0.0, 0.0));
        console.log(Core.float64Near(1.0, 1.0 + 1e-10) + " " + Core.float64Near(1.0, 1.1) + " " + Core.float64Near(1.0, 1.1, 0.2) + " " + Core.float64Near(0.0, 1e-300, 1e-9, 1e-12));
        console.log((Double.compare(Math.max(nan, 1.0), nan) == 0) + " " + (Double.compare(Math.max(1.0, nan), nan) == 0) + " " + (Double.compare(Math.min(nan, 1.0), nan) == 0) + " " + (Double.compare(Math.min(1.0, nan), nan) == 0));
        List<Double> bitsOf = List.<Double>of(1.5, -0.0, Math.pow(2.0, -1074.0), inf);
        console.log(Core.listJoinDouble(bitsOf, " ", x -> bitsHex(x)));
        console.log(Core.listJoinDouble(bitsOf, " ", x -> Boolean.toString(backFromBits(x))));
        double read32 = float64FromFloat32Bits(1051372203);
        double rounded32 = float64RoundToFloat32(0.3333333333333333);
        console.log(bitsHex(read32) + " " + bitsHex(rounded32));
        console.log(bitsHex(nan));
        console.log(Integer.toString(Core.listedReduceIntToInt(Core.listFrom(digits, -1), 0, (s, n) -> s + 1)));
    }
}
