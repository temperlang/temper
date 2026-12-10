package nullables;

final class Reader {
    public int position;

    public Reader(int position) {
        this.position = position;
    }

    public int read(int n) {
        this.position = this.position + 1;
        return NullablesGlobal.positive(n);
    }

    public int getPosition() {
        return this.position;
    }

    public void setPosition(int newPosition) {
        this.position = newPosition;
    }
}
