package nullable_generics;

@SuppressWarnings("serial")
final class Absent extends NullableGenericsException {
    public Absent() {}

    public String getMessage() {
        return "absent";
    }
}
