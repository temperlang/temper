package host_exceptions_a_remainder_by_zero_passes_every_handler;

import java.util.concurrent.CompletableFuture;

class HostExceptionsARemainderByZeroPassesEveryHandlerConnected {
    static int hostFails(int n) {
        throw new IllegalStateException("host io failed", new IllegalArgumentException("disk full"));
    }

    static CompletableFuture<Integer> hostBroken() {
        CompletableFuture<Integer> broken = new CompletableFuture<>();
        broken.completeExceptionally(new IllegalStateException("host promise broken"));
        return broken;
    }
}
