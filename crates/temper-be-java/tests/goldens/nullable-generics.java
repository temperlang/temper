package nullable_generics;

import java.util.AbstractMap.SimpleImmutableEntry;
import java.util.List;
import java.util.Map.Entry;
import java.util.Objects;
import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.Console;
import temper.core.Nullable;

public final class NullableGenericsGlobal {
    private NullableGenericsGlobal() {}

    public static <T extends @Nullable Object> @Nullable T firstOrNull(List<T> ls) {
        if (ls.isEmpty()) {
            return null;
        } else {
            return Core.listGet(ls, 0);
        }
    }

    public static <T extends @Nullable Object> T withDefault(T x, @Nullable T y) {
        T y2 = y != null ? y : x;
        return y2;
    }

    public static <T extends @Nullable Object> T withDefault(T x) {
        return NullableGenericsGlobal.<T>withDefault(x, null);
    }

    static <A extends @Nullable Object, B extends Named> Entry<A, @Nullable B> halfNamed(A a) {
        return new SimpleImmutableEntry<A, @Nullable B>(a, null);
    }

    static <T extends @Nullable Object> T known(@Nullable T x) {
        return Objects.requireNonNull(x);
    }

    static @Nullable Integer positive(int n) {
        if (n > 0) {
            return n;
        } else {
            return null;
        }
    }

    static {
        Console console = Core.getConsole(Logger.getLogger("nullable_generics"));
        List<String> strings = List.<String>of("a", "b");
        List<String> noStrings = List.<String>of();
        List<Integer> ints = List.<Integer>of(1, 2);
        @Nullable String a = firstOrNull(strings);
        @Nullable String b = firstOrNull(noStrings);
        @Nullable Integer c = firstOrNull(ints);
        console.log((a == null) + " " + (b == null) + " " + (c == null));
        @Nullable String subject = firstOrNull(List.<String>of("x"));
        console.log(subject == null ? "none" : subject);
        @Nullable Integer subject2 = firstOrNull(Core.listSlice(ints, 1, 2));
        String t = (subject2 == null ? -1 : subject2) + " ";
        @Nullable Integer subject3 = firstOrNull(List.<Integer>of(3));
        console.log(t + (subject3 == null ? -1 : subject3));
        Slot<String> slot = new Slot<String>("s");
        console.log((slot.kept(true) == null) + " " + (slot.kept(false) == null));
        @Nullable String subject4 = new Slot<String>("s").kept(true);
        console.log(subject4 == null ? "none" : subject4);
        List<Named> nameds = List.<Named>of(new Named("m"));
        List<Named> noNameds = List.<Named>of();
        @Nullable Named n = firstOrNull(List.<Named>of(new Named("n")));
        String t2 = (firstOrNull(nameds) == null) + " " + (firstOrNull(noNameds) == null) + " ";
        @Nullable String subject5 = n == null ? null : n.name;
        console.log(t2 + (subject5 == null ? "none" : subject5));
        @Nullable Named subject7 = firstOrNull(noNameds);
        @Nullable String subject6 = subject7 == null ? null : subject7.name;
        console.log(subject6 == null ? "none" : subject6);
        console.log(withDefault("a", "b"));
        console.log(withDefault("a"));
        console.log(withDefault(1) + " " + withDefault("c") + " " + withDefault(4, 5));
        Entry<Integer, @Nullable Named> halfThree = halfNamed(3);
        Entry<Integer, @Nullable Named> halfMade = halfNamed(9);
        console.log(halfThree.getKey() + " " + (halfThree.getValue() == null) + " " + (halfMade.getValue() == null));
        Named got;
        try {
            got = NullableGenericsGlobal.<Named>known(halfThree.getValue());
        } catch (RuntimeException ignored) {
            got = new Named("bubbled");
        }
        int minus;
        try {
            minus = NullableGenericsGlobal.<Integer>known(positive(0));
        } catch (RuntimeException ignored2) {
            minus = -1;
        }
        console.log(known(new Named("n")).name + " " + got.name + " " + known(2) + " " + minus);
    }
}
