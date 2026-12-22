package copies;

import modules.state.Both;
import modules.state.Spot;
import modules.state.Tag;
import temper.core.Nullable;

/**
 * Host code using the generated {@code modules} package's {@code @data}
 * classes, for {@code functional.rs}'s {@code runs}: copies with some
 * properties changed through {@code Builder.from(old)}, a spread's host
 * form (provisional, till host-facing names settle), which leave the
 * originals as they were. A nullable property copies its null, a
 * defaulted one its value, and a generic class's builder infers its type
 * argument, here nullable, so its properties may hold null too. Its member {@code with}
 * is {@code with_}: {@code with} is restricted only in
 * {@code module-info.java}, but the escape is harmless.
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
        Spot moved = Spot.Builder.from(spot).y(5).build();
        Spot same = Spot.Builder.from(spot).build();
        System.out.println(
            "from " + moved.getX() + " " + moved.getY() + " " + spot.getY()
                + " " + same.getX() + same.getY());

        Tag unnamed = new Tag(null, 2);
        Tag resized = Tag.Builder.from(unnamed).size(3).build();
        Tag renamed = Tag.Builder.from(new Tag("t", 5)).name(null).build();
        Tag fresh = new Tag.Builder().name("f").build();
        System.out.println(
            "tag " + resized.getName() + " " + resized.getSize() + " "
                + renamed.getName() + " " + renamed.getSize() + " "
                + fresh.getName() + " " + fresh.getSize() + " " + unnamed.with_(1));

        Both<@Nullable String> both = new Both<@Nullable String>(null, "b");
        Both<@Nullable String> changed = Both.Builder.from(both).second("c").build();
        System.out.println("both " + changed.getFirst() + " " + changed.getSecond());
    }
}
