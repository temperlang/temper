package flat_options;

import temper.core.Nullable;

@FunctionalInterface
interface Pick<V> {
    @Nullable V apply(@Nullable V a, @Nullable V b);
}
