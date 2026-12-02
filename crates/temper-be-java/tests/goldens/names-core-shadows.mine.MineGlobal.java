package core_shadows.mine;

import java.util.function.IntSupplier;

public final class MineGlobal {
    private MineGlobal() {}

    static final int Boolean_;

    public static int ignore(int x) {
        return x + 1;
    }

    public static int summary() {
        String_ s = new String_(3);
        List l = new List(4);
        class CallsCell {
            int value;
        }
        final CallsCell calls = new CallsCell();
        calls.value = 0;
        IntSupplier counted = () -> {
            calls.value = calls.value + 1;
            return calls.value;
        };
        counted.getAsInt();
        ignore(counted.getAsInt());
        return s.text + s.getDoubled() + l.n + ignore(10) + Boolean_ + calls.value;
    }

    static {
        Boolean_ = 7;
    }
}
