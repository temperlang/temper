package host_exceptions_a_generator_s_step;

import temper.core.Core;

public final class HostExceptionsAGeneratorSStepMain {
    private HostExceptionsAGeneratorSStepMain() {}

    public static void main(String[] args) throws ClassNotFoundException {
        Core.initSimpleLogging();
        Core.beginTopLevel();
        try {
            Class.forName("host_exceptions_a_generator_s_step.HostExceptionsAGeneratorSStepGlobal");
        } finally {
            Core.endTopLevel();
        }
        Core.finishProgram();
    }
}
