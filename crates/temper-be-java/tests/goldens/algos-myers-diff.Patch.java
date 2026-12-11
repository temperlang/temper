package myers_diff;

import java.util.List;
import temper.core.Nullable;

public final class Patch<T extends @Nullable Object> {
    public final List<Change<T>> changes;

    public Patch(List<Change<T>> changes) {
        this.changes = changes;
    }

    public List<Change<T>> getChanges() {
        return this.changes;
    }
}
