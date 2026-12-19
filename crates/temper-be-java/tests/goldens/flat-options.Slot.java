package flat_options;

import temper.core.Nullable;

interface Slot<T extends @Nullable Object> {
    T getValue();

    void setValue(T v);
}
