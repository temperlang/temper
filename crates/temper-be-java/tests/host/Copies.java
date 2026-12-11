package copies;

import modules.state.Spot;

/**
 * Host code using the generated {@code modules} package's {@code @data}
 * class {@code Spot}, for {@code functional.rs}'s {@code runs}: a copy
 * with some properties changed through {@code toBuilder()}, a spread's
 * host form (provisional, till host-facing names settle), which leaves
 * the original as it was.
 */
public final class Copies {
    private Copies() {}

    /**
     * Runs the checks.
     *
     * @param args unused
     */
    public static void main(String[] args) {
        Spot spot = new Spot(1, 2);
        Spot moved = spot.toBuilder().y(5).build();
        Spot same = spot.toBuilder().build();
        System.out.println(
            "toBuilder " + moved.getX() + " " + moved.getY() + " " + spot.getY()
                + " " + same.getX() + same.getY());
    }
}
