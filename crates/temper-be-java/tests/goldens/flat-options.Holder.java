package flat_options;

import temper.core.Nullable;

interface Holder<T extends @Nullable Object> {
    T get();
}
