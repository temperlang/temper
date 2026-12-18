package nullable_generics;

import java.util.function.Function;
import temper.core.Nullable;

final class Holds<T> {
    public final Function<T, @Nullable T> f;

    public Holds(Function<T, @Nullable T> f) {
        this.f = f;
    }

    public Function<T, @Nullable T> getF() {
        return this.f;
    }
}
