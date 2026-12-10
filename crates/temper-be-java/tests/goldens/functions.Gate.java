package functions;

import temper.core.Nullable;

final class Gate {
    public @Nullable IntOp check;

    public Gate() {
        this.check = null;
    }

    public boolean allows(int n) {
        @Nullable IntOp c = this.check;
        if (c == null) {
            return true;
        } else {
            return c.apply(n) > 0;
        }
    }

    public int passed(int n) {
        @Nullable IntOp c = this.check;
        if (c != null) {
            return c.apply(n);
        } else {
            return n;
        }
    }

    public @Nullable IntOp getCheck() {
        return this.check;
    }

    public void setCheck(@Nullable IntOp newCheck) {
        this.check = newCheck;
    }
}
