package flat_options;

import temper.core.Nullable;

final class C5<W extends Named> implements Holder<@Nullable W> {
    public final @Nullable W w;

    public C5(@Nullable W w) {
        this.w = w;
    }

    public @Nullable W get() {
        return this.w;
    }

    public @Nullable W getW() {
        return this.w;
    }
}
