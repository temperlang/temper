package generic_references;

import temper.core.Nullable;

final class Boxes {
    public Boxes() {}

    public static <U extends @Nullable Object> Box<U> wrap(U x) {
        return new Box<U>(x);
    }
}
