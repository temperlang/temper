package work;

import temper.core.Nullable;

class WorkConnected {
    static int sum(int i, int j, int bonus) {
        return WorkGlobal.sumOf3(i, j, bonus);
    }

    static int prod(Hidden hidden, int j) {
        return new Support().prod(hidden.i, j);
    }

    public static int length(@Nullable String s) {
        return s == null ? -1 : s.length();
    }

    static int twice(int i) {
        return i * 2;
    }
}
