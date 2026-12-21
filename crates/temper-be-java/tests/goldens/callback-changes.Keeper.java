package callback_changes;

final class Keeper {
    public Keeper() {}

    public String keep(String s, Hook cb) {
        cb.apply();
        return s;
    }
}
