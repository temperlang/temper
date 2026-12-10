package generic_references;

import java.util.function.Function;

final class Twin<T> {
    public final Function<T, T> f;

    public Twin(Function<T, T> f) {
        this.f = f;
    }

    public Function<T, T> getF() {
        return this.f;
    }
}
