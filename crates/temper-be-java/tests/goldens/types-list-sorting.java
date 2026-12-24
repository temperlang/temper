package sorting;

import java.util.ArrayList;
import java.util.Comparator;
import java.util.List;
import java.util.logging.Logger;
import sorting.function.DoubleDoubleToIntFunction;
import temper.core.Core;
import temper.core.Core.Console;

public final class SortingGlobal {
    private SortingGlobal() {}

    static final Console console;
    static final List<String> shapeNames;
    static final Random random;

    static void mungeInts(List<Integer> ints) {
        List<Integer> builder = new ArrayList<>(ints);
        Core.listSortInt(builder, (a, b) -> a - b);
        console.log(Core.listJoinInt(Core.listSortedInt(ints, (a2, b2) -> a2 - b2), ", ", a3 -> Integer.toString(a3)));
        console.log(Core.listJoinInt(builder, ", ", a4 -> Integer.toString(a4)));
    }

    static void mungeFloats(List<Double> floats) {
        List<Double> builder = new ArrayList<>(floats);
        DoubleDoubleToIntFunction compareFloats = (a, b) -> (int) Math.signum(a - b);
        Core.listSort(builder, compareFloats::applyAsInt);
        console.log(Core.listJoinDouble(Core.listSorted(floats, compareFloats::applyAsInt), ", ", a2 -> Core.float64ToString(a2)));
        console.log(Core.listJoinDouble(builder, ", ", a3 -> Core.float64ToString(a3)));
    }

    static int shapeKey(String name, int n, int i, Random random) {
        int key = name.equals("descending_big") ? (i == n - 1 ? n : n - 1 - i) : name.equals("descending_rest") ? (i < (2 * n) / 3 ? n - 1 - i : random.next(n + 1)) : name.equals("dups") ? random.next(4) : name.equals("equal") ? 7 : name.equals("nearly") ? (n > 1 && i == n - 1 ? 0 : i + 1) : name.equals("random") ? random.next(n + 1) : name.equals("reversed") ? n - 1 - i : name.equals("reversed_dups") ? (n - 1 - i) / 3 : name.equals("sawtooth") ? (i + 1) % 5 : name.equals("sorted") ? i + 1 : name.equals("sorted_tail") ? (i >= n - 3 ? random.next(n + 1) : i + 1) : name.equals("swapped") ? (i == n / 2 - 1 ? i + 2 : i == n / 2 && i > 0 ? i : i + 1) : Core.throwAssertionError("panic");
        return key;
    }

    static List<Item> shapeItems(String name, int n, Random random) {
        List<Item> items = new ArrayList<>();
        {
            int i = 0;
            while (i < n) {
                items.add(new Item(shapeKey(name, n, i, random), i));
                i = i + 1;
            }
        }
        return List.copyOf(items);
    }

    static List<Item> reference(List<Item> items) {
        int most = 0;
        {
            int length = items.size();
            int i = 0;
            while (i < length) {
                Item item = Core.listGet(items, i);
                i = i + 1;
                most = Math.max(most, item.key);
            }
        }
        List<Integer> starts = new ArrayList<>();
        {
            int k = 0;
            while (k <= most + 1) {
                starts.add(0);
                k = k + 1;
            }
        }
        {
            int length = items.size();
            int i = 0;
            while (i < length) {
                Item item = Core.listGet(items, i);
                i = i + 1;
                Core.listSet(starts, item.key + 1, Core.listGet(starts, item.key + 1) + 1);
            }
        }
        {
            int k = 1;
            while (k <= most + 1) {
                Core.listSet(starts, k, Core.listGet(starts, k) + Core.listGet(starts, k - 1));
                k = k + 1;
            }
        }
        List<Item> out = new ArrayList<>(items);
        {
            int length = items.size();
            int i = 0;
            while (i < length) {
                Item item = Core.listGet(items, i);
                i = i + 1;
                Core.listSet(out, Core.listGet(starts, item.key), item);
                Core.listSet(starts, item.key, Core.listGet(starts, item.key) + 1);
            }
        }
        return List.copyOf(out);
    }

    static boolean sameOrder(List<Item> got, List<Item> want) {
        if (got.size() != want.size()) {
            return false;
        }
        {
            int i = 0;
            while (i < want.size()) {
                if (Core.listGet(got, i).index != Core.listGet(want, i).index) {
                    return false;
                }
                i = i + 1;
            }
        }
        return true;
    }

    static boolean checkSorts(String what, List<Item> items, Comparator<Item> compare) {
        List<Item> want = reference(items);
        List<Item> builder = new ArrayList<>(items);
        boolean ok = true;
        if (!sameOrder(Core.listSorted(items, compare::compare), want)) {
            console.log(what + ": List sorted differs");
            ok = false;
        }
        if (!sameOrder(Core.listSorted(builder, compare::compare), want)) {
            console.log(what + ": ListBuilder sorted differs");
            ok = false;
        }
        if (!sameOrder(builder, items)) {
            console.log(what + ": sorted changed its input");
            ok = false;
        }
        Core.listSort(builder, compare::compare);
        if (!sameOrder(builder, want)) {
            console.log(what + ": ListBuilder sort differs");
            ok = false;
        }
        return ok;
    }

    static void bySign(String label, Comparator<Item> compare) {
        boolean ok = true;
        {
            int length = shapeNames.size();
            int i = 0;
            while (i < length) {
                String name = Core.listGet(shapeNames, i);
                i = i + 1;
                {
                    List<Integer> list = List.<Integer>of(2, 13, 100, 1000);
                    int length2 = list.size();
                    int i2 = 0;
                    while (i2 < length2) {
                        int n = Core.listGet(list, i2);
                        i2 = i2 + 1;
                        if (!checkSorts(name + " " + n + " by " + label, shapeItems(name, n, random), compare)) {
                            ok = false;
                        }
                    }
                }
            }
        }
        if (ok) {
            console.log("by " + label + " ok");
        }
    }

    static int millionsApart(Item a, Item b) {
        return (a.key - b.key) * 1000000;
    }

    static {
        console = Core.getConsole(Logger.getLogger("sorting"));
        List<Entry> entries = new ArrayList<>(List.<Entry>of(new Entry(0, 0), new Entry(1, 1), new Entry(2, 2), new Entry(3, 0), new Entry(4, 1), new Entry(5, 2), new Entry(6, 0), new Entry(7, 1), new Entry(8, 2)));
        List<Entry> sortedEntries = Core.listSorted(entries, (a, b) -> a.group - b.group);
        console.log(Core.listJoinObj(sortedEntries, "\n", a -> a.toString()));
        console.log(Core.listGet(entries, 1).toString());
        Core.listSort(entries, (a, b) -> a.group - b.group);
        console.log(Core.listJoinObj(entries, "\n", a -> a.toString()));
        mungeInts(List.<Integer>of(2, 1));
        mungeFloats(List.<Double>of(3.4, 1.2));
        Random first = new Random(1172L);
        List<Integer> firstValues = new ArrayList<>();
        {
            int i = 0;
            while (i < 5) {
                firstValues.add(first.next(1000));
                i = i + 1;
            }
        }
        console.log("prng " + Core.listJoinInt(firstValues, ", ", a -> Integer.toString(a)));
        shapeNames = List.<String>of("descending_big", "descending_rest", "dups", "equal", "nearly", "random", "reversed", "reversed_dups", "sawtooth", "sorted", "sorted_tail", "swapped");
        List<Integer> sizes = new ArrayList<>();
        {
            int n = 0;
            while (n <= 40) {
                sizes.add(n);
                n = n + 1;
            }
        }
        Core.listAddAll(sizes, List.<Integer>of(63, 64, 65, 100, 257, 1000, 3001));
        random = new Random(1172L);
        {
            int length = shapeNames.size();
            int i2 = 0;
            while (i2 < length) {
                String name = Core.listGet(shapeNames, i2);
                i2 = i2 + 1;
                int passed = 0;
                {
                    List<Integer> list = List.copyOf(sizes);
                    int length2 = list.size();
                    int i3 = 0;
                    while (i3 < length2) {
                        int n2 = Core.listGet(list, i3);
                        i3 = i3 + 1;
                        boolean ok = checkSorts(name + " " + n2, shapeItems(name, n2, random), (a, b) -> a.key - b.key);
                        if (ok) {
                            passed = passed + 1;
                        }
                    }
                }
                console.log(name + ": " + passed + " sizes ok");
            }
        }
        bySign("Int difference * 1", (a, b) -> a.key - b.key);
        bySign("Int difference * 1000000", SortingGlobal::millionsApart);
        bySign("Float64 difference * 0.25", (a, b) -> (int) Math.signum(((double) a.key - (double) b.key) * 0.25));
        console.log("prng ends at " + Long.toString(random.getState()));
    }
}
