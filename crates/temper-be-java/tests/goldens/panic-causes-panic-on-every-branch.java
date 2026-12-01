package panic_causes_panic_on_every_branch;

import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.Console;
import temper.core.Nullable;

public final class PanicCausesPanicOnEveryBranchGlobal {
    private PanicCausesPanicOnEveryBranchGlobal() {}

    static @Nullable Integer positive(int n) {
        if (n <= 0) {
            return null;
        }
        return n;
    }

    static {
        Console console = Core.getConsole(Logger.getLogger("panic_causes_panic_on_every_branch"));
        console.log("before");
        @Nullable Integer subject = positive(1);
        int k = subject == null ? 0 : subject;
        if (true) {
            if (k > 0) {
                throw new AssertionError("panic");
            } else {
                {
                    @Nullable Integer subject2 = positive(-1);
                    if (subject2 == null) {
                        throw new AssertionError("panic");
                    }
                }
                throw new AssertionError("panic");
            }
        }
    }
}
