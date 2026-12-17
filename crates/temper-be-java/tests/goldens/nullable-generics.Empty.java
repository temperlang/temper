package nullable_generics;

import temper.core.Nullable;

final class Empty<U> implements Holder<@Nullable U> {
    public Empty() {}

    public @Nullable U get() {
        return null;
    }
}
