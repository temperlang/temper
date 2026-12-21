package callback_changes;

final class Keeper implements Keeps {
    public Keeper() {}

    public String keep(String s, Hook cb) {
        cb.apply();
        return s;
    }

    public static String kept(String s, Hook cb) {
        cb.apply();
        return s;
    }
}
