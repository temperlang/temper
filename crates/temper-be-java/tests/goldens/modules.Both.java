package modules;

import java.util.function.Function;

public final class Both implements Steps, On<Function<String, String>> {
    public final String s;

    public Both(String s) {
        this.s = s;
    }

    public String apply(Function<String, String> f) {
        return f.apply(this.s);
    }

    public String getS() {
        return this.s;
    }
}
