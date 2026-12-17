package nullable_generics;

import java.util.List;
import temper.core.Nullable;

public interface Pile<T> {
    List<@Nullable T> all();
}
