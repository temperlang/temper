package host_exceptions;

class HostExceptionsConnected {
    static int hostFails(int n) {
        throw new IllegalStateException("host io failed", new IllegalArgumentException("disk full"));
    }
}
