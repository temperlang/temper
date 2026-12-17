package temper.core;

/**
 * What a map's {@code get} throws for a key it doesn't have. It has no
 * fields, and its message doesn't repeat the key, which may be large or
 * secret.
 */
@SuppressWarnings("serial")
public final class MissingKey extends CoreException {
    public MissingKey() {
        super("missing key");
    }
}
