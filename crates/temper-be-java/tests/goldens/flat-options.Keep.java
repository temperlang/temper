package flat_options;

public final class Keep<U> {
    public final U u;

    public Keep(U u) {
        this.u = u;
    }

    public boolean has() {
        return true;
    }

    public U or(U o) {
        return this.u;
    }

    public U getU() {
        return this.u;
    }
}
