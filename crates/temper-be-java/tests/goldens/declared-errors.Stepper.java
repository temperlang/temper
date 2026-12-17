package declared_errors;

@FunctionalInterface
interface Stepper {
    int apply(Step f);
}
