package locals;

import java.util.ArrayList;
import java.util.List;
import temper.core.Core;

final class Hub<T> {
    private final List<Handler<T>> handlers;

    public Hub() {
        this.handlers = new ArrayList<>();
    }

    public void onAction(Handler<T> handler) {
        this.handlers.add(handler);
    }

    public void actionPerformed(T item) {
        {
            int i = 0;
            while (i < this.handlers.size()) {
                Core.listGet(this.handlers, i).apply(item);
                i = i + 1;
            }
        }
    }
}
