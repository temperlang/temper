package imports_library;

import modules.helpers.Tank;

final class Drum implements Tank {
    private int held;

    public Drum() {
        this.held = 0;
    }

    public String getName() {
        return "d";
    }

    public int getSize() {
        return 5;
    }

    public int getLevel() {
        return this.held;
    }

    public void setLevel(int newLevel) {
        this.held = newLevel;
    }

    public int drain() {
        return 0;
    }
}
