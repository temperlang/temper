import { panic, requireInstanceOf, type } from "@temperlang/core";
import {
  InterchangeContext,
  JsonAdapter,
  JsonBoolean,
  JsonNull,
  JsonNumeric,
  JsonObject,
  JsonProducer,
  JsonString,
  JsonSyntaxTree,
  JsonTextProducer,
  NullInterchangeContext,
  OrNullJsonAdapter,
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
  return adapter.decodeFromJson(t$0, /** @type {InterchangeContext} */ (/** @type {unknown} */ (NullInterchangeContext.instance)));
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
   * @param {InterchangeContext} ic
   * @returns {Point | null}
   */
  decodeFromJson(t, ic) {
    return Point.decodeFromJson(t, ic);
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
   * @param {InterchangeContext} ic
   * @returns {Point | null}
   */
  static decodeFromJson(t, ic) {
    /** @type {JsonObject} */
    let obj;
    if (t instanceof JsonObject) {
      obj = /** @type {JsonObject} */ (/** @type {unknown} */ (t));
    } else {
      return null;
    }
    /** @type {JsonSyntaxTree} */
    let xTree;
    const subject = obj.propertyValueOrNull("x");
    if (subject == null) {
      return null;
    } else {
      xTree = subject;
    }
    /** @type {JsonNumeric} */
    let xJson;
    if (xTree instanceof JsonNumeric) {
      xJson = /** @type {JsonNumeric} */ (/** @type {unknown} */ (xTree));
    } else {
      return null;
    }
    /** @type {number} */
    let x;
    const subject2 = xJson.asInt32();
    if (subject2 == null) {
      return null;
    } else {
      x = subject2;
    }
    /** @type {JsonSyntaxTree} */
    let yTree;
    const subject3 = obj.propertyValueOrNull("y");
    if (subject3 == null) {
      return null;
    } else {
      yTree = subject3;
    }
    /** @type {JsonNumeric} */
    let yJson;
    if (yTree instanceof JsonNumeric) {
      yJson = /** @type {JsonNumeric} */ (/** @type {unknown} */ (yTree));
    } else {
      return null;
    }
    /** @type {number} */
    let y;
    const subject4 = yJson.asInt32();
    if (subject4 == null) {
      return null;
    } else {
      y = subject4;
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
   * @param {InterchangeContext} ic
   * @returns {Record | null}
   */
  decodeFromJson(t, ic) {
    return Record.decodeFromJson(t, ic);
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
   * @param {InterchangeContext} ic
   * @returns {Record | null}
   */
  static decodeFromJson(t, ic) {
    /** @type {JsonObject} */
    let obj;
    if (t instanceof JsonObject) {
      obj = /** @type {JsonObject} */ (/** @type {unknown} */ (t));
    } else {
      return null;
    }
    /** @type {JsonSyntaxTree} */
    let nameTree;
    const subject = obj.propertyValueOrNull("name");
    if (subject == null) {
      return null;
    } else {
      nameTree = subject;
    }
    /** @type {JsonString} */
    let nameJson;
    if (nameTree instanceof JsonString) {
      nameJson = /** @type {JsonString} */ (/** @type {unknown} */ (nameTree));
    } else {
      return null;
    }
    const name = nameJson.content;
    /** @type {JsonSyntaxTree} */
    let activeTree;
    const subject2 = obj.propertyValueOrNull("is-active");
    if (subject2 == null) {
      return null;
    } else {
      activeTree = subject2;
    }
    /** @type {JsonBoolean} */
    let activeJson;
    if (activeTree instanceof JsonBoolean) {
      activeJson = /** @type {JsonBoolean} */ (/** @type {unknown} */ (activeTree));
    } else {
      return null;
    }
    const active = activeJson.content;
    /** @type {JsonSyntaxTree} */
    let scoreTree;
    const subject3 = obj.propertyValueOrNull("score");
    if (subject3 == null) {
      return null;
    } else {
      scoreTree = subject3;
    }
    /** @type {JsonNumeric} */
    let scoreJson;
    if (scoreTree instanceof JsonNumeric) {
      scoreJson = /** @type {JsonNumeric} */ (/** @type {unknown} */ (scoreTree));
    } else {
      return null;
    }
    /** @type {number} */
    let score;
    const subject4 = scoreJson.asFloat64();
    if (subject4 == null) {
      return null;
    } else {
      score = subject4;
    }
    /** @type {JsonSyntaxTree} */
    let bigTree;
    const subject5 = obj.propertyValueOrNull("big");
    if (subject5 == null) {
      return null;
    } else {
      bigTree = subject5;
    }
    /** @type {JsonNumeric} */
    let bigJson;
    if (bigTree instanceof JsonNumeric) {
      bigJson = /** @type {JsonNumeric} */ (/** @type {unknown} */ (bigTree));
    } else {
      return null;
    }
    /** @type {bigint} */
    let big;
    const subject6 = bigJson.asInt64();
    if (subject6 == null) {
      return null;
    } else {
      big = subject6;
    }
    /** @type {JsonSyntaxTree} */
    let nicknameTree;
    const subject7 = obj.propertyValueOrNull("nickname");
    if (subject7 == null) {
      return null;
    } else {
      nicknameTree = subject7;
    }
    /** @type {string | null} */
    let nickname;
    if (nicknameTree instanceof JsonNull) {
      nickname = null;
    } else {
      const subject8 = stringJsonAdapter().decodeFromJson(nicknameTree, ic);
      if (subject8 == null) {
        return null;
      } else {
        nickname = subject8;
      }
    }
    /** @type {readonly Point[]} */
    let points;
    /** @type {JsonSyntaxTree} */
    let t$1;
    {
      /** @type {JsonSyntaxTree} */
      let t2;
      const subject10 = obj.propertyValueOrNull("points");
      if (subject10 == null) {
        return null;
      } else {
        t2 = subject10;
      }
      t$1 = t2;
    }
    /** @type {readonly Point[] | null} */
    const subject9 = listJsonAdapter(Point.jsonAdapter()).decodeFromJson(t$1, ic);
    if (subject9 == null) {
      return null;
    } else {
      points = subject9;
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
   * @param {InterchangeContext} ic
   * @returns {Circle | null}
   */
  decodeFromJson(t, ic) {
    return Circle.decodeFromJson(t, ic);
  }
}

class Shape extends type() {
  /** @type {(p: JsonProducer) => void} */
  encodeToJson = /** @type {any} */ (undefined);

  /**
   * @param {JsonSyntaxTree} t
   * @param {InterchangeContext} ic
   * @returns {Shape | null}
   */
  static decodeFromJson(t, ic) {
    {
      /** @type {JsonObject} */
      let obj;
      if (t instanceof JsonObject) {
        obj = /** @type {JsonObject} */ (/** @type {unknown} */ (t));
      } else {
        return null;
      }
      const valueForRadius = obj.propertyValueOrNull("radius");
      {
        if (valueForRadius != null) {
          return /** @type {Shape | null} */ (/** @type {unknown} */ (Circle.jsonAdapter().decodeFromJson(/** @type {JsonSyntaxTree} */ (/** @type {unknown} */ (obj)), ic)));
        }
        if (valueForRadius == null) {
          return /** @type {Shape | null} */ (/** @type {unknown} */ (Rect.jsonAdapter().decodeFromJson(/** @type {JsonSyntaxTree} */ (/** @type {unknown} */ (obj)), ic)));
        }
      }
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
   * @param {InterchangeContext} ic
   * @returns {Circle | null}
   */
  static decodeFromJson(t, ic) {
    /** @type {JsonObject} */
    let obj;
    if (t instanceof JsonObject) {
      obj = /** @type {JsonObject} */ (/** @type {unknown} */ (t));
    } else {
      return null;
    }
    /** @type {JsonSyntaxTree} */
    let radiusTree;
    const subject = obj.propertyValueOrNull("radius");
    if (subject == null) {
      return null;
    } else {
      radiusTree = subject;
    }
    /** @type {JsonNumeric} */
    let radiusJson;
    if (radiusTree instanceof JsonNumeric) {
      radiusJson = /** @type {JsonNumeric} */ (/** @type {unknown} */ (radiusTree));
    } else {
      return null;
    }
    /** @type {number} */
    let radius;
    const subject2 = radiusJson.asInt32();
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
   * @param {InterchangeContext} ic
   * @returns {Rect | null}
   */
  decodeFromJson(t, ic) {
    return Rect.decodeFromJson(t, ic);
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
   * @param {InterchangeContext} ic
   * @returns {Rect | null}
   */
  static decodeFromJson(t, ic) {
    /** @type {JsonObject} */
    let obj;
    if (t instanceof JsonObject) {
      obj = /** @type {JsonObject} */ (/** @type {unknown} */ (t));
    } else {
      return null;
    }
    /** @type {JsonSyntaxTree} */
    let widthTree;
    const subject = obj.propertyValueOrNull("width");
    if (subject == null) {
      return null;
    } else {
      widthTree = subject;
    }
    /** @type {JsonNumeric} */
    let widthJson;
    if (widthTree instanceof JsonNumeric) {
      widthJson = /** @type {JsonNumeric} */ (/** @type {unknown} */ (widthTree));
    } else {
      return null;
    }
    /** @type {number} */
    let width;
    const subject2 = widthJson.asInt32();
    if (subject2 == null) {
      return null;
    } else {
      width = subject2;
    }
    /** @type {JsonSyntaxTree} */
    let heightTree;
    const subject3 = obj.propertyValueOrNull("height");
    if (subject3 == null) {
      return null;
    } else {
      heightTree = subject3;
    }
    /** @type {JsonNumeric} */
    let heightJson;
    if (heightTree instanceof JsonNumeric) {
      heightJson = /** @type {JsonNumeric} */ (/** @type {unknown} */ (heightTree));
    } else {
      return null;
    }
    /** @type {number} */
    let height;
    const subject4 = heightJson.asInt32();
    if (subject4 == null) {
      return null;
    } else {
      height = subject4;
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
   * @param {InterchangeContext} ic
   * @returns {Shape | null}
   */
  decodeFromJson(t, ic) {
    return Shape.decodeFromJson(t, ic);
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
   * @param {InterchangeContext} ic
   * @returns {Hello | null}
   */
  decodeFromJson(t, ic) {
    return Hello.decodeFromJson(t, ic);
  }
}

class Message extends type() {
  /** @type {(p: JsonProducer) => void} */
  encodeToJson = /** @type {any} */ (undefined);

  /**
   * @param {JsonSyntaxTree} t
   * @param {InterchangeContext} ic
   * @returns {Message | null}
   */
  static decodeFromJson(t, ic) {
    {
      /** @type {JsonObject} */
      let obj;
      if (t instanceof JsonObject) {
        obj = /** @type {JsonObject} */ (/** @type {unknown} */ (t));
      } else {
        return null;
      }
      const valueForKind = obj.propertyValueOrNull("kind");
      {
        if (valueForKind != null && valueForKind instanceof JsonString) {
          const subject = /** @type {JsonString} */ (/** @type {unknown} */ (valueForKind)).content;
          if (subject === "hello") {
            return /** @type {Message | null} */ (/** @type {unknown} */ (Hello.jsonAdapter().decodeFromJson(/** @type {JsonSyntaxTree} */ (/** @type {unknown} */ (obj)), ic)));
          } else if (subject === "bye") {
            return /** @type {Message | null} */ (/** @type {unknown} */ (Bye.jsonAdapter().decodeFromJson(/** @type {JsonSyntaxTree} */ (/** @type {unknown} */ (obj)), ic)));
          }
        }
      }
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
   * @param {InterchangeContext} ic
   * @returns {Hello | null}
   */
  static decodeFromJson(t, ic) {
    /** @type {JsonObject} */
    let obj;
    if (t instanceof JsonObject) {
      obj = /** @type {JsonObject} */ (/** @type {unknown} */ (t));
    } else {
      return null;
    }
    /** @type {JsonSyntaxTree} */
    let textTree;
    const subject = obj.propertyValueOrNull("text");
    if (subject == null) {
      return null;
    } else {
      textTree = subject;
    }
    /** @type {JsonString} */
    let textJson;
    if (textTree instanceof JsonString) {
      textJson = /** @type {JsonString} */ (/** @type {unknown} */ (textTree));
    } else {
      return null;
    }
    const text = textJson.content;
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
   * @param {InterchangeContext} ic
   * @returns {Bye | null}
   */
  decodeFromJson(t, ic) {
    return Bye.decodeFromJson(t, ic);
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
   * @param {InterchangeContext} ic
   * @returns {Bye | null}
   */
  static decodeFromJson(t, ic) {
    /** @type {JsonObject} */
    let obj;
    if (t instanceof JsonObject) {
      obj = /** @type {JsonObject} */ (/** @type {unknown} */ (t));
    } else {
      return null;
    }
    /** @type {JsonSyntaxTree} */
    let textTree;
    const subject = obj.propertyValueOrNull("text");
    if (subject == null) {
      return null;
    } else {
      textTree = subject;
    }
    /** @type {JsonString} */
    let textJson;
    if (textTree instanceof JsonString) {
      textJson = /** @type {JsonString} */ (/** @type {unknown} */ (textTree));
    } else {
      return null;
    }
    const text = textJson.content;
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
   * @param {InterchangeContext} ic
   * @returns {Message | null}
   */
  decodeFromJson(t, ic) {
    return Message.decodeFromJson(t, ic);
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
   * @param {InterchangeContext} ic
   * @returns {Celsius | null}
   */
  decodeFromJson(t, ic) {
    return Celsius.decodeFromJson(t, ic);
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
   * @param {InterchangeContext} ic
   * @returns {Celsius | null}
   */
  static decodeFromJson(t, ic) {
    /** @type {number} */
    let t$2;
    {
      /** @type {number} */
      let t2;
      const subject = requireInstanceOf(t, JsonNumeric).asInt32();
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
