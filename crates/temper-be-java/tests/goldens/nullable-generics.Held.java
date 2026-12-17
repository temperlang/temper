package nullable_generics;

import temper.core.Nullable;

final class Held<U> implements Holder<@Nullable U> {
    public final U item;

    public Held(U item) {
        this.item = item;
    }

    public @Nullable U get() {
        return this.item;
    }

    public U getItem() {
        return this.item;
    }
}
