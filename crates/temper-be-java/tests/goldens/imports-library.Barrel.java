package imports_library;

import modules.helpers.Tank;
import temper.core.Nullable;

final class Barrel implements Tank {
    public final String name;
    public final int size;
    public int level;

    public Barrel(String name, int size, int level) {
        this.name = name;
        this.size = size;
        this.level = level;
    }

    public int drain() {
        this.level = this.level - 1;
        return this.level;
    }

    public String getName() {
        return this.name;
    }

    public int getSize() {
        return this.size;
    }

    public int getLevel() {
        return this.level;
    }

    public void setLevel(int newLevel) {
        this.level = newLevel;
    }

    public static final class Builder {
        @Nullable String name;

        public Builder name(String name) {
            this.name = name;
            return this;
        }

        int size;
        boolean size__set;

        public Builder size(int size) {
            size__set = true;
            this.size = size;
            return this;
        }

        int level;
        boolean level__set;

        public Builder level(int level) {
            level__set = true;
            this.level = level;
            return this;
        }

        public Barrel build() {
            if (name == null || !size__set || !level__set) {
                StringBuilder _message = new StringBuilder("Missing required fields:");
                if (name == null) {
                    _message.append(" name");
                }
                if (!size__set) {
                    _message.append(" size");
                }
                if (!level__set) {
                    _message.append(" level");
                }
                throw new IllegalStateException(_message.toString());
            }
            return new Barrel(name, size, level);
        }
    }
}
