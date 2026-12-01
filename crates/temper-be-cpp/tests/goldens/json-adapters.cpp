// init.hpp
#pragma once

#include <temper-core/any_value.hpp>
#include <temper-core/nullable_param.hpp>
#include <temper-core/str.hpp>
#include <cstdint>
#include <memory>
#include <vector>
#include <std/json.hpp>

namespace json_adapters {

// Runs the module's top level, once. Exported functions, constructors,
// static functions, and accessors run it first, so calling it is
// optional.
void global_init_init();

struct PointJsonAdapter;
struct Point;
struct RecordJsonAdapter;
struct Record;
struct CircleJsonAdapter;
struct Circle;
struct RectJsonAdapter;
struct Rect;
struct ShapeJsonAdapter;
struct Shape;
struct HelloJsonAdapter;
struct Hello;
struct ByeJsonAdapter;
struct Bye;
struct MessageJsonAdapter;
struct Message;
struct PositiveJsonAdapter;
struct Positive;
struct BranchJsonAdapter;
struct Branch;
struct LeafJsonAdapter;
struct Leaf;
struct TreeJsonAdapter;
struct Tree;
struct CelsiusJsonAdapter;
struct Celsius;

struct PointJsonAdapter : public virtual temper_std::JsonAdapter<std::shared_ptr<Point>> {
  static std::shared_ptr<PointJsonAdapter> make();
  void encodeToJson(std::shared_ptr<Point> x, std::shared_ptr<temper_std::JsonProducer> const & p) const override;
  temper::core::NullableParam<std::shared_ptr<Point>> decodeFromJson(std::shared_ptr<temper_std::JsonSyntaxTree> const & t, std::shared_ptr<temper_std::JsonDecodingContext> const & d) const override;
};

struct Point : public std::enable_shared_from_this<Point> {
  int32_t x;
  int32_t y;
  static std::shared_ptr<Point> make(int32_t x, int32_t y);
  void encodeToJson(std::shared_ptr<temper_std::JsonProducer> const & p) const;
  static std::shared_ptr<Point> decodeFromJson(std::shared_ptr<temper_std::JsonSyntaxTree> const & t, std::shared_ptr<temper_std::JsonDecodingContext> const & d);
  static std::shared_ptr<temper_std::JsonAdapter<std::shared_ptr<Point>>> jsonAdapter();
  int32_t get_x() const;
  int32_t get_y() const;
};

struct RecordJsonAdapter : public virtual temper_std::JsonAdapter<std::shared_ptr<Record>> {
  static std::shared_ptr<RecordJsonAdapter> make();
  void encodeToJson(std::shared_ptr<Record> x, std::shared_ptr<temper_std::JsonProducer> const & p) const override;
  temper::core::NullableParam<std::shared_ptr<Record>> decodeFromJson(std::shared_ptr<temper_std::JsonSyntaxTree> const & t, std::shared_ptr<temper_std::JsonDecodingContext> const & d) const override;
};

struct Record : public std::enable_shared_from_this<Record> {
  temper::core::Str name;
  bool active;
  double score;
  int64_t big;
  temper::core::NullableParam<temper::core::Str> nickname;
  std::shared_ptr<std::vector<std::shared_ptr<Point>>> points;
  static std::shared_ptr<Record> make(temper::core::Str const & name, bool active, double score, int64_t big, temper::core::NullableParam<temper::core::Str> nickname, std::shared_ptr<std::vector<std::shared_ptr<Point>>> const & points);
  void encodeToJson(std::shared_ptr<temper_std::JsonProducer> const & p) const;
  static std::shared_ptr<Record> decodeFromJson(std::shared_ptr<temper_std::JsonSyntaxTree> const & t, std::shared_ptr<temper_std::JsonDecodingContext> const & d);
  static std::shared_ptr<temper_std::JsonAdapter<std::shared_ptr<Record>>> jsonAdapter();
  temper::core::Str get_name() const;
  bool get_active() const;
  double get_score() const;
  int64_t get_big() const;
  temper::core::NullableParam<temper::core::Str> get_nickname() const;
  std::shared_ptr<std::vector<std::shared_ptr<Point>>> get_points() const;
};

struct CircleJsonAdapter : public virtual temper_std::JsonAdapter<std::shared_ptr<Circle>> {
  static std::shared_ptr<CircleJsonAdapter> make();
  void encodeToJson(std::shared_ptr<Circle> x, std::shared_ptr<temper_std::JsonProducer> const & p) const override;
  temper::core::NullableParam<std::shared_ptr<Circle>> decodeFromJson(std::shared_ptr<temper_std::JsonSyntaxTree> const & t, std::shared_ptr<temper_std::JsonDecodingContext> const & d) const override;
};

struct Shape : public virtual temper::core::AnyValueBase {
  virtual void encodeToJson(std::shared_ptr<temper_std::JsonProducer> const & p) const = 0;
  static std::shared_ptr<Shape> decodeFromJson(std::shared_ptr<temper_std::JsonSyntaxTree> const & t, std::shared_ptr<temper_std::JsonDecodingContext> const & d);
  static std::shared_ptr<temper_std::JsonAdapter<std::shared_ptr<Shape>>> jsonAdapter();
};

struct Circle : public virtual Shape {
  int32_t radius;
  static std::shared_ptr<Circle> make(int32_t radius);
  void encodeToJson(std::shared_ptr<temper_std::JsonProducer> const & p) const override;
  static std::shared_ptr<Circle> decodeFromJson(std::shared_ptr<temper_std::JsonSyntaxTree> const & t, std::shared_ptr<temper_std::JsonDecodingContext> const & d);
  static std::shared_ptr<temper_std::JsonAdapter<std::shared_ptr<Circle>>> jsonAdapter();
  int32_t get_radius() const;
};

struct RectJsonAdapter : public virtual temper_std::JsonAdapter<std::shared_ptr<Rect>> {
  static std::shared_ptr<RectJsonAdapter> make();
  void encodeToJson(std::shared_ptr<Rect> x, std::shared_ptr<temper_std::JsonProducer> const & p) const override;
  temper::core::NullableParam<std::shared_ptr<Rect>> decodeFromJson(std::shared_ptr<temper_std::JsonSyntaxTree> const & t, std::shared_ptr<temper_std::JsonDecodingContext> const & d) const override;
};

struct Rect : public virtual Shape {
  int32_t width;
  int32_t height;
  static std::shared_ptr<Rect> make(int32_t width, int32_t height);
  void encodeToJson(std::shared_ptr<temper_std::JsonProducer> const & p) const override;
  static std::shared_ptr<Rect> decodeFromJson(std::shared_ptr<temper_std::JsonSyntaxTree> const & t, std::shared_ptr<temper_std::JsonDecodingContext> const & d);
  static std::shared_ptr<temper_std::JsonAdapter<std::shared_ptr<Rect>>> jsonAdapter();
  int32_t get_width() const;
  int32_t get_height() const;
};

struct ShapeJsonAdapter : public virtual temper_std::JsonAdapter<std::shared_ptr<Shape>> {
  static std::shared_ptr<ShapeJsonAdapter> make();
  void encodeToJson(std::shared_ptr<Shape> x, std::shared_ptr<temper_std::JsonProducer> const & p) const override;
  temper::core::NullableParam<std::shared_ptr<Shape>> decodeFromJson(std::shared_ptr<temper_std::JsonSyntaxTree> const & t, std::shared_ptr<temper_std::JsonDecodingContext> const & d) const override;
};

struct HelloJsonAdapter : public virtual temper_std::JsonAdapter<std::shared_ptr<Hello>> {
  static std::shared_ptr<HelloJsonAdapter> make();
  void encodeToJson(std::shared_ptr<Hello> x, std::shared_ptr<temper_std::JsonProducer> const & p) const override;
  temper::core::NullableParam<std::shared_ptr<Hello>> decodeFromJson(std::shared_ptr<temper_std::JsonSyntaxTree> const & t, std::shared_ptr<temper_std::JsonDecodingContext> const & d) const override;
};

struct Message : public virtual temper::core::AnyValueBase {
  virtual void encodeToJson(std::shared_ptr<temper_std::JsonProducer> const & p) const = 0;
  static std::shared_ptr<Message> decodeFromJson(std::shared_ptr<temper_std::JsonSyntaxTree> const & t, std::shared_ptr<temper_std::JsonDecodingContext> const & d);
  static std::shared_ptr<temper_std::JsonAdapter<std::shared_ptr<Message>>> jsonAdapter();
};

struct Hello : public virtual Message {
  temper::core::Str text;
  static std::shared_ptr<Hello> make(temper::core::Str const & text);
  void encodeToJson(std::shared_ptr<temper_std::JsonProducer> const & p) const override;
  static std::shared_ptr<Hello> decodeFromJson(std::shared_ptr<temper_std::JsonSyntaxTree> const & t, std::shared_ptr<temper_std::JsonDecodingContext> const & d);
  static std::shared_ptr<temper_std::JsonAdapter<std::shared_ptr<Hello>>> jsonAdapter();
  temper::core::Str get_text() const;
};

struct ByeJsonAdapter : public virtual temper_std::JsonAdapter<std::shared_ptr<Bye>> {
  static std::shared_ptr<ByeJsonAdapter> make();
  void encodeToJson(std::shared_ptr<Bye> x, std::shared_ptr<temper_std::JsonProducer> const & p) const override;
  temper::core::NullableParam<std::shared_ptr<Bye>> decodeFromJson(std::shared_ptr<temper_std::JsonSyntaxTree> const & t, std::shared_ptr<temper_std::JsonDecodingContext> const & d) const override;
};

struct Bye : public virtual Message {
  temper::core::Str text;
  static std::shared_ptr<Bye> make(temper::core::Str const & text);
  void encodeToJson(std::shared_ptr<temper_std::JsonProducer> const & p) const override;
  static std::shared_ptr<Bye> decodeFromJson(std::shared_ptr<temper_std::JsonSyntaxTree> const & t, std::shared_ptr<temper_std::JsonDecodingContext> const & d);
  static std::shared_ptr<temper_std::JsonAdapter<std::shared_ptr<Bye>>> jsonAdapter();
  temper::core::Str get_text() const;
};

struct MessageJsonAdapter : public virtual temper_std::JsonAdapter<std::shared_ptr<Message>> {
  static std::shared_ptr<MessageJsonAdapter> make();
  void encodeToJson(std::shared_ptr<Message> x, std::shared_ptr<temper_std::JsonProducer> const & p) const override;
  temper::core::NullableParam<std::shared_ptr<Message>> decodeFromJson(std::shared_ptr<temper_std::JsonSyntaxTree> const & t, std::shared_ptr<temper_std::JsonDecodingContext> const & d) const override;
};

struct PositiveJsonAdapter : public virtual temper_std::JsonAdapter<std::shared_ptr<Positive>> {
  static std::shared_ptr<PositiveJsonAdapter> make();
  void encodeToJson(std::shared_ptr<Positive> x, std::shared_ptr<temper_std::JsonProducer> const & p) const override;
  temper::core::NullableParam<std::shared_ptr<Positive>> decodeFromJson(std::shared_ptr<temper_std::JsonSyntaxTree> const & t, std::shared_ptr<temper_std::JsonDecodingContext> const & d) const override;
};

struct Positive : public std::enable_shared_from_this<Positive> {
  int32_t n;
  static std::shared_ptr<Positive> make(int32_t n);
  void encodeToJson(std::shared_ptr<temper_std::JsonProducer> const & p) const;
  static std::shared_ptr<Positive> decodeFromJson(std::shared_ptr<temper_std::JsonSyntaxTree> const & t, std::shared_ptr<temper_std::JsonDecodingContext> const & d);
  static std::shared_ptr<temper_std::JsonAdapter<std::shared_ptr<Positive>>> jsonAdapter();
  int32_t get_n() const;
};

struct BranchJsonAdapter : public virtual temper_std::JsonAdapter<std::shared_ptr<Branch>> {
  static std::shared_ptr<BranchJsonAdapter> make();
  void encodeToJson(std::shared_ptr<Branch> x, std::shared_ptr<temper_std::JsonProducer> const & p) const override;
  temper::core::NullableParam<std::shared_ptr<Branch>> decodeFromJson(std::shared_ptr<temper_std::JsonSyntaxTree> const & t, std::shared_ptr<temper_std::JsonDecodingContext> const & d) const override;
};

struct Tree : public virtual temper::core::AnyValueBase {
  virtual void encodeToJson(std::shared_ptr<temper_std::JsonProducer> const & p) const = 0;
  static std::shared_ptr<Tree> decodeFromJson(std::shared_ptr<temper_std::JsonSyntaxTree> const & t, std::shared_ptr<temper_std::JsonDecodingContext> const & d);
  static std::shared_ptr<temper_std::JsonAdapter<std::shared_ptr<Tree>>> jsonAdapter();
};

struct Branch : public virtual Tree {
  std::shared_ptr<Tree> left;
  std::shared_ptr<Tree> right;
  static std::shared_ptr<Branch> make(std::shared_ptr<Tree> const & left, std::shared_ptr<Tree> const & right);
  void encodeToJson(std::shared_ptr<temper_std::JsonProducer> const & p) const override;
  static std::shared_ptr<Branch> decodeFromJson(std::shared_ptr<temper_std::JsonSyntaxTree> const & t, std::shared_ptr<temper_std::JsonDecodingContext> const & d);
  static std::shared_ptr<temper_std::JsonAdapter<std::shared_ptr<Branch>>> jsonAdapter();
  std::shared_ptr<Tree> get_left() const;
  std::shared_ptr<Tree> get_right() const;
};

struct LeafJsonAdapter : public virtual temper_std::JsonAdapter<std::shared_ptr<Leaf>> {
  static std::shared_ptr<LeafJsonAdapter> make();
  void encodeToJson(std::shared_ptr<Leaf> x, std::shared_ptr<temper_std::JsonProducer> const & p) const override;
  temper::core::NullableParam<std::shared_ptr<Leaf>> decodeFromJson(std::shared_ptr<temper_std::JsonSyntaxTree> const & t, std::shared_ptr<temper_std::JsonDecodingContext> const & d) const override;
};

struct Leaf : public virtual Tree {
  std::shared_ptr<Positive> value;
  static std::shared_ptr<Leaf> make(std::shared_ptr<Positive> const & value);
  void encodeToJson(std::shared_ptr<temper_std::JsonProducer> const & p) const override;
  static std::shared_ptr<Leaf> decodeFromJson(std::shared_ptr<temper_std::JsonSyntaxTree> const & t, std::shared_ptr<temper_std::JsonDecodingContext> const & d);
  static std::shared_ptr<temper_std::JsonAdapter<std::shared_ptr<Leaf>>> jsonAdapter();
  std::shared_ptr<Positive> get_value() const;
};

struct TreeJsonAdapter : public virtual temper_std::JsonAdapter<std::shared_ptr<Tree>> {
  static std::shared_ptr<TreeJsonAdapter> make();
  void encodeToJson(std::shared_ptr<Tree> x, std::shared_ptr<temper_std::JsonProducer> const & p) const override;
  temper::core::NullableParam<std::shared_ptr<Tree>> decodeFromJson(std::shared_ptr<temper_std::JsonSyntaxTree> const & t, std::shared_ptr<temper_std::JsonDecodingContext> const & d) const override;
};

struct CelsiusJsonAdapter : public virtual temper_std::JsonAdapter<std::shared_ptr<Celsius>> {
  static std::shared_ptr<CelsiusJsonAdapter> make();
  void encodeToJson(std::shared_ptr<Celsius> x, std::shared_ptr<temper_std::JsonProducer> const & p) const override;
  temper::core::NullableParam<std::shared_ptr<Celsius>> decodeFromJson(std::shared_ptr<temper_std::JsonSyntaxTree> const & t, std::shared_ptr<temper_std::JsonDecodingContext> const & d) const override;
};

struct Celsius : public std::enable_shared_from_this<Celsius> {
  int32_t degrees;
  static std::shared_ptr<Celsius> make(int32_t degrees);
  void encodeToJson(std::shared_ptr<temper_std::JsonProducer> const & p) const;
  static std::shared_ptr<Celsius> decodeFromJson(std::shared_ptr<temper_std::JsonSyntaxTree> const & t, std::shared_ptr<temper_std::JsonDecodingContext> const & d);
  static std::shared_ptr<temper_std::JsonAdapter<std::shared_ptr<Celsius>>> jsonAdapter();
  int32_t get_degrees() const;
};

}  // namespace json_adapters

// init.cpp
#include <json-adapters/init.hpp>

#include <temper-core/temper_panic.hpp>
#include <temper-core/list.hpp>
#include <temper-core/module_init.hpp>
#include <temper-core/casting.hpp>
#include <temper-core/boolean.hpp>
#include <temper-core/console.hpp>
#include <string>

namespace json_adapters {

namespace core = temper::core;

namespace temper_globals {

static core::GlobalSlot<std::shared_ptr<core::Console::Type>> console;

}  // namespace temper_globals

std::shared_ptr<PointJsonAdapter> PointJsonAdapter::make() {
  std::shared_ptr<PointJsonAdapter> self = std::make_shared<PointJsonAdapter>();
  return self;
}

void PointJsonAdapter::encodeToJson(std::shared_ptr<Point> x, std::shared_ptr<temper_std::JsonProducer> const & p) const {
  x->encodeToJson(p);
}

core::NullableParam<std::shared_ptr<Point>> PointJsonAdapter::decodeFromJson(std::shared_ptr<temper_std::JsonSyntaxTree> const & t, std::shared_ptr<temper_std::JsonDecodingContext> const & d) const {
  return Point::decodeFromJson(t, d);
}

std::shared_ptr<Point> Point::make(int32_t x, int32_t y) {
  std::shared_ptr<Point> self = std::make_shared<Point>();
  self->x = x;
  self->y = y;
  return self;
}

void Point::encodeToJson(std::shared_ptr<temper_std::JsonProducer> const & p) const {
  p->startObject();
  p->objectKey(TEMPER_STR("x"));
  p->int32Value(this->x);
  p->objectKey(TEMPER_STR("y"));
  p->int32Value(this->y);
  p->endObject();
}

std::shared_ptr<Point> Point::decodeFromJson(std::shared_ptr<temper_std::JsonSyntaxTree> const & t, std::shared_ptr<temper_std::JsonDecodingContext> const & d) {
  std::shared_ptr<temper_std::JsonObject> obj;
  std::shared_ptr<temper_std::JsonObject> subject = d->expectObject(t);
  if (subject == nullptr) {
    return nullptr;
  } else {
    obj = subject;
  }
  int32_t x;
  core::NullableParam<int32_t> subject2 = d->decodeProperty<int32_t>(obj, TEMPER_STR("x"), temper_std::int32JsonAdapter());
  if (subject2 == nullptr) {
    return nullptr;
  } else {
    x = subject2.value;
  }
  int32_t y;
  core::NullableParam<int32_t> subject3 = d->decodeProperty<int32_t>(obj, TEMPER_STR("y"), temper_std::int32JsonAdapter());
  if (subject3 == nullptr) {
    return nullptr;
  } else {
    y = subject3.value;
  }
  return Point::make(x, y);
}

std::shared_ptr<temper_std::JsonAdapter<std::shared_ptr<Point>>> Point::jsonAdapter() {
  return core::to_base<temper_std::JsonAdapter<std::shared_ptr<Point>>>(PointJsonAdapter::make());
}

int32_t Point::get_x() const {
  return this->x;
}

int32_t Point::get_y() const {
  return this->y;
}

std::shared_ptr<RecordJsonAdapter> RecordJsonAdapter::make() {
  std::shared_ptr<RecordJsonAdapter> self = std::make_shared<RecordJsonAdapter>();
  return self;
}

void RecordJsonAdapter::encodeToJson(std::shared_ptr<Record> x, std::shared_ptr<temper_std::JsonProducer> const & p) const {
  x->encodeToJson(p);
}

core::NullableParam<std::shared_ptr<Record>> RecordJsonAdapter::decodeFromJson(std::shared_ptr<temper_std::JsonSyntaxTree> const & t, std::shared_ptr<temper_std::JsonDecodingContext> const & d) const {
  return Record::decodeFromJson(t, d);
}

std::shared_ptr<Record> Record::make(core::Str const & name, bool active, double score, int64_t big, core::NullableParam<core::Str> nickname, std::shared_ptr<std::vector<std::shared_ptr<Point>>> const & points) {
  std::shared_ptr<Record> self = std::make_shared<Record>();
  self->name = name;
  self->active = active;
  self->score = score;
  self->big = big;
  self->nickname = nickname;
  self->points = points;
  return self;
}

void Record::encodeToJson(std::shared_ptr<temper_std::JsonProducer> const & p) const {
  std::shared_ptr<Record const> self = shared_from_this();
  p->startObject();
  p->objectKey(TEMPER_STR("name"));
  p->stringValue(self->name);
  p->objectKey(TEMPER_STR("is-active"));
  p->booleanValue(self->active);
  p->objectKey(TEMPER_STR("score"));
  p->float64Value(self->score);
  p->objectKey(TEMPER_STR("big"));
  p->int64Value(self->big);
  p->objectKey(TEMPER_STR("nickname"));
  temper_std::OrNullJsonAdapter<core::Str>::make(temper_std::stringJsonAdapter())->encodeToJson(self->nickname, p);
  p->objectKey(TEMPER_STR("points"));
  temper_std::listJsonAdapter<std::shared_ptr<Point>>(Point::jsonAdapter())->encodeToJson(self->points, p);
  p->endObject();
}

std::shared_ptr<Record> Record::decodeFromJson(std::shared_ptr<temper_std::JsonSyntaxTree> const & t, std::shared_ptr<temper_std::JsonDecodingContext> const & d) {
  std::shared_ptr<temper_std::JsonObject> obj;
  std::shared_ptr<temper_std::JsonObject> subject = d->expectObject(t);
  if (subject == nullptr) {
    return nullptr;
  } else {
    obj = subject;
  }
  core::Str name;
  core::NullableParam<core::Str> subject2 = d->decodeProperty<core::Str>(obj, TEMPER_STR("name"), temper_std::stringJsonAdapter());
  if (subject2 == nullptr) {
    return nullptr;
  } else {
    name = subject2.value;
  }
  bool active;
  core::NullableParam<bool> subject3 = d->decodeProperty<bool>(obj, TEMPER_STR("is-active"), temper_std::booleanJsonAdapter());
  if (subject3 == nullptr) {
    return nullptr;
  } else {
    active = subject3.value;
  }
  double score;
  core::NullableParam<double> subject4 = d->decodeProperty<double>(obj, TEMPER_STR("score"), temper_std::float64JsonAdapter());
  if (subject4 == nullptr) {
    return nullptr;
  } else {
    score = subject4.value;
  }
  int64_t big;
  core::NullableParam<int64_t> subject5 = d->decodeProperty<int64_t>(obj, TEMPER_STR("big"), temper_std::int64JsonAdapter());
  if (subject5 == nullptr) {
    return nullptr;
  } else {
    big = subject5.value;
  }
  core::NullableParam<core::Str> nickname = d->decodeProperty<core::NullableParam<core::Str>>(obj, TEMPER_STR("nickname"), core::to_base<temper_std::JsonAdapter<core::NullableParam<core::Str>>>(temper_std::OrNullJsonAdapter<core::Str>::make(temper_std::stringJsonAdapter())));
  if (d->failed) {
    return nullptr;
  }
  std::shared_ptr<std::vector<std::shared_ptr<Point>>> points;
  std::shared_ptr<std::vector<std::shared_ptr<Point>>> subject6 = d->decodeProperty<std::shared_ptr<std::vector<std::shared_ptr<Point>>>>(obj, TEMPER_STR("points"), temper_std::listJsonAdapter<std::shared_ptr<Point>>(Point::jsonAdapter())).value;
  if (subject6 == nullptr) {
    return nullptr;
  } else {
    points = subject6;
  }
  return Record::make(name, active, score, big, nickname, points);
}

std::shared_ptr<temper_std::JsonAdapter<std::shared_ptr<Record>>> Record::jsonAdapter() {
  return core::to_base<temper_std::JsonAdapter<std::shared_ptr<Record>>>(RecordJsonAdapter::make());
}

core::Str Record::get_name() const {
  return this->name;
}

bool Record::get_active() const {
  return this->active;
}

double Record::get_score() const {
  return this->score;
}

int64_t Record::get_big() const {
  return this->big;
}

core::NullableParam<core::Str> Record::get_nickname() const {
  return this->nickname;
}

std::shared_ptr<std::vector<std::shared_ptr<Point>>> Record::get_points() const {
  return this->points;
}

std::shared_ptr<CircleJsonAdapter> CircleJsonAdapter::make() {
  std::shared_ptr<CircleJsonAdapter> self = std::make_shared<CircleJsonAdapter>();
  return self;
}

void CircleJsonAdapter::encodeToJson(std::shared_ptr<Circle> x, std::shared_ptr<temper_std::JsonProducer> const & p) const {
  x->encodeToJson(p);
}

core::NullableParam<std::shared_ptr<Circle>> CircleJsonAdapter::decodeFromJson(std::shared_ptr<temper_std::JsonSyntaxTree> const & t, std::shared_ptr<temper_std::JsonDecodingContext> const & d) const {
  return Circle::decodeFromJson(t, d);
}

std::shared_ptr<Circle> Circle::make(int32_t radius) {
  std::shared_ptr<Circle> self = std::make_shared<Circle>();
  self->radius = radius;
  return self;
}

void Circle::encodeToJson(std::shared_ptr<temper_std::JsonProducer> const & p) const {
  p->startObject();
  p->objectKey(TEMPER_STR("radius"));
  p->int32Value(this->radius);
  p->endObject();
}

std::shared_ptr<Circle> Circle::decodeFromJson(std::shared_ptr<temper_std::JsonSyntaxTree> const & t, std::shared_ptr<temper_std::JsonDecodingContext> const & d) {
  std::shared_ptr<temper_std::JsonObject> obj;
  std::shared_ptr<temper_std::JsonObject> subject = d->expectObject(t);
  if (subject == nullptr) {
    return nullptr;
  } else {
    obj = subject;
  }
  int32_t radius;
  core::NullableParam<int32_t> subject2 = d->decodeProperty<int32_t>(obj, TEMPER_STR("radius"), temper_std::int32JsonAdapter());
  if (subject2 == nullptr) {
    return nullptr;
  } else {
    radius = subject2.value;
  }
  return Circle::make(radius);
}

std::shared_ptr<temper_std::JsonAdapter<std::shared_ptr<Circle>>> Circle::jsonAdapter() {
  return core::to_base<temper_std::JsonAdapter<std::shared_ptr<Circle>>>(CircleJsonAdapter::make());
}

int32_t Circle::get_radius() const {
  return this->radius;
}

std::shared_ptr<RectJsonAdapter> RectJsonAdapter::make() {
  std::shared_ptr<RectJsonAdapter> self = std::make_shared<RectJsonAdapter>();
  return self;
}

void RectJsonAdapter::encodeToJson(std::shared_ptr<Rect> x, std::shared_ptr<temper_std::JsonProducer> const & p) const {
  x->encodeToJson(p);
}

core::NullableParam<std::shared_ptr<Rect>> RectJsonAdapter::decodeFromJson(std::shared_ptr<temper_std::JsonSyntaxTree> const & t, std::shared_ptr<temper_std::JsonDecodingContext> const & d) const {
  return Rect::decodeFromJson(t, d);
}

std::shared_ptr<Rect> Rect::make(int32_t width, int32_t height) {
  std::shared_ptr<Rect> self = std::make_shared<Rect>();
  self->width = width;
  self->height = height;
  return self;
}

void Rect::encodeToJson(std::shared_ptr<temper_std::JsonProducer> const & p) const {
  p->startObject();
  p->objectKey(TEMPER_STR("width"));
  p->int32Value(this->width);
  p->objectKey(TEMPER_STR("height"));
  p->int32Value(this->height);
  p->endObject();
}

std::shared_ptr<Rect> Rect::decodeFromJson(std::shared_ptr<temper_std::JsonSyntaxTree> const & t, std::shared_ptr<temper_std::JsonDecodingContext> const & d) {
  std::shared_ptr<temper_std::JsonObject> obj;
  std::shared_ptr<temper_std::JsonObject> subject = d->expectObject(t);
  if (subject == nullptr) {
    return nullptr;
  } else {
    obj = subject;
  }
  int32_t width;
  core::NullableParam<int32_t> subject2 = d->decodeProperty<int32_t>(obj, TEMPER_STR("width"), temper_std::int32JsonAdapter());
  if (subject2 == nullptr) {
    return nullptr;
  } else {
    width = subject2.value;
  }
  int32_t height;
  core::NullableParam<int32_t> subject3 = d->decodeProperty<int32_t>(obj, TEMPER_STR("height"), temper_std::int32JsonAdapter());
  if (subject3 == nullptr) {
    return nullptr;
  } else {
    height = subject3.value;
  }
  return Rect::make(width, height);
}

std::shared_ptr<temper_std::JsonAdapter<std::shared_ptr<Rect>>> Rect::jsonAdapter() {
  return core::to_base<temper_std::JsonAdapter<std::shared_ptr<Rect>>>(RectJsonAdapter::make());
}

int32_t Rect::get_width() const {
  return this->width;
}

int32_t Rect::get_height() const {
  return this->height;
}

std::shared_ptr<ShapeJsonAdapter> ShapeJsonAdapter::make() {
  std::shared_ptr<ShapeJsonAdapter> self = std::make_shared<ShapeJsonAdapter>();
  return self;
}

void ShapeJsonAdapter::encodeToJson(std::shared_ptr<Shape> x, std::shared_ptr<temper_std::JsonProducer> const & p) const {
  x->encodeToJson(p);
}

core::NullableParam<std::shared_ptr<Shape>> ShapeJsonAdapter::decodeFromJson(std::shared_ptr<temper_std::JsonSyntaxTree> const & t, std::shared_ptr<temper_std::JsonDecodingContext> const & d) const {
  return Shape::decodeFromJson(t, d);
}

std::shared_ptr<Shape> Shape::decodeFromJson(std::shared_ptr<temper_std::JsonSyntaxTree> const & t, std::shared_ptr<temper_std::JsonDecodingContext> const & d) {
  {
    std::shared_ptr<temper_std::JsonObject> obj;
    std::shared_ptr<temper_std::JsonObject> subject = d->expectObject(t);
    if (subject == nullptr) {
      return nullptr;
    } else {
      obj = subject;
    }
    std::shared_ptr<temper_std::JsonSyntaxTree> valueForRadius = obj->propertyValueOrNull(TEMPER_STR("radius"));
    {
      if (valueForRadius != nullptr) {
        return Circle::jsonAdapter()->decodeFromJson(core::to_base<temper_std::JsonSyntaxTree>(obj), d).value;
      }
      if (valueForRadius == nullptr) {
        return Rect::jsonAdapter()->decodeFromJson(core::to_base<temper_std::JsonSyntaxTree>(obj), d).value;
      }
    }
    d->failed = true;
    return nullptr;
  }
}

std::shared_ptr<temper_std::JsonAdapter<std::shared_ptr<Shape>>> Shape::jsonAdapter() {
  return core::to_base<temper_std::JsonAdapter<std::shared_ptr<Shape>>>(ShapeJsonAdapter::make());
}

std::shared_ptr<HelloJsonAdapter> HelloJsonAdapter::make() {
  std::shared_ptr<HelloJsonAdapter> self = std::make_shared<HelloJsonAdapter>();
  return self;
}

void HelloJsonAdapter::encodeToJson(std::shared_ptr<Hello> x, std::shared_ptr<temper_std::JsonProducer> const & p) const {
  x->encodeToJson(p);
}

core::NullableParam<std::shared_ptr<Hello>> HelloJsonAdapter::decodeFromJson(std::shared_ptr<temper_std::JsonSyntaxTree> const & t, std::shared_ptr<temper_std::JsonDecodingContext> const & d) const {
  return Hello::decodeFromJson(t, d);
}

std::shared_ptr<Hello> Hello::make(core::Str const & text) {
  std::shared_ptr<Hello> self = std::make_shared<Hello>();
  self->text = text;
  return self;
}

void Hello::encodeToJson(std::shared_ptr<temper_std::JsonProducer> const & p) const {
  p->startObject();
  p->objectKey(TEMPER_STR("text"));
  p->stringValue(this->text);
  p->objectKey(TEMPER_STR("kind"));
  p->stringValue(TEMPER_STR("hello"));
  p->endObject();
}

std::shared_ptr<Hello> Hello::decodeFromJson(std::shared_ptr<temper_std::JsonSyntaxTree> const & t, std::shared_ptr<temper_std::JsonDecodingContext> const & d) {
  std::shared_ptr<temper_std::JsonObject> obj;
  std::shared_ptr<temper_std::JsonObject> subject = d->expectObject(t);
  if (subject == nullptr) {
    return nullptr;
  } else {
    obj = subject;
  }
  core::Str text;
  core::NullableParam<core::Str> subject2 = d->decodeProperty<core::Str>(obj, TEMPER_STR("text"), temper_std::stringJsonAdapter());
  if (subject2 == nullptr) {
    return nullptr;
  } else {
    text = subject2.value;
  }
  return Hello::make(text);
}

std::shared_ptr<temper_std::JsonAdapter<std::shared_ptr<Hello>>> Hello::jsonAdapter() {
  return core::to_base<temper_std::JsonAdapter<std::shared_ptr<Hello>>>(HelloJsonAdapter::make());
}

core::Str Hello::get_text() const {
  return this->text;
}

std::shared_ptr<ByeJsonAdapter> ByeJsonAdapter::make() {
  std::shared_ptr<ByeJsonAdapter> self = std::make_shared<ByeJsonAdapter>();
  return self;
}

void ByeJsonAdapter::encodeToJson(std::shared_ptr<Bye> x, std::shared_ptr<temper_std::JsonProducer> const & p) const {
  x->encodeToJson(p);
}

core::NullableParam<std::shared_ptr<Bye>> ByeJsonAdapter::decodeFromJson(std::shared_ptr<temper_std::JsonSyntaxTree> const & t, std::shared_ptr<temper_std::JsonDecodingContext> const & d) const {
  return Bye::decodeFromJson(t, d);
}

std::shared_ptr<Bye> Bye::make(core::Str const & text) {
  std::shared_ptr<Bye> self = std::make_shared<Bye>();
  self->text = text;
  return self;
}

void Bye::encodeToJson(std::shared_ptr<temper_std::JsonProducer> const & p) const {
  p->startObject();
  p->objectKey(TEMPER_STR("text"));
  p->stringValue(this->text);
  p->objectKey(TEMPER_STR("kind"));
  p->stringValue(TEMPER_STR("bye"));
  p->endObject();
}

std::shared_ptr<Bye> Bye::decodeFromJson(std::shared_ptr<temper_std::JsonSyntaxTree> const & t, std::shared_ptr<temper_std::JsonDecodingContext> const & d) {
  std::shared_ptr<temper_std::JsonObject> obj;
  std::shared_ptr<temper_std::JsonObject> subject = d->expectObject(t);
  if (subject == nullptr) {
    return nullptr;
  } else {
    obj = subject;
  }
  core::Str text;
  core::NullableParam<core::Str> subject2 = d->decodeProperty<core::Str>(obj, TEMPER_STR("text"), temper_std::stringJsonAdapter());
  if (subject2 == nullptr) {
    return nullptr;
  } else {
    text = subject2.value;
  }
  return Bye::make(text);
}

std::shared_ptr<temper_std::JsonAdapter<std::shared_ptr<Bye>>> Bye::jsonAdapter() {
  return core::to_base<temper_std::JsonAdapter<std::shared_ptr<Bye>>>(ByeJsonAdapter::make());
}

core::Str Bye::get_text() const {
  return this->text;
}

std::shared_ptr<MessageJsonAdapter> MessageJsonAdapter::make() {
  std::shared_ptr<MessageJsonAdapter> self = std::make_shared<MessageJsonAdapter>();
  return self;
}

void MessageJsonAdapter::encodeToJson(std::shared_ptr<Message> x, std::shared_ptr<temper_std::JsonProducer> const & p) const {
  x->encodeToJson(p);
}

core::NullableParam<std::shared_ptr<Message>> MessageJsonAdapter::decodeFromJson(std::shared_ptr<temper_std::JsonSyntaxTree> const & t, std::shared_ptr<temper_std::JsonDecodingContext> const & d) const {
  return Message::decodeFromJson(t, d);
}

std::shared_ptr<Message> Message::decodeFromJson(std::shared_ptr<temper_std::JsonSyntaxTree> const & t, std::shared_ptr<temper_std::JsonDecodingContext> const & d) {
  {
    std::shared_ptr<temper_std::JsonObject> obj;
    std::shared_ptr<temper_std::JsonObject> subject = d->expectObject(t);
    if (subject == nullptr) {
      return nullptr;
    } else {
      obj = subject;
    }
    std::shared_ptr<temper_std::JsonSyntaxTree> valueForKind = obj->propertyValueOrNull(TEMPER_STR("kind"));
    {
      if (valueForKind != nullptr && dynamic_cast<temper_std::JsonString const *>(valueForKind.get()) != nullptr) {
        core::Str subject2 = core::checked_cast<temper_std::JsonString>(valueForKind)->content;
        if (subject2 == TEMPER_STR("hello")) {
          return Hello::jsonAdapter()->decodeFromJson(core::to_base<temper_std::JsonSyntaxTree>(obj), d).value;
        } else if (subject2 == TEMPER_STR("bye")) {
          return Bye::jsonAdapter()->decodeFromJson(core::to_base<temper_std::JsonSyntaxTree>(obj), d).value;
        }
      }
    }
    d->failed = true;
    return nullptr;
  }
}

std::shared_ptr<temper_std::JsonAdapter<std::shared_ptr<Message>>> Message::jsonAdapter() {
  return core::to_base<temper_std::JsonAdapter<std::shared_ptr<Message>>>(MessageJsonAdapter::make());
}

std::shared_ptr<PositiveJsonAdapter> PositiveJsonAdapter::make() {
  std::shared_ptr<PositiveJsonAdapter> self = std::make_shared<PositiveJsonAdapter>();
  return self;
}

void PositiveJsonAdapter::encodeToJson(std::shared_ptr<Positive> x, std::shared_ptr<temper_std::JsonProducer> const & p) const {
  x->encodeToJson(p);
}

core::NullableParam<std::shared_ptr<Positive>> PositiveJsonAdapter::decodeFromJson(std::shared_ptr<temper_std::JsonSyntaxTree> const & t, std::shared_ptr<temper_std::JsonDecodingContext> const & d) const {
  return Positive::decodeFromJson(t, d);
}

std::shared_ptr<Positive> Positive::make(int32_t n) {
  std::shared_ptr<Positive> self = std::make_shared<Positive>();
  if (n <= 0) {
    core::panic();
  }
  self->n = n;
  return self;
}

void Positive::encodeToJson(std::shared_ptr<temper_std::JsonProducer> const & p) const {
  p->startObject();
  p->objectKey(TEMPER_STR("n"));
  p->int32Value(this->n);
  p->endObject();
}

std::shared_ptr<Positive> Positive::decodeFromJson(std::shared_ptr<temper_std::JsonSyntaxTree> const & t, std::shared_ptr<temper_std::JsonDecodingContext> const & d) {
  std::shared_ptr<temper_std::JsonObject> obj;
  std::shared_ptr<temper_std::JsonObject> subject = d->expectObject(t);
  if (subject == nullptr) {
    return nullptr;
  } else {
    obj = subject;
  }
  int32_t n;
  core::NullableParam<int32_t> subject2 = d->decodeProperty<int32_t>(obj, TEMPER_STR("n"), temper_std::int32JsonAdapter());
  if (subject2 == nullptr) {
    return nullptr;
  } else {
    n = subject2.value;
  }
  return Positive::make(n);
}

std::shared_ptr<temper_std::JsonAdapter<std::shared_ptr<Positive>>> Positive::jsonAdapter() {
  return core::to_base<temper_std::JsonAdapter<std::shared_ptr<Positive>>>(PositiveJsonAdapter::make());
}

int32_t Positive::get_n() const {
  return this->n;
}

std::shared_ptr<BranchJsonAdapter> BranchJsonAdapter::make() {
  std::shared_ptr<BranchJsonAdapter> self = std::make_shared<BranchJsonAdapter>();
  return self;
}

void BranchJsonAdapter::encodeToJson(std::shared_ptr<Branch> x, std::shared_ptr<temper_std::JsonProducer> const & p) const {
  x->encodeToJson(p);
}

core::NullableParam<std::shared_ptr<Branch>> BranchJsonAdapter::decodeFromJson(std::shared_ptr<temper_std::JsonSyntaxTree> const & t, std::shared_ptr<temper_std::JsonDecodingContext> const & d) const {
  return Branch::decodeFromJson(t, d);
}

std::shared_ptr<Branch> Branch::make(std::shared_ptr<Tree> const & left, std::shared_ptr<Tree> const & right) {
  std::shared_ptr<Branch> self = std::make_shared<Branch>();
  self->left = left;
  self->right = right;
  return self;
}

void Branch::encodeToJson(std::shared_ptr<temper_std::JsonProducer> const & p) const {
  std::shared_ptr<Branch const> self = std::shared_ptr<Branch const>(shared_from_this(), this);
  p->startObject();
  p->objectKey(TEMPER_STR("left"));
  Tree::jsonAdapter()->encodeToJson(self->left, p);
  p->objectKey(TEMPER_STR("right"));
  Tree::jsonAdapter()->encodeToJson(self->right, p);
  p->endObject();
}

std::shared_ptr<Branch> Branch::decodeFromJson(std::shared_ptr<temper_std::JsonSyntaxTree> const & t, std::shared_ptr<temper_std::JsonDecodingContext> const & d) {
  std::shared_ptr<temper_std::JsonObject> obj;
  std::shared_ptr<temper_std::JsonObject> subject = d->expectObject(t);
  if (subject == nullptr) {
    return nullptr;
  } else {
    obj = subject;
  }
  std::shared_ptr<Tree> left;
  std::shared_ptr<Tree> subject2 = d->decodeProperty<std::shared_ptr<Tree>>(obj, TEMPER_STR("left"), Tree::jsonAdapter()).value;
  if (subject2 == nullptr) {
    return nullptr;
  } else {
    left = subject2;
  }
  std::shared_ptr<Tree> right;
  std::shared_ptr<Tree> subject3 = d->decodeProperty<std::shared_ptr<Tree>>(obj, TEMPER_STR("right"), Tree::jsonAdapter()).value;
  if (subject3 == nullptr) {
    return nullptr;
  } else {
    right = subject3;
  }
  return Branch::make(left, right);
}

std::shared_ptr<temper_std::JsonAdapter<std::shared_ptr<Branch>>> Branch::jsonAdapter() {
  return core::to_base<temper_std::JsonAdapter<std::shared_ptr<Branch>>>(BranchJsonAdapter::make());
}

std::shared_ptr<Tree> Branch::get_left() const {
  return this->left;
}

std::shared_ptr<Tree> Branch::get_right() const {
  return this->right;
}

std::shared_ptr<LeafJsonAdapter> LeafJsonAdapter::make() {
  std::shared_ptr<LeafJsonAdapter> self = std::make_shared<LeafJsonAdapter>();
  return self;
}

void LeafJsonAdapter::encodeToJson(std::shared_ptr<Leaf> x, std::shared_ptr<temper_std::JsonProducer> const & p) const {
  x->encodeToJson(p);
}

core::NullableParam<std::shared_ptr<Leaf>> LeafJsonAdapter::decodeFromJson(std::shared_ptr<temper_std::JsonSyntaxTree> const & t, std::shared_ptr<temper_std::JsonDecodingContext> const & d) const {
  return Leaf::decodeFromJson(t, d);
}

std::shared_ptr<Leaf> Leaf::make(std::shared_ptr<Positive> const & value) {
  std::shared_ptr<Leaf> self = std::make_shared<Leaf>();
  self->value = value;
  return self;
}

void Leaf::encodeToJson(std::shared_ptr<temper_std::JsonProducer> const & p) const {
  std::shared_ptr<Leaf const> self = std::shared_ptr<Leaf const>(shared_from_this(), this);
  p->startObject();
  p->objectKey(TEMPER_STR("value"));
  Positive::jsonAdapter()->encodeToJson(self->value, p);
  p->endObject();
}

std::shared_ptr<Leaf> Leaf::decodeFromJson(std::shared_ptr<temper_std::JsonSyntaxTree> const & t, std::shared_ptr<temper_std::JsonDecodingContext> const & d) {
  std::shared_ptr<temper_std::JsonObject> obj;
  std::shared_ptr<temper_std::JsonObject> subject = d->expectObject(t);
  if (subject == nullptr) {
    return nullptr;
  } else {
    obj = subject;
  }
  std::shared_ptr<Positive> value;
  std::shared_ptr<Positive> subject2 = d->decodeProperty<std::shared_ptr<Positive>>(obj, TEMPER_STR("value"), Positive::jsonAdapter()).value;
  if (subject2 == nullptr) {
    return nullptr;
  } else {
    value = subject2;
  }
  return Leaf::make(value);
}

std::shared_ptr<temper_std::JsonAdapter<std::shared_ptr<Leaf>>> Leaf::jsonAdapter() {
  return core::to_base<temper_std::JsonAdapter<std::shared_ptr<Leaf>>>(LeafJsonAdapter::make());
}

std::shared_ptr<Positive> Leaf::get_value() const {
  return this->value;
}

std::shared_ptr<TreeJsonAdapter> TreeJsonAdapter::make() {
  std::shared_ptr<TreeJsonAdapter> self = std::make_shared<TreeJsonAdapter>();
  return self;
}

void TreeJsonAdapter::encodeToJson(std::shared_ptr<Tree> x, std::shared_ptr<temper_std::JsonProducer> const & p) const {
  x->encodeToJson(p);
}

core::NullableParam<std::shared_ptr<Tree>> TreeJsonAdapter::decodeFromJson(std::shared_ptr<temper_std::JsonSyntaxTree> const & t, std::shared_ptr<temper_std::JsonDecodingContext> const & d) const {
  return Tree::decodeFromJson(t, d);
}

std::shared_ptr<Tree> Tree::decodeFromJson(std::shared_ptr<temper_std::JsonSyntaxTree> const & t, std::shared_ptr<temper_std::JsonDecodingContext> const & d) {
  {
    std::shared_ptr<temper_std::JsonObject> obj;
    std::shared_ptr<temper_std::JsonObject> subject = d->expectObject(t);
    if (subject == nullptr) {
      return nullptr;
    } else {
      obj = subject;
    }
    std::shared_ptr<temper_std::JsonSyntaxTree> valueForLeft = obj->propertyValueOrNull(TEMPER_STR("left"));
    {
      if (valueForLeft != nullptr) {
        return Branch::jsonAdapter()->decodeFromJson(core::to_base<temper_std::JsonSyntaxTree>(obj), d).value;
      }
      if (valueForLeft == nullptr) {
        return Leaf::jsonAdapter()->decodeFromJson(core::to_base<temper_std::JsonSyntaxTree>(obj), d).value;
      }
    }
    d->failed = true;
    return nullptr;
  }
}

std::shared_ptr<temper_std::JsonAdapter<std::shared_ptr<Tree>>> Tree::jsonAdapter() {
  return core::to_base<temper_std::JsonAdapter<std::shared_ptr<Tree>>>(TreeJsonAdapter::make());
}

std::shared_ptr<CelsiusJsonAdapter> CelsiusJsonAdapter::make() {
  std::shared_ptr<CelsiusJsonAdapter> self = std::make_shared<CelsiusJsonAdapter>();
  return self;
}

void CelsiusJsonAdapter::encodeToJson(std::shared_ptr<Celsius> x, std::shared_ptr<temper_std::JsonProducer> const & p) const {
  x->encodeToJson(p);
}

core::NullableParam<std::shared_ptr<Celsius>> CelsiusJsonAdapter::decodeFromJson(std::shared_ptr<temper_std::JsonSyntaxTree> const & t, std::shared_ptr<temper_std::JsonDecodingContext> const & d) const {
  return Celsius::decodeFromJson(t, d);
}

std::shared_ptr<Celsius> Celsius::make(int32_t degrees) {
  std::shared_ptr<Celsius> self = std::make_shared<Celsius>();
  self->degrees = degrees;
  return self;
}

void Celsius::encodeToJson(std::shared_ptr<temper_std::JsonProducer> const & p) const {
  p->int32Value(this->degrees);
}

std::shared_ptr<Celsius> Celsius::decodeFromJson(std::shared_ptr<temper_std::JsonSyntaxTree> const & t, std::shared_ptr<temper_std::JsonDecodingContext> const & d) {
  int32_t t2;
  core::NullableParam<int32_t> subject = temper_std::int32JsonAdapter()->decodeFromJson(t, d);
  if (subject == nullptr) {
    return nullptr;
  } else {
    t2 = subject.value;
  }
  return Celsius::make(t2);
}

std::shared_ptr<temper_std::JsonAdapter<std::shared_ptr<Celsius>>> Celsius::jsonAdapter() {
  return core::to_base<temper_std::JsonAdapter<std::shared_ptr<Celsius>>>(CelsiusJsonAdapter::make());
}

int32_t Celsius::get_degrees() const {
  return this->degrees;
}

template <class T>
static core::Str encode(std::shared_ptr<temper_std::JsonAdapter<T>> const & adapter, T value) {
  std::shared_ptr<temper_std::JsonTextProducer> p = temper_std::JsonTextProducer::make();
  adapter->encodeToJson(value, core::to_base<temper_std::JsonProducer>(p));
  return p->toJsonString();
}

template <class T>
static core::NullableParam<T> decode(std::shared_ptr<temper_std::JsonAdapter<T>> const & adapter, core::Str const & text) {
  std::shared_ptr<temper_std::JsonSyntaxTree> t;
  std::shared_ptr<temper_std::JsonSyntaxTree> subject = temper_std::parseJson(text);
  if (subject == nullptr) {
    return nullptr;
  } else {
    t = subject;
  }
  return temper_std::decodeFromJson<T>(adapter, t, core::to_base<temper_std::InterchangeContext>(temper_std::NullInterchangeContext::instance()));
}

template <class T>
static void roundTrip(std::shared_ptr<temper_std::JsonAdapter<T>> const & adapter, T value) {
  core::Str text = json_adapters::encode<T>(adapter, value);
  core::NullableParam<T> subject = json_adapters::decode<T>(adapter, text);
  if (subject == nullptr) {
    core::panic();
  }
  T back = subject.value;
  core::Str again = json_adapters::encode<T>(adapter, back);
  core::Console::log(temper_globals::console.value, again == text ? text : core::Str(text + " became " + again));
}

void global_init_init() {
  core::init_once([] {
    temper_globals::console.construct();
    temper_std::global_init_json();
    temper_globals::console.value = core::Console::get_console();
    json_adapters::roundTrip<std::shared_ptr<Point>>(Point::jsonAdapter(), Point::make(1, -2));
    json_adapters::roundTrip<std::shared_ptr<Record>>(Record::jsonAdapter(), Record::make(TEMPER_STR("Ada"), true, 1.5, int64_t{123456789012}, nullptr, core::List::make<std::shared_ptr<Point>>(Point::make(3, 4))));
    std::shared_ptr<std::vector<std::shared_ptr<Shape>>> shapes = core::List::make<std::shared_ptr<Shape>>(core::to_base<Shape>(Circle::make(2)), core::to_base<Shape>(Rect::make(3, 4)));
    json_adapters::roundTrip<std::shared_ptr<std::vector<std::shared_ptr<Shape>>>>(temper_std::listJsonAdapter<std::shared_ptr<Shape>>(Shape::jsonAdapter()), shapes);
    std::shared_ptr<std::vector<std::shared_ptr<Message>>> messages = core::List::make<std::shared_ptr<Message>>(core::to_base<Message>(Hello::make(TEMPER_STR("hi"))), core::to_base<Message>(Bye::make(TEMPER_STR("so long"))));
    json_adapters::roundTrip<std::shared_ptr<std::vector<std::shared_ptr<Message>>>>(temper_std::listJsonAdapter<std::shared_ptr<Message>>(Message::jsonAdapter()), messages);
    json_adapters::roundTrip<std::shared_ptr<Celsius>>(Celsius::jsonAdapter(), Celsius::make(21));
    std::shared_ptr<Tree> value2 = core::to_base<Tree>(Leaf::make(Positive::make(1)));
    std::shared_ptr<Tree> value3 = core::to_base<Tree>(Leaf::make(Positive::make(2)));
    std::shared_ptr<Tree> tree = core::to_base<Tree>(Branch::make(value2, core::to_base<Tree>(Branch::make(value3, core::to_base<Tree>(Leaf::make(Positive::make(3)))))));
    json_adapters::roundTrip<std::shared_ptr<Tree>>(Tree::jsonAdapter(), tree);
    std::shared_ptr<Shape> subject = json_adapters::decode<std::shared_ptr<Shape>>(Shape::jsonAdapter(), TEMPER_STR("{\"height\": 6, \"width\": 5}")).value;
    if (subject == nullptr) {
      core::panic();
    }
    std::shared_ptr<Shape> shape = subject;
    {
      if (dynamic_cast<Rect const *>(shape.get()) != nullptr) {
        core::Console::log(temper_globals::console.value, "rect " + std::to_string(core::checked_cast<Rect>(shape)->width) + "x" + std::to_string(core::checked_cast<Rect>(shape)->height));
      } else {
        core::Console::log(temper_globals::console.value, TEMPER_STR("not a rect"));
      }
    }
    std::shared_ptr<Record> subject2 = json_adapters::decode<std::shared_ptr<Record>>(Record::jsonAdapter(), TEMPER_STR("{\"name\": \"Bo\", \"is-active\": false, \"score\": 2, \"big\": 7, \"nickname\": \"B\", \"points\": []}")).value;
    if (subject2 == nullptr) {
      core::panic();
    }
    std::shared_ptr<Record> record = subject2;
    core::Str string = record->name + " " + core::Boolean::toString(record->active) + " ";
    core::NullableParam<core::Str> subject3 = record->nickname;
    core::Console::log(temper_globals::console.value, string + (subject3 == nullptr ? TEMPER_STR("none") : subject3.value) + " " + std::to_string(core::List::length<std::shared_ptr<Point>>(record->points)));
    std::shared_ptr<Point> noY = json_adapters::decode<std::shared_ptr<Point>>(Point::jsonAdapter(), TEMPER_STR("{\"x\": 1}")).value;
    core::Console::log(temper_globals::console.value, noY == nullptr ? TEMPER_STR("no y") : TEMPER_STR("decoded"));
    std::shared_ptr<Message> noKind = json_adapters::decode<std::shared_ptr<Message>>(Message::jsonAdapter(), TEMPER_STR("{\"kind\": \"what\", \"text\": \"?\"}")).value;
    core::Console::log(temper_globals::console.value, noKind == nullptr ? TEMPER_STR("no such kind") : TEMPER_STR("decoded"));
    std::shared_ptr<Point> notPoint = json_adapters::decode<std::shared_ptr<Point>>(Point::jsonAdapter(), TEMPER_STR("[1, 2]")).value;
    std::shared_ptr<std::vector<std::shared_ptr<Point>>> badPoints = json_adapters::decode<std::shared_ptr<std::vector<std::shared_ptr<Point>>>>(temper_std::listJsonAdapter<std::shared_ptr<Point>>(Point::jsonAdapter()), TEMPER_STR("[{\"x\": 1, \"y\": 2}, {\"x\": true, \"y\": 2}]")).value;
    std::shared_ptr<Record> badRecord = json_adapters::decode<std::shared_ptr<Record>>(Record::jsonAdapter(), TEMPER_STR("{\"name\": \"Cy\", \"is-active\": true, \"score\": 1, \"big\": 1, \"nickname\": null, \"points\": [{\"x\": 1}]}")).value;
    core::Console::log(temper_globals::console.value, core::Boolean::toString(notPoint == nullptr) + " " + core::Boolean::toString(badPoints == nullptr) + " " + core::Boolean::toString(badRecord == nullptr));
    std::shared_ptr<Positive> notPositive = json_adapters::decode<std::shared_ptr<Positive>>(Positive::jsonAdapter(), TEMPER_STR("{\"n\": \"one\"}")).value;
    std::shared_ptr<Tree> noTree = json_adapters::decode<std::shared_ptr<Tree>>(Tree::jsonAdapter(), TEMPER_STR("{\"other\": 1}")).value;
    std::shared_ptr<Tree> badLeaf = json_adapters::decode<std::shared_ptr<Tree>>(Tree::jsonAdapter(), TEMPER_STR("{\"left\": {\"value\": {\"n\": 1}}, \"right\": {\"value\": []}}")).value;
    core::Console::log(temper_globals::console.value, core::Boolean::toString(notPositive == nullptr) + " " + core::Boolean::toString(noTree == nullptr) + " " + core::Boolean::toString(badLeaf == nullptr));
  });
}

}  // namespace json_adapters
