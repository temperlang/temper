package functions;

import temper.core.Nullable;

final class TagBox {
    public TagBox() {}

    public <T extends @Nullable Object> int run(Tagged<T> t) {
        return t.apply(2);
    }
}
