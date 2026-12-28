package write_back_through_field;

final class Pong {
    public Pong() {}

    public void pong(Ping a) {
        a.n = a.n + 1;
    }

    public int bump(Ping a, int by) {
        a.n = a.n + by;
        return a.n;
    }

    public String values(Ping a) {
        int t2 = a.n + 1;
        a.n = t2;
        int doubled = t2 * 2;
        int t = a.n;
        a.n = t + 1;
        int before = t;
        int t3 = a.n + 1;
        a.n = t3;
        int after = t3;
        return doubled + " " + before + " " + after;
    }
}
