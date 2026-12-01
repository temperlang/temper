package host_error_tests;

import temper.core.Core;
import temper.std.testing.Test;

public final class HostErrorTestsTest {
    @org.junit.jupiter.api.Test
    public void hostErrorsArePanics() {
        Test test = new Test();
        Throwable failure = null;
        try {
            test.assertPanics(() -> HostErrorTestsGlobal.hostFails(1), "host error 1");
            test.assertPanics(() -> HostErrorTestsGlobal.hostFails(2), "host error 2");
            test.assertPanics(() -> HostErrorTestsGlobal.hostFails(3), "host error 3");
        } catch (Throwable e) {
            failure = e;
            throw e;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }

    @org.junit.jupiter.api.Test
    public void hostTestFailureIsNoPanic() {
        Test test = new Test();
        Throwable failure = null;
        try {
            test.assertPanics(() -> HostErrorTestsGlobal.hostFailsTest());
        } catch (Throwable e) {
            failure = e;
            throw e;
        } finally {
            Core.endTest(failure, test::softFailToHard);
        }
    }
}
