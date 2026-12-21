package sealed_types;

public final class Pin implements Tree<Integer> {
    public final int at;

    public Pin(int at) {
        this.at = at;
    }

    public int getAt() {
        return this.at;
    }
}
