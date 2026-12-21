package flat_options;

import temper.core.Nullable;

public interface Source<V extends Named> {
    @Nullable V get();

    default String put(@Nullable V v) {
        if (v != null) {
            return v.name;
        } else {
            return "none";
        }
    }
}
