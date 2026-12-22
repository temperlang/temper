package modules.state;

import temper.core.Nullable;

public final class Tag {
    public final @Nullable String name;
    public final int size;

    public Tag(@Nullable String name, @Nullable Integer size) {
        int size2 = size != null ? size : 1;
        this.name = name;
        this.size = size2;
    }

    public Tag(@Nullable String name) {
        this(name, null);
    }

    public int with_(int n) {
        return this.size + n;
    }

    public @Nullable String getName() {
        return this.name;
    }

    public int getSize() {
        return this.size;
    }

    public static final class Builder {
        public static Builder from(Tag old) {
            return new Builder().name(old.name).size(old.size);
        }

        @Nullable String name;
        boolean name__set;

        public Builder name(@Nullable String name) {
            name__set = true;
            this.name = name;
            return this;
        }

        @Nullable Integer size;

        public Builder size(@Nullable Integer size) {
            this.size = size;
            return this;
        }

        public Tag build() {
            if (!name__set) {
                StringBuilder _message = new StringBuilder("Missing required fields:");
                if (!name__set) {
                    _message.append(" name");
                }
                throw new IllegalStateException(_message.toString());
            }
            return new Tag(name, size);
        }
    }
}
