package host_exceptions_a_remainder_by_zero_passes_every_handler;

@SuppressWarnings("serial")
public final class Oops extends OopsException {
    public Oops() {}

    public String getMessage() {
        return "oops";
    }
}
