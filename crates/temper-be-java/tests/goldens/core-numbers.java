package core_numbers;

import java.util.List;
import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.Console;

public final class CoreNumbersGlobal {
    private CoreNumbersGlobal() {}

    static final List<Integer> digits;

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
        double read32 = Core.float64FromFloat32Bits(1051372203);
        double rounded32 = Core.float64RoundToFloat32(0.3333333333333333);
        console.log(bitsHex(read32) + " " + bitsHex(rounded32));
        console.log(bitsHex(nan));
        console.log(Integer.toString(Core.listedReduceIntToInt(Core.listFrom(digits, -1), 0, (s, n) -> s + 1)));
    }
}
