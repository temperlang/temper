package functions;

import java.util.List;
import java.util.function.IntUnaryOperator;
import temper.core.Core;

final class Climber {
    public final int limit;

    public Climber(int limit) {
        this.limit = limit;
    }

    public int scaled(int x) {
        return x * this.limit;
    }

    public String evens() {
        class DescendGroup {
            int descend(int n) {
                if (n <= Climber.this.limit) {
                    return 0;
                } else {
                    return descend(n - 2) + 1;
                }
            }
        }
        DescendGroup descendGroup = new DescendGroup();
        IntUnaryOperator descend = descendGroup::descend;
        return descend.applyAsInt(10) + " " + Core.listJoinInt(Core.listMapIntToInt(List.<Integer>of(5, 7), descend), ",", n2 -> Integer.toString(n2));
    }

    public int odds(int from) {
        class AscendGroup {
            int ascend(int n) {
                if (n >= Climber.this.limit) {
                    return n;
                } else {
                    return ascend(n + 2);
                }
            }
        }
        AscendGroup ascendGroup = new AscendGroup();
        IntUnaryOperator ascend = ascendGroup::ascend;
        return ascend.applyAsInt(from);
    }

    public int ping(int k) {
        class PingedGroup {
            int pinged(int j) {
                if (j <= 0) {
                    return Climber.this.limit;
                } else {
                    return ponged(j - 1);
                }
            }

            int ponged(int j2) {
                return pinged(j2 - 1) + Core.listGet(Core.listMapIntToInt(List.<Integer>of(1), x -> Climber.this.scaled(x)), 0);
            }
        }
        PingedGroup pingedGroup = new PingedGroup();
        IntUnaryOperator pinged = pingedGroup::pinged;
        return pinged.applyAsInt(k);
    }

    public int getLimit() {
        return this.limit;
    }
}
