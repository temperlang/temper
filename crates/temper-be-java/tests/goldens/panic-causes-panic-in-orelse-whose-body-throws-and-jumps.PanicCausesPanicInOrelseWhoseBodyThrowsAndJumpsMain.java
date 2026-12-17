package panic_causes_panic_in_orelse_whose_body_throws_and_jumps;

import temper.core.Core;

public final class PanicCausesPanicInOrelseWhoseBodyThrowsAndJumpsMain {
    private PanicCausesPanicInOrelseWhoseBodyThrowsAndJumpsMain() {}

    public static void main(String[] args) throws ClassNotFoundException {
        Core.initSimpleLogging();
        Core.beginTopLevel();
        try {
            Class.forName("panic_causes_panic_in_orelse_whose_body_throws_and_jumps.PanicCausesPanicInOrelseWhoseBodyThrowsAndJumpsGlobal");
        } finally {
            Core.endTopLevel();
        }
        Core.finishProgram();
    }
}
