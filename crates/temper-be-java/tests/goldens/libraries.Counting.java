package libraries;

import java.util.List;
import temper.core.Core;
import temper.core.Nullable;

public interface Counting<T extends @Nullable Object> extends Stepper<T> {
    int getCount();

    void setCount(int c);

    T made();

    default List<T> step() {
        this.setCount(this.getCount() + 1);
        return Core.<T>listOf(this.made());
    }
}
