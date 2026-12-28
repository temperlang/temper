package libraries;

import temper.core.Nullable;

public final class Plain<T extends @Nullable Object> implements Effect<T> {
    public final String text;

    public Plain(String text) {
        this.text = text;
    }

    public String getText() {
        return this.text;
    }
}
