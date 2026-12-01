import { panic, type } from "@temperlang/core";
import {
  InterchangeContext,
  JsonAdapter,
  JsonDecodingContext,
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
   * @returns {Point}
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
   * @returns {Point}
   */
  static decodeFromJson(t, d) {
    const obj = d.expectObject(t);
    const x = int32JsonAdapter().decodeFromJson(d.expectProperty(obj, "x"), d);
    const y = int32JsonAdapter().decodeFromJson(d.expectProperty(obj, "y"), d);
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
   * @returns {Record}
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
   * @returns {Record}
   */
  static decodeFromJson(t, d) {
    const obj = d.expectObject(t);
    const name = stringJsonAdapter().decodeFromJson(d.expectProperty(obj, "name"), d);
    const active = booleanJsonAdapter().decodeFromJson(d.expectProperty(obj, "is-active"), d);
    const score = float64JsonAdapter().decodeFromJson(d.expectProperty(obj, "score"), d);
    const big = int64JsonAdapter().decodeFromJson(d.expectProperty(obj, "big"), d);
    const nickname = new OrNullJsonAdapter(stringJsonAdapter()).decodeFromJson(d.expectProperty(obj, "nickname"), d);
    /** @type {readonly Point[]} */
    const points = listJsonAdapter(Point.jsonAdapter()).decodeFromJson(d.expectProperty(obj, "points"), d);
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
   * @returns {Circle}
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
   * @returns {Shape}
   */
  static decodeFromJson(t, d) {
    {
      const obj = d.expectObject(t);
      const valueForRadius = obj.propertyValueOrNull("radius");
      {
        if (valueForRadius != null) {
          return Circle.jsonAdapter().decodeFromJson(/** @type {JsonSyntaxTree} */ (/** @type {unknown} */ (obj)), d);
        }
        if (valueForRadius == null) {
          return Rect.jsonAdapter().decodeFromJson(/** @type {JsonSyntaxTree} */ (/** @type {unknown} */ (obj)), d);
        }
      }
      return d.fail(Circle.jsonAdapter().decodeFromJson(/** @type {JsonSyntaxTree} */ (/** @type {unknown} */ (obj)), d));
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
   * @returns {Circle}
   */
  static decodeFromJson(t, d) {
    const obj = d.expectObject(t);
    const radius = int32JsonAdapter().decodeFromJson(d.expectProperty(obj, "radius"), d);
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
   * @returns {Rect}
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
   * @returns {Rect}
   */
  static decodeFromJson(t, d) {
    const obj = d.expectObject(t);
    const width = int32JsonAdapter().decodeFromJson(d.expectProperty(obj, "width"), d);
    const height = int32JsonAdapter().decodeFromJson(d.expectProperty(obj, "height"), d);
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
   * @returns {Shape}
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
   * @returns {Hello}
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
   * @returns {Message}
   */
  static decodeFromJson(t, d) {
    {
      const obj = d.expectObject(t);
      const valueForKind = obj.propertyValueOrNull("kind");
      {
        if (valueForKind != null && valueForKind instanceof JsonString) {
          const subject = /** @type {JsonString} */ (/** @type {unknown} */ (valueForKind)).content;
          if (subject === "hello") {
            return Hello.jsonAdapter().decodeFromJson(/** @type {JsonSyntaxTree} */ (/** @type {unknown} */ (obj)), d);
          } else if (subject === "bye") {
            return Bye.jsonAdapter().decodeFromJson(/** @type {JsonSyntaxTree} */ (/** @type {unknown} */ (obj)), d);
          }
        }
      }
      return d.fail(Hello.jsonAdapter().decodeFromJson(/** @type {JsonSyntaxTree} */ (/** @type {unknown} */ (obj)), d));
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
   * @returns {Hello}
   */
  static decodeFromJson(t, d) {
    const obj = d.expectObject(t);
    const text = stringJsonAdapter().decodeFromJson(d.expectProperty(obj, "text"), d);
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
   * @returns {Bye}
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
   * @returns {Bye}
   */
  static decodeFromJson(t, d) {
    const obj = d.expectObject(t);
    const text = stringJsonAdapter().decodeFromJson(d.expectProperty(obj, "text"), d);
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
   * @returns {Message}
   */
  decodeFromJson(t, d) {
    return Message.decodeFromJson(t, d);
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
   * @returns {Celsius}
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
   * @returns {Celsius}
   */
  static decodeFromJson(t, d) {
    return new Celsius(int32JsonAdapter().decodeFromJson(t, d));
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
const notPoint = decode(Point.jsonAdapter(), "[1, 2]");
/** @type {readonly Point[] | null} */
const badPoints = decode(listJsonAdapter(Point.jsonAdapter()), '[{"x": 1, "y": 2}, {"x": true, "y": 2}]');
const badRecord = decode(Record.jsonAdapter(), '{"name": "Cy", "is-active": true, "score": 1, "big": 1, "nickname": null, "points": [{"x": 1}]}');
console.log(`${notPoint == null} ${badPoints == null} ${badRecord == null}`);
