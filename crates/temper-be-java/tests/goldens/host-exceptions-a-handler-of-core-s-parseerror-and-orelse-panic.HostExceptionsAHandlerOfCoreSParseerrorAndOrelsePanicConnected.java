package host_exceptions_a_handler_of_core_s_parseerror_and_orelse_panic;

import java.util.concurrent.CompletableFuture;

class HostExceptionsAHandlerOfCoreSParseerrorAndOrelsePanicConnected {
    static int hostFails(int n) {
        throw new IllegalStateException("host io failed", new IllegalArgumentException("disk full"));
    }

    static CompletableFuture<Integer> hostBroken() {
        CompletableFuture<Integer> broken = new CompletableFuture<>();
        broken.completeExceptionally(new IllegalStateException("host promise broken"));
        return broken;
    }
}
