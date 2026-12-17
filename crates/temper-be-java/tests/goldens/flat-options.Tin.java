package flat_options;

public final class Tin implements Sized, Labeled {
    public Tin() {}

    public int size() {
        return 1;
    }

    public String toString() {
        return "tin";
    }

    public boolean eq(Tin other) {
        return this.size() == other.size();
    }
}
