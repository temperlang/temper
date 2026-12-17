package async_turns;

import java.util.List;
import java.util.function.IntPredicate;

@FunctionalInterface
interface Filtering {
    List<Integer> apply(List<Integer> items, IntPredicate test);
}
