use std::sync::{Arc, OnceLock};
use temper_core::ToArcString;

pub(crate) fn init() {
    static INIT_ONCE: OnceLock<()> = OnceLock::new();
    INIT_ONCE.get_or_init(|| {
        round_trip(Point::json_adapter(), Point::new(1, -2));
        round_trip(
            Record::json_adapter(),
            Record::new(
                "Ada",
                true,
                1.5,
                123456789012,
                None::<Arc<String>>,
                Arc::new(vec![Point::new(3, 4)]),
            ),
        );
        let shapes: temper_core::List<Shape> = Arc::new(vec![
            Shape::new(Circle::new(2)),
            Shape::new(Rect::new(3, 4)),
        ]);
        round_trip(
            temper_std::json::list_json_adapter(Shape::json_adapter()),
            shapes.clone(),
        );
        let messages: temper_core::List<Message> = Arc::new(vec![
            Message::new(Hello::new("hi")),
            Message::new(Bye::new("so long")),
        ]);
        round_trip(
            temper_std::json::list_json_adapter(Message::json_adapter()),
            messages.clone(),
        );
        round_trip(Celsius::json_adapter(), Celsius::new(21));
        let tree = Tree::new(Branch::new(
            Tree::new(Leaf::new(Positive::new(1))),
            Tree::new(Branch::new(
                Tree::new(Leaf::new(Positive::new(2))),
                Tree::new(Leaf::new(Positive::new(3))),
            )),
        ));
        round_trip(Tree::json_adapter(), tree.clone());
        let shape = {
            let subject = decode(Shape::json_adapter(), "{\"height\": 6, \"width\": 5}");
            subject.clone().unwrap_or_else(|| panic!())
        };
        {
            if temper_core::is::<Rect>(shape.clone()) {
                println!(
                    "rect {}x{}",
                    temper_core::cast::<Rect>(shape.clone()).unwrap().0.width,
                    temper_core::cast::<Rect>(shape.clone()).unwrap().0.height
                );
            } else {
                println!("not a rect");
            }
        }
        let record = {
            let subject2 = decode(
                Record::json_adapter(),
                "{\"name\": \"Bo\", \"is-active\": false, \"score\": 2, \"big\": 7, \"nickname\": \"B\", \"points\": []}",
            );
            subject2.clone().unwrap_or_else(|| panic!())
        };
        println!(
            "{} {} {} {}",
            record.0.name,
            record.0.active,
            {
                let subject3 = record.0.nickname.clone();
                subject3
                    .clone()
                    .unwrap_or_else(|| Arc::new("none".to_string()))
            },
            temper_core::ListedTrait::len(&record.0.points)
        );
        let no_y = decode(Point::json_adapter(), "{\"x\": 1}");
        println!("{}", if no_y.is_none() { "no y" } else { "decoded" });
        let no_kind = decode(
            Message::json_adapter(),
            "{\"kind\": \"what\", \"text\": \"?\"}",
        );
        println!(
            "{}",
            if no_kind.is_none() {
                "no such kind"
            } else {
                "decoded"
            }
        );
        let not_point = decode(Point::json_adapter(), "[1, 2]");
        let bad_points: Option<temper_core::List<Point>> = decode(
            temper_std::json::list_json_adapter(Point::json_adapter()),
            "[{\"x\": 1, \"y\": 2}, {\"x\": true, \"y\": 2}]",
        );
        let bad_record = decode(
            Record::json_adapter(),
            "{\"name\": \"Cy\", \"is-active\": true, \"score\": 1, \"big\": 1, \"nickname\": null, \"points\": [{\"x\": 1}]}",
        );
        println!(
            "{} {} {}",
            not_point.is_none(),
            bad_points.is_none(),
            bad_record.is_none()
        );
        let not_positive = decode(Positive::json_adapter(), "{\"n\": \"one\"}");
        let no_tree = decode(Tree::json_adapter(), "{\"other\": 1}");
        let bad_leaf = decode(
            Tree::json_adapter(),
            "{\"left\": {\"value\": {\"n\": 1}}, \"right\": {\"value\": []}}",
        );
        println!(
            "{} {} {}",
            not_positive.is_none(),
            no_tree.is_none(),
            bad_leaf.is_none()
        );
    });
}

struct PointJsonAdapterStruct {}

#[derive(Clone)]
pub(crate) struct PointJsonAdapter(Arc<PointJsonAdapterStruct>);

impl PointJsonAdapter {
    pub fn new() -> PointJsonAdapter {
        PointJsonAdapter(Arc::new(PointJsonAdapterStruct {}))
    }

    pub fn encode_to_json(&self, x: Point, p: temper_std::json::JsonProducer) {
        x.encode_to_json(p.clone());
    }

    pub fn decode_from_json(
        &self,
        t: temper_std::json::JsonSyntaxTree,
        d: temper_std::json::JsonDecodingContext,
    ) -> Option<Point> {
        Point::decode_from_json(t.clone(), d.clone())
    }
}

impl temper_std::json::JsonAdapterTrait<Point> for PointJsonAdapter {
    fn clone_boxed(&self) -> temper_std::json::JsonAdapter<Point> {
        temper_std::json::JsonAdapter::new(self.clone())
    }

    fn encode_to_json(&self, x: Point, p: temper_std::json::JsonProducer) {
        self.encode_to_json(x, p)
    }

    fn decode_from_json(
        &self,
        t: temper_std::json::JsonSyntaxTree,
        d: temper_std::json::JsonDecodingContext,
    ) -> Option<Point> {
        self.decode_from_json(t, d)
    }
}

temper_core::impl_any_value_trait!(PointJsonAdapter, [temper_std::json::JsonAdapter<Point>]);

struct PointStruct {
    x: i32,
    y: i32,
}

#[derive(Clone)]
pub(crate) struct Point(Arc<PointStruct>);

impl Point {
    pub fn new(x: i32, y: i32) -> Point {
        Point(Arc::new(PointStruct { x, y }))
    }

    pub fn encode_to_json(&self, p: temper_std::json::JsonProducer) {
        temper_std::json::JsonProducerTrait::start_object(&p);
        temper_std::json::JsonProducerTrait::object_key(&p, Arc::new("x".to_string()));
        temper_std::json::JsonProducerTrait::int32_value(&p, self.0.x);
        temper_std::json::JsonProducerTrait::object_key(&p, Arc::new("y".to_string()));
        temper_std::json::JsonProducerTrait::int32_value(&p, self.0.y);
        temper_std::json::JsonProducerTrait::end_object(&p);
    }

    pub fn decode_from_json(
        t: temper_std::json::JsonSyntaxTree,
        d: temper_std::json::JsonDecodingContext,
    ) -> Option<Point> {
        let obj: temper_std::json::JsonObject;
        let subject = d.expect_object(t.clone());
        if let Some(subject) = &subject {
            obj = subject.clone();
        } else {
            return None;
        }
        let x: i32;
        let subject = d.decode_property(obj.clone(), "x", temper_std::json::int32_json_adapter());
        if let Some(subject) = subject {
            x = subject;
        } else {
            return None;
        }
        let y: i32;
        let subject = d.decode_property(obj.clone(), "y", temper_std::json::int32_json_adapter());
        if let Some(subject) = subject {
            y = subject;
        } else {
            return None;
        }
        Some(Point::new(x, y))
    }

    pub fn json_adapter() -> temper_std::json::JsonAdapter<Point> {
        temper_std::json::JsonAdapter::new(PointJsonAdapter::new())
    }
}

temper_core::impl_any_value_trait!(Point, []);

struct RecordJsonAdapterStruct {}

#[derive(Clone)]
pub(crate) struct RecordJsonAdapter(Arc<RecordJsonAdapterStruct>);

impl RecordJsonAdapter {
    pub fn new() -> RecordJsonAdapter {
        RecordJsonAdapter(Arc::new(RecordJsonAdapterStruct {}))
    }

    pub fn encode_to_json(&self, x: Record, p: temper_std::json::JsonProducer) {
        x.encode_to_json(p.clone());
    }

    pub fn decode_from_json(
        &self,
        t: temper_std::json::JsonSyntaxTree,
        d: temper_std::json::JsonDecodingContext,
    ) -> Option<Record> {
        Record::decode_from_json(t.clone(), d.clone())
    }
}

impl temper_std::json::JsonAdapterTrait<Record> for RecordJsonAdapter {
    fn clone_boxed(&self) -> temper_std::json::JsonAdapter<Record> {
        temper_std::json::JsonAdapter::new(self.clone())
    }

    fn encode_to_json(&self, x: Record, p: temper_std::json::JsonProducer) {
        self.encode_to_json(x, p)
    }

    fn decode_from_json(
        &self,
        t: temper_std::json::JsonSyntaxTree,
        d: temper_std::json::JsonDecodingContext,
    ) -> Option<Record> {
        self.decode_from_json(t, d)
    }
}

temper_core::impl_any_value_trait!(RecordJsonAdapter, [temper_std::json::JsonAdapter<Record>]);

struct RecordStruct {
    name: Arc<String>,
    active: bool,
    score: f64,
    big: i64,
    nickname: Option<Arc<String>>,
    points: temper_core::List<Point>,
}

#[derive(Clone)]
pub(crate) struct Record(Arc<RecordStruct>);

impl Record {
    pub fn new(
        name: impl ToArcString,
        active: bool,
        score: f64,
        big: i64,
        nickname: Option<impl ToArcString>,
        points: impl temper_core::ToList<Point>,
    ) -> Record {
        let name = name.to_arc_string();
        let nickname = nickname.map(|x| x.to_arc_string());
        let points = points.to_list();
        Record(Arc::new(RecordStruct {
            name,
            active,
            score,
            big,
            nickname,
            points,
        }))
    }

    pub fn encode_to_json(&self, p: temper_std::json::JsonProducer) {
        temper_std::json::JsonProducerTrait::start_object(&p);
        temper_std::json::JsonProducerTrait::object_key(&p, Arc::new("name".to_string()));
        temper_std::json::JsonProducerTrait::string_value(&p, self.0.name.clone());
        temper_std::json::JsonProducerTrait::object_key(&p, Arc::new("is-active".to_string()));
        temper_std::json::JsonProducerTrait::boolean_value(&p, self.0.active);
        temper_std::json::JsonProducerTrait::object_key(&p, Arc::new("score".to_string()));
        temper_std::json::JsonProducerTrait::float64_value(&p, self.0.score);
        temper_std::json::JsonProducerTrait::object_key(&p, Arc::new("big".to_string()));
        temper_std::json::JsonProducerTrait::int64_value(&p, self.0.big);
        temper_std::json::JsonProducerTrait::object_key(&p, Arc::new("nickname".to_string()));
        temper_std::json::OrNullJsonAdapter::new(temper_std::json::string_json_adapter())
            .encode_to_json(self.0.nickname.clone(), p.clone());
        temper_std::json::JsonProducerTrait::object_key(&p, Arc::new("points".to_string()));
        temper_std::json::JsonAdapterTrait::encode_to_json(
            &temper_std::json::list_json_adapter(Point::json_adapter()),
            self.0.points.clone(),
            p.clone(),
        );
        temper_std::json::JsonProducerTrait::end_object(&p);
    }

    pub fn decode_from_json(
        t: temper_std::json::JsonSyntaxTree,
        d: temper_std::json::JsonDecodingContext,
    ) -> Option<Record> {
        let obj: temper_std::json::JsonObject;
        let subject = d.expect_object(t.clone());
        if let Some(subject) = &subject {
            obj = subject.clone();
        } else {
            return None;
        }
        let name: Arc<String>;
        let subject =
            d.decode_property(obj.clone(), "name", temper_std::json::string_json_adapter());
        if let Some(subject) = &subject {
            name = subject.clone();
        } else {
            return None;
        }
        let active: bool;
        let subject = d.decode_property(
            obj.clone(),
            "is-active",
            temper_std::json::boolean_json_adapter(),
        );
        if let Some(subject) = subject {
            active = subject;
        } else {
            return None;
        }
        let score: f64;
        let subject = d.decode_property(
            obj.clone(),
            "score",
            temper_std::json::float64_json_adapter(),
        );
        if let Some(subject) = subject {
            score = subject;
        } else {
            return None;
        }
        let big: i64;
        let subject = d.decode_property(obj.clone(), "big", temper_std::json::int64_json_adapter());
        if let Some(subject) = subject {
            big = subject;
        } else {
            return None;
        }
        let nickname = d
            .decode_property(
                obj.clone(),
                "nickname",
                temper_std::json::JsonAdapter::new(temper_std::json::OrNullJsonAdapter::new(
                    temper_std::json::string_json_adapter(),
                )),
            )
            .flatten();
        if d.failed() {
            return None;
        }
        let points: temper_core::List<Point>;
        let subject: Option<temper_core::List<Point>> = d.decode_property(
            obj.clone(),
            "points",
            temper_std::json::list_json_adapter(Point::json_adapter()),
        );
        if let Some(subject) = &subject {
            points = subject.clone();
        } else {
            return None;
        }
        Some(Record::new(
            name.clone(),
            active,
            score,
            big,
            nickname.clone(),
            points.clone(),
        ))
    }

    pub fn json_adapter() -> temper_std::json::JsonAdapter<Record> {
        temper_std::json::JsonAdapter::new(RecordJsonAdapter::new())
    }
}

temper_core::impl_any_value_trait!(Record, []);

struct CircleJsonAdapterStruct {}

#[derive(Clone)]
pub(crate) struct CircleJsonAdapter(Arc<CircleJsonAdapterStruct>);

impl CircleJsonAdapter {
    pub fn new() -> CircleJsonAdapter {
        CircleJsonAdapter(Arc::new(CircleJsonAdapterStruct {}))
    }

    pub fn encode_to_json(&self, x: Circle, p: temper_std::json::JsonProducer) {
        x.encode_to_json(p.clone());
    }

    pub fn decode_from_json(
        &self,
        t: temper_std::json::JsonSyntaxTree,
        d: temper_std::json::JsonDecodingContext,
    ) -> Option<Circle> {
        Circle::decode_from_json(t.clone(), d.clone())
    }
}

impl temper_std::json::JsonAdapterTrait<Circle> for CircleJsonAdapter {
    fn clone_boxed(&self) -> temper_std::json::JsonAdapter<Circle> {
        temper_std::json::JsonAdapter::new(self.clone())
    }

    fn encode_to_json(&self, x: Circle, p: temper_std::json::JsonProducer) {
        self.encode_to_json(x, p)
    }

    fn decode_from_json(
        &self,
        t: temper_std::json::JsonSyntaxTree,
        d: temper_std::json::JsonDecodingContext,
    ) -> Option<Circle> {
        self.decode_from_json(t, d)
    }
}

temper_core::impl_any_value_trait!(CircleJsonAdapter, [temper_std::json::JsonAdapter<Circle>]);

struct CircleStruct {
    radius: i32,
}

#[derive(Clone)]
pub(crate) struct Circle(Arc<CircleStruct>);

impl Circle {
    pub fn new(radius: i32) -> Circle {
        Circle(Arc::new(CircleStruct { radius }))
    }

    pub fn encode_to_json(&self, p: temper_std::json::JsonProducer) {
        temper_std::json::JsonProducerTrait::start_object(&p);
        temper_std::json::JsonProducerTrait::object_key(&p, Arc::new("radius".to_string()));
        temper_std::json::JsonProducerTrait::int32_value(&p, self.0.radius);
        temper_std::json::JsonProducerTrait::end_object(&p);
    }

    pub fn decode_from_json(
        t: temper_std::json::JsonSyntaxTree,
        d: temper_std::json::JsonDecodingContext,
    ) -> Option<Circle> {
        let obj: temper_std::json::JsonObject;
        let subject = d.expect_object(t.clone());
        if let Some(subject) = &subject {
            obj = subject.clone();
        } else {
            return None;
        }
        let radius: i32;
        let subject = d.decode_property(
            obj.clone(),
            "radius",
            temper_std::json::int32_json_adapter(),
        );
        if let Some(subject) = subject {
            radius = subject;
        } else {
            return None;
        }
        Some(Circle::new(radius))
    }

    pub fn json_adapter() -> temper_std::json::JsonAdapter<Circle> {
        temper_std::json::JsonAdapter::new(CircleJsonAdapter::new())
    }
}

impl ShapeTrait for Circle {
    fn clone_boxed(&self) -> Shape {
        Shape::new(self.clone())
    }

    fn encode_to_json(&self, p: temper_std::json::JsonProducer) {
        self.encode_to_json(p)
    }
}

temper_core::impl_any_value_trait!(Circle, [Shape]);

struct RectJsonAdapterStruct {}

#[derive(Clone)]
pub(crate) struct RectJsonAdapter(Arc<RectJsonAdapterStruct>);

impl RectJsonAdapter {
    pub fn new() -> RectJsonAdapter {
        RectJsonAdapter(Arc::new(RectJsonAdapterStruct {}))
    }

    pub fn encode_to_json(&self, x: Rect, p: temper_std::json::JsonProducer) {
        x.encode_to_json(p.clone());
    }

    pub fn decode_from_json(
        &self,
        t: temper_std::json::JsonSyntaxTree,
        d: temper_std::json::JsonDecodingContext,
    ) -> Option<Rect> {
        Rect::decode_from_json(t.clone(), d.clone())
    }
}

impl temper_std::json::JsonAdapterTrait<Rect> for RectJsonAdapter {
    fn clone_boxed(&self) -> temper_std::json::JsonAdapter<Rect> {
        temper_std::json::JsonAdapter::new(self.clone())
    }

    fn encode_to_json(&self, x: Rect, p: temper_std::json::JsonProducer) {
        self.encode_to_json(x, p)
    }

    fn decode_from_json(
        &self,
        t: temper_std::json::JsonSyntaxTree,
        d: temper_std::json::JsonDecodingContext,
    ) -> Option<Rect> {
        self.decode_from_json(t, d)
    }
}

temper_core::impl_any_value_trait!(RectJsonAdapter, [temper_std::json::JsonAdapter<Rect>]);

struct RectStruct {
    width: i32,
    height: i32,
}

#[derive(Clone)]
pub(crate) struct Rect(Arc<RectStruct>);

impl Rect {
    pub fn new(width: i32, height: i32) -> Rect {
        Rect(Arc::new(RectStruct { width, height }))
    }

    pub fn encode_to_json(&self, p: temper_std::json::JsonProducer) {
        temper_std::json::JsonProducerTrait::start_object(&p);
        temper_std::json::JsonProducerTrait::object_key(&p, Arc::new("width".to_string()));
        temper_std::json::JsonProducerTrait::int32_value(&p, self.0.width);
        temper_std::json::JsonProducerTrait::object_key(&p, Arc::new("height".to_string()));
        temper_std::json::JsonProducerTrait::int32_value(&p, self.0.height);
        temper_std::json::JsonProducerTrait::end_object(&p);
    }

    pub fn decode_from_json(
        t: temper_std::json::JsonSyntaxTree,
        d: temper_std::json::JsonDecodingContext,
    ) -> Option<Rect> {
        let obj: temper_std::json::JsonObject;
        let subject = d.expect_object(t.clone());
        if let Some(subject) = &subject {
            obj = subject.clone();
        } else {
            return None;
        }
        let width: i32;
        let subject =
            d.decode_property(obj.clone(), "width", temper_std::json::int32_json_adapter());
        if let Some(subject) = subject {
            width = subject;
        } else {
            return None;
        }
        let height: i32;
        let subject = d.decode_property(
            obj.clone(),
            "height",
            temper_std::json::int32_json_adapter(),
        );
        if let Some(subject) = subject {
            height = subject;
        } else {
            return None;
        }
        Some(Rect::new(width, height))
    }

    pub fn json_adapter() -> temper_std::json::JsonAdapter<Rect> {
        temper_std::json::JsonAdapter::new(RectJsonAdapter::new())
    }
}

impl ShapeTrait for Rect {
    fn clone_boxed(&self) -> Shape {
        Shape::new(self.clone())
    }

    fn encode_to_json(&self, p: temper_std::json::JsonProducer) {
        self.encode_to_json(p)
    }
}

temper_core::impl_any_value_trait!(Rect, [Shape]);

struct ShapeJsonAdapterStruct {}

#[derive(Clone)]
pub(crate) struct ShapeJsonAdapter(Arc<ShapeJsonAdapterStruct>);

impl ShapeJsonAdapter {
    pub fn new() -> ShapeJsonAdapter {
        ShapeJsonAdapter(Arc::new(ShapeJsonAdapterStruct {}))
    }

    pub fn encode_to_json(&self, x: Shape, p: temper_std::json::JsonProducer) {
        x.encode_to_json(p.clone());
    }

    pub fn decode_from_json(
        &self,
        t: temper_std::json::JsonSyntaxTree,
        d: temper_std::json::JsonDecodingContext,
    ) -> Option<Shape> {
        Shape::decode_from_json(t.clone(), d.clone())
    }
}

impl temper_std::json::JsonAdapterTrait<Shape> for ShapeJsonAdapter {
    fn clone_boxed(&self) -> temper_std::json::JsonAdapter<Shape> {
        temper_std::json::JsonAdapter::new(self.clone())
    }

    fn encode_to_json(&self, x: Shape, p: temper_std::json::JsonProducer) {
        self.encode_to_json(x, p)
    }

    fn decode_from_json(
        &self,
        t: temper_std::json::JsonSyntaxTree,
        d: temper_std::json::JsonDecodingContext,
    ) -> Option<Shape> {
        self.decode_from_json(t, d)
    }
}

temper_core::impl_any_value_trait!(ShapeJsonAdapter, [temper_std::json::JsonAdapter<Shape>]);

pub(crate) trait ShapeTrait:
    temper_core::AsAnyValue + temper_core::AnyValueTrait + Send + Sync
{
    #[allow(dead_code)]
    fn clone_boxed(&self) -> Shape;

    fn encode_to_json(&self, p: temper_std::json::JsonProducer);
}

#[derive(Clone)]
pub(crate) struct Shape(Arc<dyn ShapeTrait>);

impl Shape {
    pub fn new(selfish: impl ShapeTrait + 'static) -> Shape {
        Shape(Arc::new(selfish))
    }

    pub fn decode_from_json(
        t: temper_std::json::JsonSyntaxTree,
        d: temper_std::json::JsonDecodingContext,
    ) -> Option<Shape> {
        let obj: temper_std::json::JsonObject;
        let subject = d.expect_object(t.clone());
        if let Some(subject) = &subject {
            obj = subject.clone();
        } else {
            return None;
        }
        let value_for_radius = obj.property_value_or_null("radius");
        {
            if value_for_radius.is_some() {
                return temper_std::json::JsonAdapterTrait::decode_from_json(
                    &Circle::json_adapter(),
                    temper_std::json::JsonSyntaxTree::new(obj.clone()),
                    d.clone(),
                )
                .map(Shape::new);
            }
            if value_for_radius.is_none() {
                return temper_std::json::JsonAdapterTrait::decode_from_json(
                    &Rect::json_adapter(),
                    temper_std::json::JsonSyntaxTree::new(obj.clone()),
                    d.clone(),
                )
                .map(Shape::new);
            }
        }
        d.set_failed(true);
        None
    }

    pub fn json_adapter() -> temper_std::json::JsonAdapter<Shape> {
        temper_std::json::JsonAdapter::new(ShapeJsonAdapter::new())
    }
}

impl ShapeTrait for Shape {
    fn clone_boxed(&self) -> Shape {
        ShapeTrait::clone_boxed(&*self.0)
    }

    fn encode_to_json(&self, p: temper_std::json::JsonProducer) {
        ShapeTrait::encode_to_json(&*self.0, p)
    }
}

temper_core::impl_any_value_trait_for_interface!(Shape);

impl std::ops::Deref for Shape {
    type Target = dyn ShapeTrait;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

struct HelloJsonAdapterStruct {}

#[derive(Clone)]
pub(crate) struct HelloJsonAdapter(Arc<HelloJsonAdapterStruct>);

impl HelloJsonAdapter {
    pub fn new() -> HelloJsonAdapter {
        HelloJsonAdapter(Arc::new(HelloJsonAdapterStruct {}))
    }

    pub fn encode_to_json(&self, x: Hello, p: temper_std::json::JsonProducer) {
        x.encode_to_json(p.clone());
    }

    pub fn decode_from_json(
        &self,
        t: temper_std::json::JsonSyntaxTree,
        d: temper_std::json::JsonDecodingContext,
    ) -> Option<Hello> {
        Hello::decode_from_json(t.clone(), d.clone())
    }
}

impl temper_std::json::JsonAdapterTrait<Hello> for HelloJsonAdapter {
    fn clone_boxed(&self) -> temper_std::json::JsonAdapter<Hello> {
        temper_std::json::JsonAdapter::new(self.clone())
    }

    fn encode_to_json(&self, x: Hello, p: temper_std::json::JsonProducer) {
        self.encode_to_json(x, p)
    }

    fn decode_from_json(
        &self,
        t: temper_std::json::JsonSyntaxTree,
        d: temper_std::json::JsonDecodingContext,
    ) -> Option<Hello> {
        self.decode_from_json(t, d)
    }
}

temper_core::impl_any_value_trait!(HelloJsonAdapter, [temper_std::json::JsonAdapter<Hello>]);

struct HelloStruct {
    text: Arc<String>,
}

#[derive(Clone)]
pub(crate) struct Hello(Arc<HelloStruct>);

impl Hello {
    pub fn new(text: impl ToArcString) -> Hello {
        let text = text.to_arc_string();
        Hello(Arc::new(HelloStruct { text }))
    }

    pub fn encode_to_json(&self, p: temper_std::json::JsonProducer) {
        temper_std::json::JsonProducerTrait::start_object(&p);
        temper_std::json::JsonProducerTrait::object_key(&p, Arc::new("text".to_string()));
        temper_std::json::JsonProducerTrait::string_value(&p, self.0.text.clone());
        temper_std::json::JsonProducerTrait::object_key(&p, Arc::new("kind".to_string()));
        temper_std::json::JsonProducerTrait::string_value(&p, Arc::new("hello".to_string()));
        temper_std::json::JsonProducerTrait::end_object(&p);
    }

    pub fn decode_from_json(
        t: temper_std::json::JsonSyntaxTree,
        d: temper_std::json::JsonDecodingContext,
    ) -> Option<Hello> {
        let obj: temper_std::json::JsonObject;
        let subject = d.expect_object(t.clone());
        if let Some(subject) = &subject {
            obj = subject.clone();
        } else {
            return None;
        }
        let text: Arc<String>;
        let subject =
            d.decode_property(obj.clone(), "text", temper_std::json::string_json_adapter());
        if let Some(subject) = &subject {
            text = subject.clone();
        } else {
            return None;
        }
        Some(Hello::new(text.clone()))
    }

    pub fn json_adapter() -> temper_std::json::JsonAdapter<Hello> {
        temper_std::json::JsonAdapter::new(HelloJsonAdapter::new())
    }
}

impl MessageTrait for Hello {
    fn clone_boxed(&self) -> Message {
        Message::new(self.clone())
    }

    fn encode_to_json(&self, p: temper_std::json::JsonProducer) {
        self.encode_to_json(p)
    }
}

temper_core::impl_any_value_trait!(Hello, [Message]);

struct ByeJsonAdapterStruct {}

#[derive(Clone)]
pub(crate) struct ByeJsonAdapter(Arc<ByeJsonAdapterStruct>);

impl ByeJsonAdapter {
    pub fn new() -> ByeJsonAdapter {
        ByeJsonAdapter(Arc::new(ByeJsonAdapterStruct {}))
    }

    pub fn encode_to_json(&self, x: Bye, p: temper_std::json::JsonProducer) {
        x.encode_to_json(p.clone());
    }

    pub fn decode_from_json(
        &self,
        t: temper_std::json::JsonSyntaxTree,
        d: temper_std::json::JsonDecodingContext,
    ) -> Option<Bye> {
        Bye::decode_from_json(t.clone(), d.clone())
    }
}

impl temper_std::json::JsonAdapterTrait<Bye> for ByeJsonAdapter {
    fn clone_boxed(&self) -> temper_std::json::JsonAdapter<Bye> {
        temper_std::json::JsonAdapter::new(self.clone())
    }

    fn encode_to_json(&self, x: Bye, p: temper_std::json::JsonProducer) {
        self.encode_to_json(x, p)
    }

    fn decode_from_json(
        &self,
        t: temper_std::json::JsonSyntaxTree,
        d: temper_std::json::JsonDecodingContext,
    ) -> Option<Bye> {
        self.decode_from_json(t, d)
    }
}

temper_core::impl_any_value_trait!(ByeJsonAdapter, [temper_std::json::JsonAdapter<Bye>]);

struct ByeStruct {
    text: Arc<String>,
}

#[derive(Clone)]
pub(crate) struct Bye(Arc<ByeStruct>);

impl Bye {
    pub fn new(text: impl ToArcString) -> Bye {
        let text = text.to_arc_string();
        Bye(Arc::new(ByeStruct { text }))
    }

    pub fn encode_to_json(&self, p: temper_std::json::JsonProducer) {
        temper_std::json::JsonProducerTrait::start_object(&p);
        temper_std::json::JsonProducerTrait::object_key(&p, Arc::new("text".to_string()));
        temper_std::json::JsonProducerTrait::string_value(&p, self.0.text.clone());
        temper_std::json::JsonProducerTrait::object_key(&p, Arc::new("kind".to_string()));
        temper_std::json::JsonProducerTrait::string_value(&p, Arc::new("bye".to_string()));
        temper_std::json::JsonProducerTrait::end_object(&p);
    }

    pub fn decode_from_json(
        t: temper_std::json::JsonSyntaxTree,
        d: temper_std::json::JsonDecodingContext,
    ) -> Option<Bye> {
        let obj: temper_std::json::JsonObject;
        let subject = d.expect_object(t.clone());
        if let Some(subject) = &subject {
            obj = subject.clone();
        } else {
            return None;
        }
        let text: Arc<String>;
        let subject =
            d.decode_property(obj.clone(), "text", temper_std::json::string_json_adapter());
        if let Some(subject) = &subject {
            text = subject.clone();
        } else {
            return None;
        }
        Some(Bye::new(text.clone()))
    }

    pub fn json_adapter() -> temper_std::json::JsonAdapter<Bye> {
        temper_std::json::JsonAdapter::new(ByeJsonAdapter::new())
    }
}

impl MessageTrait for Bye {
    fn clone_boxed(&self) -> Message {
        Message::new(self.clone())
    }

    fn encode_to_json(&self, p: temper_std::json::JsonProducer) {
        self.encode_to_json(p)
    }
}

temper_core::impl_any_value_trait!(Bye, [Message]);

struct MessageJsonAdapterStruct {}

#[derive(Clone)]
pub(crate) struct MessageJsonAdapter(Arc<MessageJsonAdapterStruct>);

impl MessageJsonAdapter {
    pub fn new() -> MessageJsonAdapter {
        MessageJsonAdapter(Arc::new(MessageJsonAdapterStruct {}))
    }

    pub fn encode_to_json(&self, x: Message, p: temper_std::json::JsonProducer) {
        x.encode_to_json(p.clone());
    }

    pub fn decode_from_json(
        &self,
        t: temper_std::json::JsonSyntaxTree,
        d: temper_std::json::JsonDecodingContext,
    ) -> Option<Message> {
        Message::decode_from_json(t.clone(), d.clone())
    }
}

impl temper_std::json::JsonAdapterTrait<Message> for MessageJsonAdapter {
    fn clone_boxed(&self) -> temper_std::json::JsonAdapter<Message> {
        temper_std::json::JsonAdapter::new(self.clone())
    }

    fn encode_to_json(&self, x: Message, p: temper_std::json::JsonProducer) {
        self.encode_to_json(x, p)
    }

    fn decode_from_json(
        &self,
        t: temper_std::json::JsonSyntaxTree,
        d: temper_std::json::JsonDecodingContext,
    ) -> Option<Message> {
        self.decode_from_json(t, d)
    }
}

temper_core::impl_any_value_trait!(MessageJsonAdapter, [temper_std::json::JsonAdapter<Message>]);

pub(crate) trait MessageTrait:
    temper_core::AsAnyValue + temper_core::AnyValueTrait + Send + Sync
{
    #[allow(dead_code)]
    fn clone_boxed(&self) -> Message;

    fn encode_to_json(&self, p: temper_std::json::JsonProducer);
}

#[derive(Clone)]
pub(crate) struct Message(Arc<dyn MessageTrait>);

impl Message {
    pub fn new(selfish: impl MessageTrait + 'static) -> Message {
        Message(Arc::new(selfish))
    }

    pub fn decode_from_json(
        t: temper_std::json::JsonSyntaxTree,
        d: temper_std::json::JsonDecodingContext,
    ) -> Option<Message> {
        let obj: temper_std::json::JsonObject;
        let subject = d.expect_object(t.clone());
        if let Some(subject) = &subject {
            obj = subject.clone();
        } else {
            return None;
        }
        let value_for_kind = obj.property_value_or_null("kind");
        {
            if value_for_kind.is_some()
                && temper_core::is::<temper_std::json::JsonString>(value_for_kind.clone().unwrap())
            {
                let subject = temper_core::cast::<temper_std::json::JsonString>(
                    value_for_kind.clone().unwrap(),
                )
                .unwrap()
                .content();
                if subject.as_str() == "hello" {
                    return temper_std::json::JsonAdapterTrait::decode_from_json(
                        &Hello::json_adapter(),
                        temper_std::json::JsonSyntaxTree::new(obj.clone()),
                        d.clone(),
                    )
                    .map(Message::new);
                } else if subject.as_str() == "bye" {
                    return temper_std::json::JsonAdapterTrait::decode_from_json(
                        &Bye::json_adapter(),
                        temper_std::json::JsonSyntaxTree::new(obj.clone()),
                        d.clone(),
                    )
                    .map(Message::new);
                }
            }
        }
        d.set_failed(true);
        None
    }

    pub fn json_adapter() -> temper_std::json::JsonAdapter<Message> {
        temper_std::json::JsonAdapter::new(MessageJsonAdapter::new())
    }
}

impl MessageTrait for Message {
    fn clone_boxed(&self) -> Message {
        MessageTrait::clone_boxed(&*self.0)
    }

    fn encode_to_json(&self, p: temper_std::json::JsonProducer) {
        MessageTrait::encode_to_json(&*self.0, p)
    }
}

temper_core::impl_any_value_trait_for_interface!(Message);

impl std::ops::Deref for Message {
    type Target = dyn MessageTrait;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

struct PositiveJsonAdapterStruct {}

#[derive(Clone)]
pub(crate) struct PositiveJsonAdapter(Arc<PositiveJsonAdapterStruct>);

impl PositiveJsonAdapter {
    pub fn new() -> PositiveJsonAdapter {
        PositiveJsonAdapter(Arc::new(PositiveJsonAdapterStruct {}))
    }

    pub fn encode_to_json(&self, x: Positive, p: temper_std::json::JsonProducer) {
        x.encode_to_json(p.clone());
    }

    pub fn decode_from_json(
        &self,
        t: temper_std::json::JsonSyntaxTree,
        d: temper_std::json::JsonDecodingContext,
    ) -> Option<Positive> {
        Positive::decode_from_json(t.clone(), d.clone())
    }
}

impl temper_std::json::JsonAdapterTrait<Positive> for PositiveJsonAdapter {
    fn clone_boxed(&self) -> temper_std::json::JsonAdapter<Positive> {
        temper_std::json::JsonAdapter::new(self.clone())
    }

    fn encode_to_json(&self, x: Positive, p: temper_std::json::JsonProducer) {
        self.encode_to_json(x, p)
    }

    fn decode_from_json(
        &self,
        t: temper_std::json::JsonSyntaxTree,
        d: temper_std::json::JsonDecodingContext,
    ) -> Option<Positive> {
        self.decode_from_json(t, d)
    }
}

temper_core::impl_any_value_trait!(
    PositiveJsonAdapter,
    [temper_std::json::JsonAdapter<Positive>]
);

struct PositiveStruct {
    n: i32,
}

#[derive(Clone)]
pub(crate) struct Positive(Arc<PositiveStruct>);

impl Positive {
    pub fn new(n: i32) -> Positive {
        if n <= 0 {
            panic!();
        }
        Positive(Arc::new(PositiveStruct { n }))
    }

    pub fn encode_to_json(&self, p: temper_std::json::JsonProducer) {
        temper_std::json::JsonProducerTrait::start_object(&p);
        temper_std::json::JsonProducerTrait::object_key(&p, Arc::new("n".to_string()));
        temper_std::json::JsonProducerTrait::int32_value(&p, self.0.n);
        temper_std::json::JsonProducerTrait::end_object(&p);
    }

    pub fn decode_from_json(
        t: temper_std::json::JsonSyntaxTree,
        d: temper_std::json::JsonDecodingContext,
    ) -> Option<Positive> {
        let obj: temper_std::json::JsonObject;
        let subject = d.expect_object(t.clone());
        if let Some(subject) = &subject {
            obj = subject.clone();
        } else {
            return None;
        }
        let n: i32;
        let subject = d.decode_property(obj.clone(), "n", temper_std::json::int32_json_adapter());
        if let Some(subject) = subject {
            n = subject;
        } else {
            return None;
        }
        Some(Positive::new(n))
    }

    pub fn json_adapter() -> temper_std::json::JsonAdapter<Positive> {
        temper_std::json::JsonAdapter::new(PositiveJsonAdapter::new())
    }
}

temper_core::impl_any_value_trait!(Positive, []);

struct BranchJsonAdapterStruct {}

#[derive(Clone)]
pub(crate) struct BranchJsonAdapter(Arc<BranchJsonAdapterStruct>);

impl BranchJsonAdapter {
    pub fn new() -> BranchJsonAdapter {
        BranchJsonAdapter(Arc::new(BranchJsonAdapterStruct {}))
    }

    pub fn encode_to_json(&self, x: Branch, p: temper_std::json::JsonProducer) {
        x.encode_to_json(p.clone());
    }

    pub fn decode_from_json(
        &self,
        t: temper_std::json::JsonSyntaxTree,
        d: temper_std::json::JsonDecodingContext,
    ) -> Option<Branch> {
        Branch::decode_from_json(t.clone(), d.clone())
    }
}

impl temper_std::json::JsonAdapterTrait<Branch> for BranchJsonAdapter {
    fn clone_boxed(&self) -> temper_std::json::JsonAdapter<Branch> {
        temper_std::json::JsonAdapter::new(self.clone())
    }

    fn encode_to_json(&self, x: Branch, p: temper_std::json::JsonProducer) {
        self.encode_to_json(x, p)
    }

    fn decode_from_json(
        &self,
        t: temper_std::json::JsonSyntaxTree,
        d: temper_std::json::JsonDecodingContext,
    ) -> Option<Branch> {
        self.decode_from_json(t, d)
    }
}

temper_core::impl_any_value_trait!(BranchJsonAdapter, [temper_std::json::JsonAdapter<Branch>]);

struct BranchStruct {
    left: Tree,
    right: Tree,
}

#[derive(Clone)]
pub(crate) struct Branch(Arc<BranchStruct>);

impl Branch {
    pub fn new(left: Tree, right: Tree) -> Branch {
        Branch(Arc::new(BranchStruct { left, right }))
    }

    pub fn encode_to_json(&self, p: temper_std::json::JsonProducer) {
        temper_std::json::JsonProducerTrait::start_object(&p);
        temper_std::json::JsonProducerTrait::object_key(&p, Arc::new("left".to_string()));
        temper_std::json::JsonAdapterTrait::encode_to_json(
            &Tree::json_adapter(),
            self.0.left.clone(),
            p.clone(),
        );
        temper_std::json::JsonProducerTrait::object_key(&p, Arc::new("right".to_string()));
        temper_std::json::JsonAdapterTrait::encode_to_json(
            &Tree::json_adapter(),
            self.0.right.clone(),
            p.clone(),
        );
        temper_std::json::JsonProducerTrait::end_object(&p);
    }

    pub fn decode_from_json(
        t: temper_std::json::JsonSyntaxTree,
        d: temper_std::json::JsonDecodingContext,
    ) -> Option<Branch> {
        let obj: temper_std::json::JsonObject;
        let subject = d.expect_object(t.clone());
        if let Some(subject) = &subject {
            obj = subject.clone();
        } else {
            return None;
        }
        let left: Tree;
        let subject = d.decode_property(obj.clone(), "left", Tree::json_adapter());
        if let Some(subject) = &subject {
            left = subject.clone();
        } else {
            return None;
        }
        let right: Tree;
        let subject = d.decode_property(obj.clone(), "right", Tree::json_adapter());
        if let Some(subject) = &subject {
            right = subject.clone();
        } else {
            return None;
        }
        Some(Branch::new(left.clone(), right.clone()))
    }

    pub fn json_adapter() -> temper_std::json::JsonAdapter<Branch> {
        temper_std::json::JsonAdapter::new(BranchJsonAdapter::new())
    }
}

impl TreeTrait for Branch {
    fn clone_boxed(&self) -> Tree {
        Tree::new(self.clone())
    }

    fn encode_to_json(&self, p: temper_std::json::JsonProducer) {
        self.encode_to_json(p)
    }
}

temper_core::impl_any_value_trait!(Branch, [Tree]);

struct LeafJsonAdapterStruct {}

#[derive(Clone)]
pub(crate) struct LeafJsonAdapter(Arc<LeafJsonAdapterStruct>);

impl LeafJsonAdapter {
    pub fn new() -> LeafJsonAdapter {
        LeafJsonAdapter(Arc::new(LeafJsonAdapterStruct {}))
    }

    pub fn encode_to_json(&self, x: Leaf, p: temper_std::json::JsonProducer) {
        x.encode_to_json(p.clone());
    }

    pub fn decode_from_json(
        &self,
        t: temper_std::json::JsonSyntaxTree,
        d: temper_std::json::JsonDecodingContext,
    ) -> Option<Leaf> {
        Leaf::decode_from_json(t.clone(), d.clone())
    }
}

impl temper_std::json::JsonAdapterTrait<Leaf> for LeafJsonAdapter {
    fn clone_boxed(&self) -> temper_std::json::JsonAdapter<Leaf> {
        temper_std::json::JsonAdapter::new(self.clone())
    }

    fn encode_to_json(&self, x: Leaf, p: temper_std::json::JsonProducer) {
        self.encode_to_json(x, p)
    }

    fn decode_from_json(
        &self,
        t: temper_std::json::JsonSyntaxTree,
        d: temper_std::json::JsonDecodingContext,
    ) -> Option<Leaf> {
        self.decode_from_json(t, d)
    }
}

temper_core::impl_any_value_trait!(LeafJsonAdapter, [temper_std::json::JsonAdapter<Leaf>]);

struct LeafStruct {
    value: Positive,
}

#[derive(Clone)]
pub(crate) struct Leaf(Arc<LeafStruct>);

impl Leaf {
    pub fn new(value: Positive) -> Leaf {
        Leaf(Arc::new(LeafStruct { value }))
    }

    pub fn encode_to_json(&self, p: temper_std::json::JsonProducer) {
        temper_std::json::JsonProducerTrait::start_object(&p);
        temper_std::json::JsonProducerTrait::object_key(&p, Arc::new("value".to_string()));
        temper_std::json::JsonAdapterTrait::encode_to_json(
            &Positive::json_adapter(),
            self.0.value.clone(),
            p.clone(),
        );
        temper_std::json::JsonProducerTrait::end_object(&p);
    }

    pub fn decode_from_json(
        t: temper_std::json::JsonSyntaxTree,
        d: temper_std::json::JsonDecodingContext,
    ) -> Option<Leaf> {
        let obj: temper_std::json::JsonObject;
        let subject = d.expect_object(t.clone());
        if let Some(subject) = &subject {
            obj = subject.clone();
        } else {
            return None;
        }
        let value: Positive;
        let subject = d.decode_property(obj.clone(), "value", Positive::json_adapter());
        if let Some(subject) = &subject {
            value = subject.clone();
        } else {
            return None;
        }
        Some(Leaf::new(value.clone()))
    }

    pub fn json_adapter() -> temper_std::json::JsonAdapter<Leaf> {
        temper_std::json::JsonAdapter::new(LeafJsonAdapter::new())
    }
}

impl TreeTrait for Leaf {
    fn clone_boxed(&self) -> Tree {
        Tree::new(self.clone())
    }

    fn encode_to_json(&self, p: temper_std::json::JsonProducer) {
        self.encode_to_json(p)
    }
}

temper_core::impl_any_value_trait!(Leaf, [Tree]);

struct TreeJsonAdapterStruct {}

#[derive(Clone)]
pub(crate) struct TreeJsonAdapter(Arc<TreeJsonAdapterStruct>);

impl TreeJsonAdapter {
    pub fn new() -> TreeJsonAdapter {
        TreeJsonAdapter(Arc::new(TreeJsonAdapterStruct {}))
    }

    pub fn encode_to_json(&self, x: Tree, p: temper_std::json::JsonProducer) {
        x.encode_to_json(p.clone());
    }

    pub fn decode_from_json(
        &self,
        t: temper_std::json::JsonSyntaxTree,
        d: temper_std::json::JsonDecodingContext,
    ) -> Option<Tree> {
        Tree::decode_from_json(t.clone(), d.clone())
    }
}

impl temper_std::json::JsonAdapterTrait<Tree> for TreeJsonAdapter {
    fn clone_boxed(&self) -> temper_std::json::JsonAdapter<Tree> {
        temper_std::json::JsonAdapter::new(self.clone())
    }

    fn encode_to_json(&self, x: Tree, p: temper_std::json::JsonProducer) {
        self.encode_to_json(x, p)
    }

    fn decode_from_json(
        &self,
        t: temper_std::json::JsonSyntaxTree,
        d: temper_std::json::JsonDecodingContext,
    ) -> Option<Tree> {
        self.decode_from_json(t, d)
    }
}

temper_core::impl_any_value_trait!(TreeJsonAdapter, [temper_std::json::JsonAdapter<Tree>]);

pub(crate) trait TreeTrait:
    temper_core::AsAnyValue + temper_core::AnyValueTrait + Send + Sync
{
    #[allow(dead_code)]
    fn clone_boxed(&self) -> Tree;

    fn encode_to_json(&self, p: temper_std::json::JsonProducer);
}

#[derive(Clone)]
pub(crate) struct Tree(Arc<dyn TreeTrait>);

impl Tree {
    pub fn new(selfish: impl TreeTrait + 'static) -> Tree {
        Tree(Arc::new(selfish))
    }

    pub fn decode_from_json(
        t: temper_std::json::JsonSyntaxTree,
        d: temper_std::json::JsonDecodingContext,
    ) -> Option<Tree> {
        let obj: temper_std::json::JsonObject;
        let subject = d.expect_object(t.clone());
        if let Some(subject) = &subject {
            obj = subject.clone();
        } else {
            return None;
        }
        let value_for_left = obj.property_value_or_null("left");
        {
            if value_for_left.is_some() {
                return temper_std::json::JsonAdapterTrait::decode_from_json(
                    &Branch::json_adapter(),
                    temper_std::json::JsonSyntaxTree::new(obj.clone()),
                    d.clone(),
                )
                .map(Tree::new);
            }
            if value_for_left.is_none() {
                return temper_std::json::JsonAdapterTrait::decode_from_json(
                    &Leaf::json_adapter(),
                    temper_std::json::JsonSyntaxTree::new(obj.clone()),
                    d.clone(),
                )
                .map(Tree::new);
            }
        }
        d.set_failed(true);
        None
    }

    pub fn json_adapter() -> temper_std::json::JsonAdapter<Tree> {
        temper_std::json::JsonAdapter::new(TreeJsonAdapter::new())
    }
}

impl TreeTrait for Tree {
    fn clone_boxed(&self) -> Tree {
        TreeTrait::clone_boxed(&*self.0)
    }

    fn encode_to_json(&self, p: temper_std::json::JsonProducer) {
        TreeTrait::encode_to_json(&*self.0, p)
    }
}

temper_core::impl_any_value_trait_for_interface!(Tree);

impl std::ops::Deref for Tree {
    type Target = dyn TreeTrait;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

struct CelsiusJsonAdapterStruct {}

#[derive(Clone)]
pub(crate) struct CelsiusJsonAdapter(Arc<CelsiusJsonAdapterStruct>);

impl CelsiusJsonAdapter {
    pub fn new() -> CelsiusJsonAdapter {
        CelsiusJsonAdapter(Arc::new(CelsiusJsonAdapterStruct {}))
    }

    pub fn encode_to_json(&self, x: Celsius, p: temper_std::json::JsonProducer) {
        x.encode_to_json(p.clone());
    }

    pub fn decode_from_json(
        &self,
        t: temper_std::json::JsonSyntaxTree,
        d: temper_std::json::JsonDecodingContext,
    ) -> Option<Celsius> {
        Celsius::decode_from_json(t.clone(), d.clone())
    }
}

impl temper_std::json::JsonAdapterTrait<Celsius> for CelsiusJsonAdapter {
    fn clone_boxed(&self) -> temper_std::json::JsonAdapter<Celsius> {
        temper_std::json::JsonAdapter::new(self.clone())
    }

    fn encode_to_json(&self, x: Celsius, p: temper_std::json::JsonProducer) {
        self.encode_to_json(x, p)
    }

    fn decode_from_json(
        &self,
        t: temper_std::json::JsonSyntaxTree,
        d: temper_std::json::JsonDecodingContext,
    ) -> Option<Celsius> {
        self.decode_from_json(t, d)
    }
}

temper_core::impl_any_value_trait!(CelsiusJsonAdapter, [temper_std::json::JsonAdapter<Celsius>]);

struct CelsiusStruct {
    degrees: i32,
}

#[derive(Clone)]
pub(crate) struct Celsius(Arc<CelsiusStruct>);

impl Celsius {
    pub fn new(degrees: i32) -> Celsius {
        Celsius(Arc::new(CelsiusStruct { degrees }))
    }

    pub fn encode_to_json(&self, p: temper_std::json::JsonProducer) {
        temper_std::json::JsonProducerTrait::int32_value(&p, self.0.degrees);
    }

    pub fn decode_from_json(
        t: temper_std::json::JsonSyntaxTree,
        d: temper_std::json::JsonDecodingContext,
    ) -> Option<Celsius> {
        Some(Celsius::new({
            let t2: i32;
            let subject = temper_std::json::JsonAdapterTrait::decode_from_json(
                &temper_std::json::int32_json_adapter(),
                t.clone(),
                d.clone(),
            );
            if let Some(subject) = subject {
                t2 = subject;
            } else {
                return None;
            }
            t2
        }))
    }

    pub fn json_adapter() -> temper_std::json::JsonAdapter<Celsius> {
        temper_std::json::JsonAdapter::new(CelsiusJsonAdapter::new())
    }
}

temper_core::impl_any_value_trait!(Celsius, []);

pub(crate) fn encode<T: Clone + Send + Sync + 'static>(
    adapter: temper_std::json::JsonAdapter<T>,
    value: T,
) -> Arc<String> {
    let p = temper_std::json::JsonTextProducer::new(None);
    temper_std::json::JsonAdapterTrait::encode_to_json(
        &adapter,
        value.clone(),
        temper_std::json::JsonProducer::new(p.clone()),
    );
    p.to_json_string()
}

pub(crate) fn decode<T: Clone + Send + Sync + 'static>(
    adapter: temper_std::json::JsonAdapter<T>,
    text: impl ToArcString,
) -> Option<T> {
    let text = text.to_arc_string();
    temper_std::json::decode_from_json(
        adapter.clone(),
        {
            let t: temper_std::json::JsonSyntaxTree;
            let subject = temper_std::json::parse_json(text.clone());
            if let Some(subject) = &subject {
                t = subject.clone();
            } else {
                return None;
            }
            t.clone()
        },
        temper_std::json::InterchangeContext::new(
            temper_std::json::NullInterchangeContext::instance(),
        ),
    )
}

pub(crate) fn round_trip<T: Clone + Send + Sync + 'static>(
    adapter: temper_std::json::JsonAdapter<T>,
    value: T,
) {
    let text = encode(adapter.clone(), value.clone());
    let back = {
        let subject = decode(adapter.clone(), text.clone());
        subject.clone().unwrap_or_else(|| panic!())
    };
    let again = encode(adapter.clone(), back.clone());
    println!(
        "{}",
        if again == text {
            text.clone()
        } else {
            Arc::new(format!("{text} became {again}"))
        }
    );
}
