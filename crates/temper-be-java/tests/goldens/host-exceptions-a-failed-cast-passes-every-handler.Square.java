package host_exceptions_a_failed_cast_passes_every_handler;

public final class Square implements Shape {
    public final int side;

    public Square(int side) {
        this.side = side;
    }

    public int getSide() {
        return this.side;
    }
}
