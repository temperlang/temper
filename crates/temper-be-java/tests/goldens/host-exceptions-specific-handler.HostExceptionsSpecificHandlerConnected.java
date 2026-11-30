package host_exceptions_specific_handler;

import java.util.concurrent.CompletableFuture;

class HostExceptionsSpecificHandlerConnected {
    static int hostFails(int n) {
        throw new IllegalStateException("host io failed", new IllegalArgumentException("disk full"));
    }

    static CompletableFuture<Integer> hostBroken() {
        CompletableFuture<Integer> broken = new CompletableFuture<>();
        broken.completeExceptionally(new IllegalStateException("host promise broken"));
        return broken;
    }
}
