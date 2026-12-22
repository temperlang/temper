package modules.garage;

final class Diesel implements Engine {
    public final int n;

    public Diesel(int n) {
        this.n = n;
    }

    public int getN() {
        return this.n;
    }
}
