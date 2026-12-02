package trailing_quest;

import temper.core.Core;

public final class TrailingQuestMain {
    private TrailingQuestMain() {}

    public static void main(String[] args) throws ClassNotFoundException {
        Core.initSimpleLogging();
        Core.beginTopLevel();
        try {
            Class.forName("trailing_quest.TrailingQuestGlobal");
        } finally {
            Core.endTopLevel();
        }
        Core.finishProgram();
    }
}
