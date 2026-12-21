package flat_options;

import temper.core.Nullable;

final class Picker {
    public Picker() {}

    public <V> @Nullable V pick(@Nullable V a, @Nullable V b) {
        if (a != null) {
            return a;
        } else {
            return b;
        }
    }
}
