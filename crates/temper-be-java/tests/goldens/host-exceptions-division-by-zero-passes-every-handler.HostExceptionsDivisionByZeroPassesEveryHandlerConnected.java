package host_exceptions_division_by_zero_passes_every_handler;

import java.util.concurrent.CompletableFuture;

class HostExceptionsDivisionByZeroPassesEveryHandlerConnected {
    static int hostFails(int n) {
        throw new IllegalStateException("host io failed", new IllegalArgumentException("disk full"));
    }

    static CompletableFuture<Integer> hostBroken() {
        CompletableFuture<Integer> broken = new CompletableFuture<>();
        broken.completeExceptionally(new IllegalStateException("host promise broken"));
        return broken;
    }
}
