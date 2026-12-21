package callback_changes;

final class Holder {
    public Hook onPress;

    public Holder(Hook onPress) {
        this.onPress = onPress;
    }

    public void press() {
        this.onPress.apply();
    }

    public Hook getOnPress() {
        return this.onPress;
    }

    public void setOnPress(Hook newOnPress) {
        this.onPress = newOnPress;
    }
}
