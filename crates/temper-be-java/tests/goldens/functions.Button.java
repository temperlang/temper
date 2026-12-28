package functions;

import temper.core.Nullable;

final class Button {
    public final String label;
    public final Counter onPress;

    public Button(String label, Counter onPress) {
        this.label = label;
        this.onPress = onPress;
    }

    public String press() {
        return this.label + " " + this.onPress.apply();
    }

    public String getLabel() {
        return this.label;
    }

    public Counter getOnPress() {
        return this.onPress;
    }

    public static final class Builder {
        @Nullable String label;

        public Builder label(String label) {
            this.label = label;
            return this;
        }

        @Nullable Counter onPress;

        public Builder onPress(Counter onPress) {
            this.onPress = onPress;
            return this;
        }

        public Button build() {
            if (label == null || onPress == null) {
                StringBuilder _message = new StringBuilder("Missing required fields:");
                if (label == null) {
                    _message.append(" label");
                }
                if (onPress == null) {
                    _message.append(" onPress");
                }
                throw new IllegalStateException(_message.toString());
            }
            return new Button(label, onPress);
        }
    }
}
