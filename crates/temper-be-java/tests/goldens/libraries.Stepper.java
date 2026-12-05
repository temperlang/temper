package libraries;

import java.util.List;
import temper.core.Nullable;

public interface Stepper<T extends @Nullable Object> {
    List<T> step();
}
