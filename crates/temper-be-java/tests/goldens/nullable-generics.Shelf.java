package nullable_generics;

import temper.core.Nullable;

final class Shelf<U extends Named> implements Holder<@Nullable U> {
    public final U item;

    public Shelf(U item) {
        this.item = item;
    }

    public @Nullable U get() {
        return this.item;
    }

    public U getItem() {
        return this.item;
    }
}
