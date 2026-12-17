package nullable_generics;

import temper.core.Nullable;

final class IntBox implements Holder<@Nullable Integer> {
    public final int item;

    public IntBox(int item) {
        this.item = item;
    }

    public @Nullable Integer get() {
        return this.item;
    }

    public int getItem() {
        return this.item;
    }
}
