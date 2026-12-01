package json_adapters;

import temper.core.Nullable;
import temper.std.json.JsonAdapter;
import temper.std.json.JsonDecodingContext;
import temper.std.json.JsonObject;
import temper.std.json.JsonProducer;
import temper.std.json.JsonSyntaxTree;

final class Branch implements Tree {
    public final Tree left;
    public final Tree right;

    public Branch(Tree left, Tree right) {
        this.left = left;
        this.right = right;
    }

    public void encodeToJson(JsonProducer p) {
        p.startObject();
        p.objectKey("left");
        Tree.jsonAdapter().encodeToJson(this.left, p);
        p.objectKey("right");
        Tree.jsonAdapter().encodeToJson(this.right, p);
        p.endObject();
    }

    public static @Nullable Branch decodeFromJson(JsonSyntaxTree t, JsonDecodingContext d) {
        JsonObject obj;
        @Nullable JsonObject subject = d.expectObject(t);
        if (subject == null) {
            return null;
        } else {
            obj = subject;
        }
        Tree left;
        @Nullable Tree subject2 = d.decodeProperty(obj, "left", Tree.jsonAdapter());
        if (subject2 == null) {
            return null;
        } else {
            left = subject2;
        }
        Tree right;
        @Nullable Tree subject3 = d.decodeProperty(obj, "right", Tree.jsonAdapter());
        if (subject3 == null) {
            return null;
        } else {
            right = subject3;
        }
        return new Branch(left, right);
    }

    public static JsonAdapter<Branch> jsonAdapter() {
        return new BranchJsonAdapter();
    }

    public Tree getLeft() {
        return this.left;
    }

    public Tree getRight() {
        return this.right;
    }

    public static final class Builder {
        Tree left;

        public Builder left(Tree left) {
            this.left = left;
            return this;
        }

        Tree right;

        public Builder right(Tree right) {
            this.right = right;
            return this;
        }

        public Branch build() {
            if (left == null || right == null) {
                StringBuilder _message = new StringBuilder("Missing required fields:");
                if (left == null) {
                    _message.append(" left");
                }
                if (right == null) {
                    _message.append(" right");
                }
                throw new IllegalStateException(_message.toString());
            }
            return new Branch(left, right);
        }
    }
}
