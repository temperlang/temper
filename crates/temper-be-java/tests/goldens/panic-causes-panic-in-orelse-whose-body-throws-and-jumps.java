package panic_causes_panic_in_orelse_whose_body_throws_and_jumps;

import java.util.List;
import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.Console;

public final class PanicCausesPanicInOrelseWhoseBodyThrowsAndJumpsGlobal {
    private PanicCausesPanicInOrelseWhoseBodyThrowsAndJumpsGlobal() {}

    static final Console console;

    static int noisy(int n) {
        console.log("made " + n);
        return n;
    }

    static int first(List<Integer> ns) {
        int found = 0;
        {
            int i = 0;
            while (i < ns.size()) {
                int n = Core.listGet(ns, i);
                try {
                    if (n <= 0) {
                        throw new NotPositive(noisy(n));
                    }
                    if (found > 0) {
                        break;
                    }
                    found = n;
                } catch (NotPositive failure) {
                    throw new AssertionError("panic", failure);
                }
                i = i + 1;
            }
        }
        return found;
    }

    static {
        console = Core.getConsole(Logger.getLogger("panic_causes_panic_in_orelse_whose_body_throws_and_jumps"));
        console.log("before");
        console.log("after " + first(List.<Integer>of(1, -2)));
    }
}
