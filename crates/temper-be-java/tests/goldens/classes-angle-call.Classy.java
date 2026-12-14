package angle_call;

import java.util.List;
import temper.core.Core;
import temper.core.Nullable;

final class Classy {
    public final int index;

    public Classy(int index) {
        this.index = index;
    }

    public static <T extends @Nullable Object> T first(List<T> things) {
        T thing = Core.listGet(things, 0);
        return thing;
    }

    public <T extends @Nullable Object> T indexed(List<T> things) {
        T thing = Core.listGet(things, this.index);
        return thing;
    }

    public int getIndex() {
        return this.index;
    }
}
