package callback_changes;

final class Wrapped {
    public final String s;

    public Wrapped(String s) {
        this.s = s;
    }

    public String read(Hook cb) {
        cb.apply();
        return this.s;
    }

    public String getS() {
        return this.s;
    }
}
