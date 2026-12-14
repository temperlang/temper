package angle_call;

import java.util.List;
import temper.core.Nullable;

final class Picker {
    public Picker() {}

    public <T extends @Nullable Object> T pick(List<T> things) {
        return AngleCallGlobal.lastOf(things);
    }
}
