package host_exceptions_a_panic_in_a_generator_s_step;

import java.util.concurrent.CompletableFuture;

class HostExceptionsAPanicInAGeneratorSStepConnected {
    static int hostFails(int n) {
        throw new IllegalStateException("host io failed", new IllegalArgumentException("disk full"));
    }

    static CompletableFuture<Integer> hostBroken() {
        CompletableFuture<Integer> broken = new CompletableFuture<>();
        broken.completeExceptionally(new IllegalStateException("host promise broken"));
        return broken;
    }
}
