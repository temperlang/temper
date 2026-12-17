package flat_options;

public final class Crate implements Titled, Sized {
    public Crate() {}

    public String title() {
        return "crate";
    }

    public int size() {
        return 3;
    }
}
