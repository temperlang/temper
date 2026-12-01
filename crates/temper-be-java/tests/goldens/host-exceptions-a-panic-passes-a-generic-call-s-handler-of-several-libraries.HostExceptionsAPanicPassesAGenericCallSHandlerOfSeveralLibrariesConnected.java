package host_exceptions_a_panic_passes_a_generic_call_s_handler_of_several_libraries;

import java.util.concurrent.CompletableFuture;

class HostExceptionsAPanicPassesAGenericCallSHandlerOfSeveralLibrariesConnected {
    static int hostFails(int n) {
        throw new IllegalStateException("host io failed", new IllegalArgumentException("disk full"));
    }

    static CompletableFuture<Integer> hostBroken() {
        CompletableFuture<Integer> broken = new CompletableFuture<>();
        broken.completeExceptionally(new IllegalStateException("host promise broken"));
        return broken;
    }
}
