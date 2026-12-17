package imports_library;

import java.util.function.Function;
import modules.Steps;

public final class OnlySteps implements Steps {
    public final String s;

    public OnlySteps(String s) {
        this.s = s;
    }

    public String apply(Function<String, String> f) {
        return f.apply(this.s) + "o";
    }

    public String getS() {
        return this.s;
    }
}
