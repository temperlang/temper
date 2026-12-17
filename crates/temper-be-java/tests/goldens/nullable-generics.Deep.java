package nullable_generics;

import temper.core.Nullable;

final class Deep<U> implements Mid<@Nullable U> {
    public final U item;

    public Deep(U item) {
        this.item = item;
    }

    public @Nullable U get() {
        return this.item;
    }

    public U getItem() {
        return this.item;
    }
}
