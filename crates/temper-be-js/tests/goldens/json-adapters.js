import { panic, type } from "@temperlang/core";
import {
  InterchangeContext,
  JsonAdapter,
  JsonDecodingContext,
  JsonObject,
  JsonProducer,
  JsonString,
  JsonSyntaxTree,
  JsonTextProducer,
  NullInterchangeContext,
  OrNullJsonAdapter,
  booleanJsonAdapter,
  decodeFromJson,
  float64JsonAdapter,
  int32JsonAdapter,
  int64JsonAdapter,
  listJsonAdapter,
  parseJson,
  stringJsonAdapter,
} from "@temperlang/std/json";

/**
 * @template T
 * @param {JsonAdapter<T>} adapter
 * @param {T} value
 * @returns {string}
 */
function encode(adapter, value) {
  const p = new JsonTextProducer();
  adapter.encodeToJson(value, /** @type {JsonProducer} */ (/** @type {unknown} */ (p)));
  return p.toJsonString();
}

/**
 * @template T
 * @param {JsonAdapter<T>} adapter
 * @param {string} text
 * @returns {T | null}
 */
function decode(adapter, text) {
  const t$1 = adapter;
  /** @type {JsonSyntaxTree} */
  let t$0;
  {
    /** @type {JsonSyntaxTree} */
    let t;
    const subject = parseJson(text);
    if (subject == null) {
      return null;
    } else {
      t = subject;
    }
    t$0 = t;
  }
  return decodeFromJson(t$1, t$0, /** @type {InterchangeContext} */ (/** @type {unknown} */ (NullInterchangeContext.instance)));
}

/**
 * @template T
 * @param {JsonAdapter<T>} adapter
 * @param {T} value
 */
function roundTrip(adapter, value) {
  const text = encode(adapter, value);
  const back = decode(adapter, text) ?? panic();
  const again = encode(adapter, back);
  console.log(again === text ? text : `${text} became ${again}`);
}

class PointJsonAdapter extends type(JsonAdapter) {
  /**
   * @param {Point} x
   * @param {JsonProducer} p
   */
  encodeToJson(x, p) {
    x.encodeToJson(p);
  }

  /**
   * @param {JsonSyntaxTree} t
   * @param {JsonDecodingContext} d
   * @returns {Point | null}
   */
  decodeFromJson(t, d) {
    return Point.decodeFromJson(t, d);
  }
}

class Point extends type() {
  /** @type {number} */
  #x;
  /** @type {number} */
  #y;

  /**
   * @param {{ x: number, y: number }} props
   * @returns {Point}
   */
  static new(props) {
    return new Point(props.x, props.y);
  }

  /**
   * @param {number} x
   * @param {number} y
   */
  constructor(x, y) {
    super();
    this.#x = x;
    this.#y = y;
  }

  /** @returns {number} */
  get x() {
    return this.#x;
  }

  /** @returns {number} */
  get y() {
    return this.#y;
  }

  /** @param {JsonProducer} p */
  encodeToJson(p) {
    p.startObject();
    p.objectKey("x");
    p.int32Value(this.#x);
    p.objectKey("y");
    p.int32Value(this.#y);
    p.endObject();
  }

  /**
   * @param {JsonSyntaxTree} t
   * @param {JsonDecodingContext} d
   * @returns {Point | null}
   */
  static decodeFromJson(t, d) {
    /** @type {JsonObject} */
    let obj;
    const subject = d.expectObject(t);
    if (subject == null) {
      return null;
    } else {
      obj = subject;
    }
    /** @type {number} */
    let x;
    const subject2 = d.decodeProperty(obj, "x", int32JsonAdapter());
    if (subject2 == null) {
      return null;
    } else {
      x = subject2;
    }
    /** @type {number} */
    let y;
    const subject3 = d.decodeProperty(obj, "y", int32JsonAdapter());
    if (subject3 == null) {
      return null;
    } else {
      y = subject3;
    }
    return new Point(x, y);
  }

  /** @returns {JsonAdapter<Point>} */
  static jsonAdapter() {
    return /** @type {JsonAdapter<Point>} */ (/** @type {unknown} */ (new PointJsonAdapter()));
  }
}

class RecordJsonAdapter extends type(JsonAdapter) {
  /**
   * @param {Record} x
   * @param {JsonProducer} p
   */
  encodeToJson(x, p) {
    x.encodeToJson(p);
  }

  /**
   * @param {JsonSyntaxTree} t
   * @param {JsonDecodingContext} d
   * @returns {Record | null}
   */
  decodeFromJson(t, d) {
    return Record.decodeFromJson(t, d);
  }
}

class Record extends type() {
  /** @type {string} */
  #name;
  /** @type {boolean} */
  #active;
  /** @type {number} */
  #score;
  /** @type {bigint} */
  #big;
  /** @type {string | null} */
  #nickname;
  /** @type {readonly Point[]} */
  #points;

  /**
   * @param {{ name: string, active: boolean, score: number, big: bigint, nickname: string | null, points: readonly Point[] }} props
   * @returns {Record}
   */
  static new(props) {
    return new Record(props.name, props.active, props.score, props.big, props.nickname, props.points);
  }

  /**
   * @param {string} name
   * @param {boolean} active
   * @param {number} score
   * @param {bigint} big
   * @param {string | null} nickname
   * @param {readonly Point[]} points
   */
  constructor(name, active, score, big, nickname, points) {
    super();
    this.#name = name;
    this.#active = active;
    this.#score = score;
    this.#big = big;
    this.#nickname = nickname;
    this.#points = points;
  }

  /** @returns {string} */
  get name() {
    return this.#name;
  }

  /** @returns {boolean} */
  get active() {
    return this.#active;
  }

  /** @returns {number} */
  get score() {
    return this.#score;
  }

  /** @returns {bigint} */
  get big() {
    return this.#big;
  }

  /** @returns {string | null} */
  get nickname() {
    return this.#nickname;
  }

  /** @returns {readonly Point[]} */
  get points() {
    return this.#points;
  }

  /** @param {JsonProducer} p */
  encodeToJson(p) {
    p.startObject();
    p.objectKey("name");
    p.stringValue(this.#name);
    p.objectKey("is-active");
    p.booleanValue(this.#active);
    p.objectKey("score");
    p.float64Value(this.#score);
    p.objectKey("big");
    p.int64Value(this.#big);
    p.objectKey("nickname");
    new OrNullJsonAdapter(stringJsonAdapter()).encodeToJson(this.#nickname, p);
    p.objectKey("points");
    listJsonAdapter(Point.jsonAdapter()).encodeToJson(this.#points, p);
    p.endObject();
  }

  /**
   * @param {JsonSyntaxTree} t
   * @param {JsonDecodingContext} d
   * @returns {Record | null}
   */
  static decodeFromJson(t, d) {
    /** @type {JsonObject} */
    let obj;
    const subject = d.expectObject(t);
    if (subject == null) {
      return null;
    } else {
      obj = subject;
    }
    /** @type {string} */
    let name;
    const subject2 = d.decodeProperty(obj, "name", stringJsonAdapter());
    if (subject2 == null) {
      return null;
    } else {
      name = subject2;
    }
    /** @type {boolean} */
    let active;
    const subject3 = d.decodeProperty(obj, "is-active", booleanJsonAdapter());
    if (subject3 == null) {
      return null;
    } else {
      active = subject3;
    }
    /** @type {number} */
    let score;
    const subject4 = d.decodeProperty(obj, "score", float64JsonAdapter());
    if (subject4 == null) {
      return null;
    } else {
      score = subject4;
    }
    /** @type {bigint} */
    let big;
    const subject5 = d.decodeProperty(obj, "big", int64JsonAdapter());
    if (subject5 == null) {
      return null;
    } else {
      big = subject5;
    }
    const nickname = d.decodeProperty(obj, "nickname", /** @type {JsonAdapter<string | null>} */ (/** @type {unknown} */ (new OrNullJsonAdapter(stringJsonAdapter()))));
    if (d.failed) {
      return null;
    }
    /** @type {readonly Point[]} */
    let points;
    /** @type {readonly Point[] | null} */
    const subject6 = d.decodeProperty(obj, "points", listJsonAdapter(Point.jsonAdapter()));
    if (subject6 == null) {
      return null;
    } else {
      points = subject6;
    }
    return new Record(name, active, score, big, nickname, points);
  }

  /** @returns {JsonAdapter<Record>} */
  static jsonAdapter() {
    return /** @type {JsonAdapter<Record>} */ (/** @type {unknown} */ (new RecordJsonAdapter()));
  }
}

class CircleJsonAdapter extends type(JsonAdapter) {
  /**
   * @param {Circle} x
   * @param {JsonProducer} p
   */
  encodeToJson(x, p) {
    x.encodeToJson(p);
  }

  /**
   * @param {JsonSyntaxTree} t
   * @param {JsonDecodingContext} d
   * @returns {Circle | null}
   */
  decodeFromJson(t, d) {
    return Circle.decodeFromJson(t, d);
  }
}

class Shape extends type() {
  /** @type {(p: JsonProducer) => void} */
  encodeToJson = /** @type {any} */ (undefined);

  /**
   * @param {JsonSyntaxTree} t
   * @param {JsonDecodingContext} d
   * @returns {Shape | null}
   */
  static decodeFromJson(t, d) {
    {
      /** @type {JsonObject} */
      let obj;
      const subject = d.expectObject(t);
      if (subject == null) {
        return null;
      } else {
        obj = subject;
      }
      const valueForRadius = obj.propertyValueOrNull("radius");
      {
        if (valueForRadius != null) {
          return /** @type {Shape | null} */ (/** @type {unknown} */ (Circle.jsonAdapter().decodeFromJson(/** @type {JsonSyntaxTree} */ (/** @type {unknown} */ (obj)), d)));
        }
        if (valueForRadius == null) {
          return /** @type {Shape | null} */ (/** @type {unknown} */ (Rect.jsonAdapter().decodeFromJson(/** @type {JsonSyntaxTree} */ (/** @type {unknown} */ (obj)), d)));
        }
      }
      d.failed = true;
      return null;
    }
  }

  /** @returns {JsonAdapter<Shape>} */
  static jsonAdapter() {
    return /** @type {JsonAdapter<Shape>} */ (/** @type {unknown} */ (new ShapeJsonAdapter()));
  }
}

class Circle extends type(Shape) {
  /** @type {number} */
  #radius;

  /** @param {number} radius */
  constructor(radius) {
    super();
    this.#radius = radius;
  }

  /** @returns {number} */
  get radius() {
    return this.#radius;
  }

  /** @param {JsonProducer} p */
  encodeToJson(p) {
    p.startObject();
    p.objectKey("radius");
    p.int32Value(this.#radius);
    p.endObject();
  }

  /**
   * @param {JsonSyntaxTree} t
   * @param {JsonDecodingContext} d
   * @returns {Circle | null}
   */
  static decodeFromJson(t, d) {
    /** @type {JsonObject} */
    let obj;
    const subject = d.expectObject(t);
    if (subject == null) {
      return null;
    } else {
      obj = subject;
    }
    /** @type {number} */
    let radius;
    const subject2 = d.decodeProperty(obj, "radius", int32JsonAdapter());
    if (subject2 == null) {
      return null;
    } else {
      radius = subject2;
    }
    return new Circle(radius);
  }

  /** @returns {JsonAdapter<Circle>} */
  static jsonAdapter() {
    return /** @type {JsonAdapter<Circle>} */ (/** @type {unknown} */ (new CircleJsonAdapter()));
  }
}

class RectJsonAdapter extends type(JsonAdapter) {
  /**
   * @param {Rect} x
   * @param {JsonProducer} p
   */
  encodeToJson(x, p) {
    x.encodeToJson(p);
  }

  /**
   * @param {JsonSyntaxTree} t
   * @param {JsonDecodingContext} d
   * @returns {Rect | null}
   */
  decodeFromJson(t, d) {
    return Rect.decodeFromJson(t, d);
  }
}

class Rect extends type(Shape) {
  /** @type {number} */
  #width;
  /** @type {number} */
  #height;

  /**
   * @param {{ width: number, height: number }} props
   * @returns {Rect}
   */
  static new(props) {
    return new Rect(props.width, props.height);
  }

  /**
   * @param {number} width
   * @param {number} height
   */
  constructor(width, height) {
    super();
    this.#width = width;
    this.#height = height;
  }

  /** @returns {number} */
  get width() {
    return this.#width;
  }

  /** @returns {number} */
  get height() {
    return this.#height;
  }

  /** @param {JsonProducer} p */
  encodeToJson(p) {
    p.startObject();
    p.objectKey("width");
    p.int32Value(this.#width);
    p.objectKey("height");
    p.int32Value(this.#height);
    p.endObject();
  }

  /**
   * @param {JsonSyntaxTree} t
   * @param {JsonDecodingContext} d
   * @returns {Rect | null}
   */
  static decodeFromJson(t, d) {
    /** @type {JsonObject} */
    let obj;
    const subject = d.expectObject(t);
    if (subject == null) {
      return null;
    } else {
      obj = subject;
    }
    /** @type {number} */
    let width;
    const subject2 = d.decodeProperty(obj, "width", int32JsonAdapter());
    if (subject2 == null) {
      return null;
    } else {
      width = subject2;
    }
    /** @type {number} */
    let height;
    const subject3 = d.decodeProperty(obj, "height", int32JsonAdapter());
    if (subject3 == null) {
      return null;
    } else {
      height = subject3;
    }
    return new Rect(width, height);
  }

  /** @returns {JsonAdapter<Rect>} */
  static jsonAdapter() {
    return /** @type {JsonAdapter<Rect>} */ (/** @type {unknown} */ (new RectJsonAdapter()));
  }
}

class ShapeJsonAdapter extends type(JsonAdapter) {
  /**
   * @param {Shape} x
   * @param {JsonProducer} p
   */
  encodeToJson(x, p) {
    x.encodeToJson(p);
  }

  /**
   * @param {JsonSyntaxTree} t
   * @param {JsonDecodingContext} d
   * @returns {Shape | null}
   */
  decodeFromJson(t, d) {
    return Shape.decodeFromJson(t, d);
  }
}

class HelloJsonAdapter extends type(JsonAdapter) {
  /**
   * @param {Hello} x
   * @param {JsonProducer} p
   */
  encodeToJson(x, p) {
    x.encodeToJson(p);
  }

  /**
   * @param {JsonSyntaxTree} t
   * @param {JsonDecodingContext} d
   * @returns {Hello | null}
   */
  decodeFromJson(t, d) {
    return Hello.decodeFromJson(t, d);
  }
}

class Message extends type() {
  /** @type {(p: JsonProducer) => void} */
  encodeToJson = /** @type {any} */ (undefined);

  /**
   * @param {JsonSyntaxTree} t
   * @param {JsonDecodingContext} d
   * @returns {Message | null}
   */
  static decodeFromJson(t, d) {
    {
      /** @type {JsonObject} */
      let obj;
      const subject = d.expectObject(t);
      if (subject == null) {
        return null;
      } else {
        obj = subject;
      }
      const valueForKind = obj.propertyValueOrNull("kind");
      {
        if (valueForKind != null && valueForKind instanceof JsonString) {
          const subject2 = /** @type {JsonString} */ (/** @type {unknown} */ (valueForKind)).content;
          if (subject2 === "hello") {
            return /** @type {Message | null} */ (/** @type {unknown} */ (Hello.jsonAdapter().decodeFromJson(/** @type {JsonSyntaxTree} */ (/** @type {unknown} */ (obj)), d)));
          } else if (subject2 === "bye") {
            return /** @type {Message | null} */ (/** @type {unknown} */ (Bye.jsonAdapter().decodeFromJson(/** @type {JsonSyntaxTree} */ (/** @type {unknown} */ (obj)), d)));
          }
        }
      }
      d.failed = true;
      return null;
    }
  }

  /** @returns {JsonAdapter<Message>} */
  static jsonAdapter() {
    return /** @type {JsonAdapter<Message>} */ (/** @type {unknown} */ (new MessageJsonAdapter()));
  }
}

class Hello extends type(Message) {
  /** @type {string} */
  #text;

  /** @param {string} text */
  constructor(text) {
    super();
    this.#text = text;
  }

  /** @returns {string} */
  get text() {
    return this.#text;
  }

  /** @param {JsonProducer} p */
  encodeToJson(p) {
    p.startObject();
    p.objectKey("text");
    p.stringValue(this.#text);
    p.objectKey("kind");
    p.stringValue("hello");
    p.endObject();
  }

  /**
   * @param {JsonSyntaxTree} t
   * @param {JsonDecodingContext} d
   * @returns {Hello | null}
   */
  static decodeFromJson(t, d) {
    /** @type {JsonObject} */
    let obj;
    const subject = d.expectObject(t);
    if (subject == null) {
      return null;
    } else {
      obj = subject;
    }
    /** @type {string} */
    let text;
    const subject2 = d.decodeProperty(obj, "text", stringJsonAdapter());
    if (subject2 == null) {
      return null;
    } else {
      text = subject2;
    }
    return new Hello(text);
  }

  /** @returns {JsonAdapter<Hello>} */
  static jsonAdapter() {
    return /** @type {JsonAdapter<Hello>} */ (/** @type {unknown} */ (new HelloJsonAdapter()));
  }
}

class ByeJsonAdapter extends type(JsonAdapter) {
  /**
   * @param {Bye} x
   * @param {JsonProducer} p
   */
  encodeToJson(x, p) {
    x.encodeToJson(p);
  }

  /**
   * @param {JsonSyntaxTree} t
   * @param {JsonDecodingContext} d
   * @returns {Bye | null}
   */
  decodeFromJson(t, d) {
    return Bye.decodeFromJson(t, d);
  }
}

class Bye extends type(Message) {
  /** @type {string} */
  #text;

  /** @param {string} text */
  constructor(text) {
    super();
    this.#text = text;
  }

  /** @returns {string} */
  get text() {
    return this.#text;
  }

  /** @param {JsonProducer} p */
  encodeToJson(p) {
    p.startObject();
    p.objectKey("text");
    p.stringValue(this.#text);
    p.objectKey("kind");
    p.stringValue("bye");
    p.endObject();
  }

  /**
   * @param {JsonSyntaxTree} t
   * @param {JsonDecodingContext} d
   * @returns {Bye | null}
   */
  static decodeFromJson(t, d) {
    /** @type {JsonObject} */
    let obj;
    const subject = d.expectObject(t);
    if (subject == null) {
      return null;
    } else {
      obj = subject;
    }
    /** @type {string} */
    let text;
    const subject2 = d.decodeProperty(obj, "text", stringJsonAdapter());
    if (subject2 == null) {
      return null;
    } else {
      text = subject2;
    }
    return new Bye(text);
  }

  /** @returns {JsonAdapter<Bye>} */
  static jsonAdapter() {
    return /** @type {JsonAdapter<Bye>} */ (/** @type {unknown} */ (new ByeJsonAdapter()));
  }
}

class MessageJsonAdapter extends type(JsonAdapter) {
  /**
   * @param {Message} x
   * @param {JsonProducer} p
   */
  encodeToJson(x, p) {
    x.encodeToJson(p);
  }

  /**
   * @param {JsonSyntaxTree} t
   * @param {JsonDecodingContext} d
   * @returns {Message | null}
   */
  decodeFromJson(t, d) {
    return Message.decodeFromJson(t, d);
  }
}

class PositiveJsonAdapter extends type(JsonAdapter) {
  /**
   * @param {Positive} x
   * @param {JsonProducer} p
   */
  encodeToJson(x, p) {
    x.encodeToJson(p);
  }

  /**
   * @param {JsonSyntaxTree} t
   * @param {JsonDecodingContext} d
   * @returns {Positive | null}
   */
  decodeFromJson(t, d) {
    return Positive.decodeFromJson(t, d);
  }
}

class Positive extends type() {
  /** @type {number} */
  #n;

  /** @param {number} n */
  constructor(n) {
    super();
    if (n <= 0) {
      panic();
    }
    this.#n = n;
  }

  /** @returns {number} */
  get n() {
    return this.#n;
  }

  /** @param {JsonProducer} p */
  encodeToJson(p) {
    p.startObject();
    p.objectKey("n");
    p.int32Value(this.#n);
    p.endObject();
  }

  /**
   * @param {JsonSyntaxTree} t
   * @param {JsonDecodingContext} d
   * @returns {Positive | null}
   */
  static decodeFromJson(t, d) {
    /** @type {JsonObject} */
    let obj;
    const subject = d.expectObject(t);
    if (subject == null) {
      return null;
    } else {
      obj = subject;
    }
    /** @type {number} */
    let n;
    const subject2 = d.decodeProperty(obj, "n", int32JsonAdapter());
    if (subject2 == null) {
      return null;
    } else {
      n = subject2;
    }
    return new Positive(n);
  }

  /** @returns {JsonAdapter<Positive>} */
  static jsonAdapter() {
    return /** @type {JsonAdapter<Positive>} */ (/** @type {unknown} */ (new PositiveJsonAdapter()));
  }
}

class BranchJsonAdapter extends type(JsonAdapter) {
  /**
   * @param {Branch} x
   * @param {JsonProducer} p
   */
  encodeToJson(x, p) {
    x.encodeToJson(p);
  }

  /**
   * @param {JsonSyntaxTree} t
   * @param {JsonDecodingContext} d
   * @returns {Branch | null}
   */
  decodeFromJson(t, d) {
    return Branch.decodeFromJson(t, d);
  }
}

class Tree extends type() {
  /** @type {(p: JsonProducer) => void} */
  encodeToJson = /** @type {any} */ (undefined);

  /**
   * @param {JsonSyntaxTree} t
   * @param {JsonDecodingContext} d
   * @returns {Tree | null}
   */
  static decodeFromJson(t, d) {
    {
      /** @type {JsonObject} */
      let obj;
      const subject = d.expectObject(t);
      if (subject == null) {
        return null;
      } else {
        obj = subject;
      }
      const valueForLeft = obj.propertyValueOrNull("left");
      {
        if (valueForLeft != null) {
          return /** @type {Tree | null} */ (/** @type {unknown} */ (Branch.jsonAdapter().decodeFromJson(/** @type {JsonSyntaxTree} */ (/** @type {unknown} */ (obj)), d)));
        }
        if (valueForLeft == null) {
          return /** @type {Tree | null} */ (/** @type {unknown} */ (Leaf.jsonAdapter().decodeFromJson(/** @type {JsonSyntaxTree} */ (/** @type {unknown} */ (obj)), d)));
        }
      }
      d.failed = true;
      return null;
    }
  }

  /** @returns {JsonAdapter<Tree>} */
  static jsonAdapter() {
    return /** @type {JsonAdapter<Tree>} */ (/** @type {unknown} */ (new TreeJsonAdapter()));
  }
}

class Branch extends type(Tree) {
  /** @type {Tree} */
  #left;
  /** @type {Tree} */
  #right;

  /**
   * @param {{ left: Tree, right: Tree }} props
   * @returns {Branch}
   */
  static new(props) {
    return new Branch(props.left, props.right);
  }

  /**
   * @param {Tree} left
   * @param {Tree} right
   */
  constructor(left, right) {
    super();
    this.#left = left;
    this.#right = right;
  }

  /** @returns {Tree} */
  get left() {
    return this.#left;
  }

  /** @returns {Tree} */
  get right() {
    return this.#right;
  }

  /** @param {JsonProducer} p */
  encodeToJson(p) {
    p.startObject();
    p.objectKey("left");
    Tree.jsonAdapter().encodeToJson(this.#left, p);
    p.objectKey("right");
    Tree.jsonAdapter().encodeToJson(this.#right, p);
    p.endObject();
  }

  /**
   * @param {JsonSyntaxTree} t
   * @param {JsonDecodingContext} d
   * @returns {Branch | null}
   */
  static decodeFromJson(t, d) {
    /** @type {JsonObject} */
    let obj;
    const subject = d.expectObject(t);
    if (subject == null) {
      return null;
    } else {
      obj = subject;
    }
    /** @type {Tree} */
    let left;
    const subject2 = d.decodeProperty(obj, "left", Tree.jsonAdapter());
    if (subject2 == null) {
      return null;
    } else {
      left = subject2;
    }
    /** @type {Tree} */
    let right;
    const subject3 = d.decodeProperty(obj, "right", Tree.jsonAdapter());
    if (subject3 == null) {
      return null;
    } else {
      right = subject3;
    }
    return new Branch(left, right);
  }

  /** @returns {JsonAdapter<Branch>} */
  static jsonAdapter() {
    return /** @type {JsonAdapter<Branch>} */ (/** @type {unknown} */ (new BranchJsonAdapter()));
  }
}

class LeafJsonAdapter extends type(JsonAdapter) {
  /**
   * @param {Leaf} x
   * @param {JsonProducer} p
   */
  encodeToJson(x, p) {
    x.encodeToJson(p);
  }

  /**
   * @param {JsonSyntaxTree} t
   * @param {JsonDecodingContext} d
   * @returns {Leaf | null}
   */
  decodeFromJson(t, d) {
    return Leaf.decodeFromJson(t, d);
  }
}

class Leaf extends type(Tree) {
  /** @type {Positive} */
  #value;

  /** @param {Positive} value */
  constructor(value) {
    super();
    this.#value = value;
  }

  /** @returns {Positive} */
  get value() {
    return this.#value;
  }

  /** @param {JsonProducer} p */
  encodeToJson(p) {
    p.startObject();
    p.objectKey("value");
    Positive.jsonAdapter().encodeToJson(this.#value, p);
    p.endObject();
  }

  /**
   * @param {JsonSyntaxTree} t
   * @param {JsonDecodingContext} d
   * @returns {Leaf | null}
   */
  static decodeFromJson(t, d) {
    /** @type {JsonObject} */
    let obj;
    const subject = d.expectObject(t);
    if (subject == null) {
      return null;
    } else {
      obj = subject;
    }
    /** @type {Positive} */
    let value;
    const subject2 = d.decodeProperty(obj, "value", Positive.jsonAdapter());
    if (subject2 == null) {
      return null;
    } else {
      value = subject2;
    }
    return new Leaf(value);
  }

  /** @returns {JsonAdapter<Leaf>} */
  static jsonAdapter() {
    return /** @type {JsonAdapter<Leaf>} */ (/** @type {unknown} */ (new LeafJsonAdapter()));
  }
}

class TreeJsonAdapter extends type(JsonAdapter) {
  /**
   * @param {Tree} x
   * @param {JsonProducer} p
   */
  encodeToJson(x, p) {
    x.encodeToJson(p);
  }

  /**
   * @param {JsonSyntaxTree} t
   * @param {JsonDecodingContext} d
   * @returns {Tree | null}
   */
  decodeFromJson(t, d) {
    return Tree.decodeFromJson(t, d);
  }
}

class CelsiusJsonAdapter extends type(JsonAdapter) {
  /**
   * @param {Celsius} x
   * @param {JsonProducer} p
   */
  encodeToJson(x, p) {
    x.encodeToJson(p);
  }

  /**
   * @param {JsonSyntaxTree} t
   * @param {JsonDecodingContext} d
   * @returns {Celsius | null}
   */
  decodeFromJson(t, d) {
    return Celsius.decodeFromJson(t, d);
  }
}

class Celsius extends type() {
  /** @type {number} */
  #degrees;

  /** @param {number} degrees */
  constructor(degrees) {
    super();
    this.#degrees = degrees;
  }

  /** @returns {number} */
  get degrees() {
    return this.#degrees;
  }

  /** @param {JsonProducer} p */
  encodeToJson(p) {
    p.int32Value(this.#degrees);
  }

  /**
   * @param {JsonSyntaxTree} t
   * @param {JsonDecodingContext} d
   * @returns {Celsius | null}
   */
  static decodeFromJson(t, d) {
    /** @type {number} */
    let t$2;
    {
      /** @type {number} */
      let t2;
      const subject = int32JsonAdapter().decodeFromJson(t, d);
      if (subject == null) {
        return null;
      } else {
        t2 = subject;
      }
      t$2 = t2;
    }
    return new Celsius(t$2);
  }

  /** @returns {JsonAdapter<Celsius>} */
  static jsonAdapter() {
    return /** @type {JsonAdapter<Celsius>} */ (/** @type {unknown} */ (new CelsiusJsonAdapter()));
  }
}

roundTrip(Point.jsonAdapter(), new Point(1, -2));
roundTrip(Record.jsonAdapter(), new Record("Ada", true, 1.5, 123456789012n, null, Object.freeze([new Point(3, 4)])));
/** @type {readonly Shape[]} */
const shapes = Object.freeze([new Circle(2), new Rect(3, 4)]);
roundTrip(listJsonAdapter(Shape.jsonAdapter()), shapes);
/** @type {readonly Message[]} */
const messages = Object.freeze([new Hello("hi"), new Bye("so long")]);
roundTrip(listJsonAdapter(Message.jsonAdapter()), messages);
roundTrip(Celsius.jsonAdapter(), new Celsius(21));
const tree = new Branch(new Leaf(new Positive(1)), new Branch(new Leaf(new Positive(2)), new Leaf(new Positive(3))));
roundTrip(Tree.jsonAdapter(), tree);
const shape = decode(Shape.jsonAdapter(), '{"height": 6, "width": 5}') ?? panic();
{
  if (shape instanceof Rect) {
    console.log(`rect ${/** @type {Rect} */ (/** @type {unknown} */ (shape)).width}x${/** @type {Rect} */ (/** @type {unknown} */ (shape)).height}`);
  } else {
    console.log("not a rect");
  }
}
const record = decode(Record.jsonAdapter(), '{"name": "Bo", "is-active": false, "score": 2, "big": 7, "nickname": "B", "points": []}') ?? panic();
console.log(`${record.name} ${record.active} ${record.nickname ?? "none"} ${record.points.length}`);
const noY = decode(Point.jsonAdapter(), '{"x": 1}');
console.log(noY == null ? "no y" : "decoded");
const noKind = decode(Message.jsonAdapter(), '{"kind": "what", "text": "?"}');
console.log(noKind == null ? "no such kind" : "decoded");
const notPoint = decode(Point.jsonAdapter(), "[1, 2]");
/** @type {readonly Point[] | null} */
const badPoints = decode(listJsonAdapter(Point.jsonAdapter()), '[{"x": 1, "y": 2}, {"x": true, "y": 2}]');
const badRecord = decode(Record.jsonAdapter(), '{"name": "Cy", "is-active": true, "score": 1, "big": 1, "nickname": null, "points": [{"x": 1}]}');
console.log(`${notPoint == null} ${badPoints == null} ${badRecord == null}`);
const notPositive = decode(Positive.jsonAdapter(), '{"n": "one"}');
const noTree = decode(Tree.jsonAdapter(), '{"other": 1}');
const badLeaf = decode(Tree.jsonAdapter(), '{"left": {"value": {"n": 1}}, "right": {"value": []}}');
console.log(`${notPositive == null} ${noTree == null} ${badLeaf == null}`);
