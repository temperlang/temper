package nullables;

import temper.core.Nullable;

final class Limit {
    private final String label;
    public @Nullable Integer most;

    public Limit(String label) {
        this.label = label;
        this.most = 50;
    }

    public boolean differs(int n) {
        @Nullable Integer subject = this.most;
        return (subject == null ? 0 : subject) != n;
    }

    public boolean isAt(int n) {
        @Nullable Integer subject = this.most;
        return (subject == null ? 0 : subject) == n;
    }

    public @Nullable Integer getMost() {
        return this.most;
    }

    public void setMost(@Nullable Integer newMost) {
        this.most = newMost;
    }
}
