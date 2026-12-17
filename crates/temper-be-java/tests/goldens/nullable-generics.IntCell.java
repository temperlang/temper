package nullable_generics;

import temper.core.Nullable;

final class IntCell implements Valued<@Nullable Integer> {
    public final @Nullable Integer value;

    public IntCell(@Nullable Integer value) {
        this.value = value;
    }

    public @Nullable Integer getValue() {
        return this.value;
    }
}
