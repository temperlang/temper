package host_exceptions_a_panic_in_a_generator_s_step;

import temper.core.Core;

public final class HostExceptionsAPanicInAGeneratorSStepMain {
    private HostExceptionsAPanicInAGeneratorSStepMain() {}

    public static void main(String[] args) throws ClassNotFoundException {
        Core.initSimpleLogging();
        Core.beginTopLevel();
        try {
            Class.forName("host_exceptions_a_panic_in_a_generator_s_step.HostExceptionsAPanicInAGeneratorSStepGlobal");
        } finally {
            Core.endTopLevel();
        }
        Core.finishProgram();
    }
}
