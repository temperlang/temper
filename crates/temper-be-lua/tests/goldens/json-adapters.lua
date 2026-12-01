local temper = require("temper-core")
local int64_123456789012 = temper.int64_constructor(28, 3197704724)
local JsonAdapter = require("std/json").JsonAdapter
local JsonProducer = require("std/json").JsonProducer
local JsonSyntaxTree = require("std/json").JsonSyntaxTree
local InterchangeContext = require("std/json").InterchangeContext
local JsonObject = require("std/json").JsonObject
local JsonNumeric = require("std/json").JsonNumeric
local OrNullJsonAdapter = require("std/json").OrNullJsonAdapter
local stringJsonAdapter = require("std/json").stringJsonAdapter
local listJsonAdapter = require("std/json").listJsonAdapter
local JsonString = require("std/json").JsonString
local JsonBoolean = require("std/json").JsonBoolean
local JsonNull = require("std/json").JsonNull
local JsonTextProducer = require("std/json").JsonTextProducer
local parseJson = require("std/json").parseJson
local NullInterchangeContext = require("std/json").NullInterchangeContext

local Point, Record, Circle, Rect, ShapeJsonAdapter, Hello, Bye, MessageJsonAdapter, Celsius

---@class json-adapters.PointJsonAdapter: std.json.JsonAdapter
---@field encodeToJson fun(self: json-adapters.PointJsonAdapter, x: json-adapters.Point, p: std.json.JsonProducer)
---@field decodeFromJson fun(self: json-adapters.PointJsonAdapter, t: std.json.JsonSyntaxTree, ic: std.json.InterchangeContext): json-adapters.Point|temper.Null

---@class json-adapters.PointJsonAdapter.type: temper.Type
---@operator call: json-adapters.PointJsonAdapter
local PointJsonAdapter = temper.type("json-adapters.PointJsonAdapter", JsonAdapter)

---@param this json-adapters.PointJsonAdapter
function PointJsonAdapter.constructor(this)
end

---@param this json-adapters.PointJsonAdapter
---@param x json-adapters.Point
---@param p std.json.JsonProducer
function PointJsonAdapter.methods.encodeToJson(this, x, p)
  x:encodeToJson(p)
end

---@param this json-adapters.PointJsonAdapter
---@param t std.json.JsonSyntaxTree
---@param ic std.json.InterchangeContext
---@return json-adapters.Point|temper.Null
function PointJsonAdapter.methods.decodeFromJson(this, t, ic)
  return Point.decodeFromJson(t, ic)
end

---@class json-adapters.Point
---@field x integer
---@field y integer
---@field encodeToJson fun(self: json-adapters.Point, p: std.json.JsonProducer)

---@class json-adapters.Point.type: temper.Type
---@operator call: json-adapters.Point
Point = temper.type("json-adapters.Point")

---@param this json-adapters.Point
---@param x integer
---@param y integer
function Point.constructor(this, x, y)
  this.x = x
  this.y = y
end

---@param this json-adapters.Point
---@param p std.json.JsonProducer
function Point.methods.encodeToJson(this, p)
  p:startObject()
  p:objectKey("x")
  p:int32Value(this.x)
  p:objectKey("y")
  p:int32Value(this.y)
  p:endObject()
end

---@param t std.json.JsonSyntaxTree
---@param ic std.json.InterchangeContext
---@return json-adapters.Point|temper.Null
function Point.decodeFromJson(t, ic)
  ---@type std.json.JsonObject
  local obj
  if temper.instance_of(t, JsonObject) then
    obj = t --[[@as std.json.JsonObject]]
  else
    return temper.null
  end
  ---@type std.json.JsonSyntaxTree
  local xTree
  local subject = obj:propertyValueOrNull("x")
  if temper.is_null(subject) then
    return temper.null
  else
    xTree = subject --[[@as std.json.JsonSyntaxTree]]
  end
  ---@type std.json.JsonNumeric
  local xJson
  if temper.instance_of(xTree, JsonNumeric) then
    xJson = xTree --[[@as std.json.JsonNumeric]]
  else
    return temper.null
  end
  ---@type integer
  local x
  local subject2 = xJson:asInt32()
  if temper.is_null(subject2) then
    return temper.null
  else
    x = subject2 --[[@as integer]]
  end
  ---@type std.json.JsonSyntaxTree
  local yTree
  local subject3 = obj:propertyValueOrNull("y")
  if temper.is_null(subject3) then
    return temper.null
  else
    yTree = subject3 --[[@as std.json.JsonSyntaxTree]]
  end
  ---@type std.json.JsonNumeric
  local yJson
  if temper.instance_of(yTree, JsonNumeric) then
    yJson = yTree --[[@as std.json.JsonNumeric]]
  else
    return temper.null
  end
  ---@type integer
  local y
  local subject4 = yJson:asInt32()
  if temper.is_null(subject4) then
    return temper.null
  else
    y = subject4 --[[@as integer]]
  end
  return Point(x, y)
end

---@return std.json.JsonAdapter
function Point.jsonAdapter()
  return PointJsonAdapter()
end

---@class json-adapters.RecordJsonAdapter: std.json.JsonAdapter
---@field encodeToJson fun(self: json-adapters.RecordJsonAdapter, x: json-adapters.Record, p: std.json.JsonProducer)
---@field decodeFromJson fun(self: json-adapters.RecordJsonAdapter, t: std.json.JsonSyntaxTree, ic: std.json.InterchangeContext): json-adapters.Record|temper.Null

---@class json-adapters.RecordJsonAdapter.type: temper.Type
---@operator call: json-adapters.RecordJsonAdapter
local RecordJsonAdapter = temper.type("json-adapters.RecordJsonAdapter", JsonAdapter)

---@param this json-adapters.RecordJsonAdapter
function RecordJsonAdapter.constructor(this)
end

---@param this json-adapters.RecordJsonAdapter
---@param x json-adapters.Record
---@param p std.json.JsonProducer
function RecordJsonAdapter.methods.encodeToJson(this, x, p)
  x:encodeToJson(p)
end

---@param this json-adapters.RecordJsonAdapter
---@param t std.json.JsonSyntaxTree
---@param ic std.json.InterchangeContext
---@return json-adapters.Record|temper.Null
function RecordJsonAdapter.methods.decodeFromJson(this, t, ic)
  return Record.decodeFromJson(t, ic)
end

---@class json-adapters.Record
---@field name string
---@field active boolean
---@field score number
---@field big integer
---@field nickname string|temper.Null
---@field points json-adapters.Point[]
---@field encodeToJson fun(self: json-adapters.Record, p: std.json.JsonProducer)

---@class json-adapters.Record.type: temper.Type
---@operator call: json-adapters.Record
Record = temper.type("json-adapters.Record")

---@param this json-adapters.Record
---@param name string
---@param active boolean
---@param score number
---@param big integer
---@param nickname string|temper.Null
---@param points json-adapters.Point[]
function Record.constructor(this, name, active, score, big, nickname, points)
  this.name = name
  this.active = active
  this.score = score
  this.big = big
  this.nickname = nickname
  this.points = points
end

---@param this json-adapters.Record
---@param p std.json.JsonProducer
function Record.methods.encodeToJson(this, p)
  p:startObject()
  p:objectKey("name")
  p:stringValue(this.name)
  p:objectKey("is-active")
  p:booleanValue(this.active)
  p:objectKey("score")
  p:float64Value(this.score)
  p:objectKey("big")
  p:int64Value(this.big)
  p:objectKey("nickname")
  OrNullJsonAdapter(stringJsonAdapter()):encodeToJson(this.nickname, p)
  p:objectKey("points")
  listJsonAdapter(Point.jsonAdapter()):encodeToJson(this.points, p)
  p:endObject()
end

---@param t std.json.JsonSyntaxTree
---@param ic std.json.InterchangeContext
---@return json-adapters.Record|temper.Null
function Record.decodeFromJson(t, ic)
  ---@type std.json.JsonObject
  local obj
  if temper.instance_of(t, JsonObject) then
    obj = t --[[@as std.json.JsonObject]]
  else
    return temper.null
  end
  ---@type std.json.JsonSyntaxTree
  local nameTree
  local subject = obj:propertyValueOrNull("name")
  if temper.is_null(subject) then
    return temper.null
  else
    nameTree = subject --[[@as std.json.JsonSyntaxTree]]
  end
  ---@type std.json.JsonString
  local nameJson
  if temper.instance_of(nameTree, JsonString) then
    nameJson = nameTree --[[@as std.json.JsonString]]
  else
    return temper.null
  end
  local name = nameJson.content
  ---@type std.json.JsonSyntaxTree
  local activeTree
  local subject2 = obj:propertyValueOrNull("is-active")
  if temper.is_null(subject2) then
    return temper.null
  else
    activeTree = subject2 --[[@as std.json.JsonSyntaxTree]]
  end
  ---@type std.json.JsonBoolean
  local activeJson
  if temper.instance_of(activeTree, JsonBoolean) then
    activeJson = activeTree --[[@as std.json.JsonBoolean]]
  else
    return temper.null
  end
  local active = activeJson.content
  ---@type std.json.JsonSyntaxTree
  local scoreTree
  local subject3 = obj:propertyValueOrNull("score")
  if temper.is_null(subject3) then
    return temper.null
  else
    scoreTree = subject3 --[[@as std.json.JsonSyntaxTree]]
  end
  ---@type std.json.JsonNumeric
  local scoreJson
  if temper.instance_of(scoreTree, JsonNumeric) then
    scoreJson = scoreTree --[[@as std.json.JsonNumeric]]
  else
    return temper.null
  end
  ---@type number
  local score
  local subject4 = scoreJson:asFloat64()
  if temper.is_null(subject4) then
    return temper.null
  else
    score = subject4 --[[@as number]]
  end
  ---@type std.json.JsonSyntaxTree
  local bigTree
  local subject5 = obj:propertyValueOrNull("big")
  if temper.is_null(subject5) then
    return temper.null
  else
    bigTree = subject5 --[[@as std.json.JsonSyntaxTree]]
  end
  ---@type std.json.JsonNumeric
  local bigJson
  if temper.instance_of(bigTree, JsonNumeric) then
    bigJson = bigTree --[[@as std.json.JsonNumeric]]
  else
    return temper.null
  end
  ---@type integer
  local big
  local subject6 = bigJson:asInt64()
  if temper.is_null(subject6) then
    return temper.null
  else
    big = subject6 --[[@as integer]]
  end
  ---@type std.json.JsonSyntaxTree
  local nicknameTree
  local subject7 = obj:propertyValueOrNull("nickname")
  if temper.is_null(subject7) then
    return temper.null
  else
    nicknameTree = subject7 --[[@as std.json.JsonSyntaxTree]]
  end
  ---@type string|temper.Null
  local nickname
  if temper.instance_of(nicknameTree, JsonNull) then
    nickname = temper.null
  else
    local subject8 = stringJsonAdapter():decodeFromJson(nicknameTree, ic)
    if temper.is_null(subject8) then
      return temper.null
    else
      nickname = subject8
    end
  end
  ---@type json-adapters.Point[]
  local points
  local value = listJsonAdapter(Point.jsonAdapter())
  ---@type std.json.JsonSyntaxTree
  local t2
  local subject10 = obj:propertyValueOrNull("points")
  if temper.is_null(subject10) then
    return temper.null
  else
    t2 = subject10 --[[@as std.json.JsonSyntaxTree]]
  end
  local subject9 = value:decodeFromJson(t2, ic)
  if temper.is_null(subject9) then
    return temper.null
  else
    points = subject9 --[=[@as json-adapters.Point[]]=]
  end
  return Record(name, active, score, big, nickname, points)
end

---@return std.json.JsonAdapter
function Record.jsonAdapter()
  return RecordJsonAdapter()
end

---@class json-adapters.CircleJsonAdapter: std.json.JsonAdapter
---@field encodeToJson fun(self: json-adapters.CircleJsonAdapter, x: json-adapters.Circle, p: std.json.JsonProducer)
---@field decodeFromJson fun(self: json-adapters.CircleJsonAdapter, t: std.json.JsonSyntaxTree, ic: std.json.InterchangeContext): json-adapters.Circle|temper.Null

---@class json-adapters.CircleJsonAdapter.type: temper.Type
---@operator call: json-adapters.CircleJsonAdapter
local CircleJsonAdapter = temper.type("json-adapters.CircleJsonAdapter", JsonAdapter)

---@param this json-adapters.CircleJsonAdapter
function CircleJsonAdapter.constructor(this)
end

---@param this json-adapters.CircleJsonAdapter
---@param x json-adapters.Circle
---@param p std.json.JsonProducer
function CircleJsonAdapter.methods.encodeToJson(this, x, p)
  x:encodeToJson(p)
end

---@param this json-adapters.CircleJsonAdapter
---@param t std.json.JsonSyntaxTree
---@param ic std.json.InterchangeContext
---@return json-adapters.Circle|temper.Null
function CircleJsonAdapter.methods.decodeFromJson(this, t, ic)
  return Circle.decodeFromJson(t, ic)
end

---@class json-adapters.Shape
---@field encodeToJson fun(self: json-adapters.Shape, p: std.json.JsonProducer)

---@class json-adapters.Shape.type: temper.Type
local Shape = temper.type("json-adapters.Shape")

---@param t std.json.JsonSyntaxTree
---@param ic std.json.InterchangeContext
---@return json-adapters.Shape|temper.Null
function Shape.decodeFromJson(t, ic)
  do
    ---@type std.json.JsonObject
    local obj
    if temper.instance_of(t, JsonObject) then
      obj = t --[[@as std.json.JsonObject]]
    else
      return temper.null
    end
    local valueForRadius = obj:propertyValueOrNull("radius")
    if not temper.is_null(valueForRadius) then
      return Circle.jsonAdapter():decodeFromJson(obj, ic)
    end
    if temper.is_null(valueForRadius) then
      return Rect.jsonAdapter():decodeFromJson(obj, ic)
    end
    return temper.null
  end
end

---@return std.json.JsonAdapter
function Shape.jsonAdapter()
  return ShapeJsonAdapter()
end

---@class json-adapters.Circle: json-adapters.Shape
---@field radius integer
---@field encodeToJson fun(self: json-adapters.Circle, p: std.json.JsonProducer)

---@class json-adapters.Circle.type: temper.Type
---@operator call: json-adapters.Circle
Circle = temper.type("json-adapters.Circle", Shape)

---@param this json-adapters.Circle
---@param radius integer
function Circle.constructor(this, radius)
  this.radius = radius
end

---@param this json-adapters.Circle
---@param p std.json.JsonProducer
function Circle.methods.encodeToJson(this, p)
  p:startObject()
  p:objectKey("radius")
  p:int32Value(this.radius)
  p:endObject()
end

---@param t std.json.JsonSyntaxTree
---@param ic std.json.InterchangeContext
---@return json-adapters.Circle|temper.Null
function Circle.decodeFromJson(t, ic)
  ---@type std.json.JsonObject
  local obj
  if temper.instance_of(t, JsonObject) then
    obj = t --[[@as std.json.JsonObject]]
  else
    return temper.null
  end
  ---@type std.json.JsonSyntaxTree
  local radiusTree
  local subject = obj:propertyValueOrNull("radius")
  if temper.is_null(subject) then
    return temper.null
  else
    radiusTree = subject --[[@as std.json.JsonSyntaxTree]]
  end
  ---@type std.json.JsonNumeric
  local radiusJson
  if temper.instance_of(radiusTree, JsonNumeric) then
    radiusJson = radiusTree --[[@as std.json.JsonNumeric]]
  else
    return temper.null
  end
  ---@type integer
  local radius
  local subject2 = radiusJson:asInt32()
  if temper.is_null(subject2) then
    return temper.null
  else
    radius = subject2 --[[@as integer]]
  end
  return Circle(radius)
end

---@return std.json.JsonAdapter
function Circle.jsonAdapter()
  return CircleJsonAdapter()
end

---@class json-adapters.RectJsonAdapter: std.json.JsonAdapter
---@field encodeToJson fun(self: json-adapters.RectJsonAdapter, x: json-adapters.Rect, p: std.json.JsonProducer)
---@field decodeFromJson fun(self: json-adapters.RectJsonAdapter, t: std.json.JsonSyntaxTree, ic: std.json.InterchangeContext): json-adapters.Rect|temper.Null

---@class json-adapters.RectJsonAdapter.type: temper.Type
---@operator call: json-adapters.RectJsonAdapter
local RectJsonAdapter = temper.type("json-adapters.RectJsonAdapter", JsonAdapter)

---@param this json-adapters.RectJsonAdapter
function RectJsonAdapter.constructor(this)
end

---@param this json-adapters.RectJsonAdapter
---@param x json-adapters.Rect
---@param p std.json.JsonProducer
function RectJsonAdapter.methods.encodeToJson(this, x, p)
  x:encodeToJson(p)
end

---@param this json-adapters.RectJsonAdapter
---@param t std.json.JsonSyntaxTree
---@param ic std.json.InterchangeContext
---@return json-adapters.Rect|temper.Null
function RectJsonAdapter.methods.decodeFromJson(this, t, ic)
  return Rect.decodeFromJson(t, ic)
end

---@class json-adapters.Rect: json-adapters.Shape
---@field width integer
---@field height integer
---@field encodeToJson fun(self: json-adapters.Rect, p: std.json.JsonProducer)

---@class json-adapters.Rect.type: temper.Type
---@operator call: json-adapters.Rect
Rect = temper.type("json-adapters.Rect", Shape)

---@param this json-adapters.Rect
---@param width integer
---@param height integer
function Rect.constructor(this, width, height)
  this.width = width
  this.height = height
end

---@param this json-adapters.Rect
---@param p std.json.JsonProducer
function Rect.methods.encodeToJson(this, p)
  p:startObject()
  p:objectKey("width")
  p:int32Value(this.width)
  p:objectKey("height")
  p:int32Value(this.height)
  p:endObject()
end

---@param t std.json.JsonSyntaxTree
---@param ic std.json.InterchangeContext
---@return json-adapters.Rect|temper.Null
function Rect.decodeFromJson(t, ic)
  ---@type std.json.JsonObject
  local obj
  if temper.instance_of(t, JsonObject) then
    obj = t --[[@as std.json.JsonObject]]
  else
    return temper.null
  end
  ---@type std.json.JsonSyntaxTree
  local widthTree
  local subject = obj:propertyValueOrNull("width")
  if temper.is_null(subject) then
    return temper.null
  else
    widthTree = subject --[[@as std.json.JsonSyntaxTree]]
  end
  ---@type std.json.JsonNumeric
  local widthJson
  if temper.instance_of(widthTree, JsonNumeric) then
    widthJson = widthTree --[[@as std.json.JsonNumeric]]
  else
    return temper.null
  end
  ---@type integer
  local width
  local subject2 = widthJson:asInt32()
  if temper.is_null(subject2) then
    return temper.null
  else
    width = subject2 --[[@as integer]]
  end
  ---@type std.json.JsonSyntaxTree
  local heightTree
  local subject3 = obj:propertyValueOrNull("height")
  if temper.is_null(subject3) then
    return temper.null
  else
    heightTree = subject3 --[[@as std.json.JsonSyntaxTree]]
  end
  ---@type std.json.JsonNumeric
  local heightJson
  if temper.instance_of(heightTree, JsonNumeric) then
    heightJson = heightTree --[[@as std.json.JsonNumeric]]
  else
    return temper.null
  end
  ---@type integer
  local height
  local subject4 = heightJson:asInt32()
  if temper.is_null(subject4) then
    return temper.null
  else
    height = subject4 --[[@as integer]]
  end
  return Rect(width, height)
end

---@return std.json.JsonAdapter
function Rect.jsonAdapter()
  return RectJsonAdapter()
end

---@class json-adapters.ShapeJsonAdapter: std.json.JsonAdapter
---@field encodeToJson fun(self: json-adapters.ShapeJsonAdapter, x: json-adapters.Shape, p: std.json.JsonProducer)
---@field decodeFromJson fun(self: json-adapters.ShapeJsonAdapter, t: std.json.JsonSyntaxTree, ic: std.json.InterchangeContext): json-adapters.Shape|temper.Null

---@class json-adapters.ShapeJsonAdapter.type: temper.Type
---@operator call: json-adapters.ShapeJsonAdapter
ShapeJsonAdapter = temper.type("json-adapters.ShapeJsonAdapter", JsonAdapter)

---@param this json-adapters.ShapeJsonAdapter
function ShapeJsonAdapter.constructor(this)
end

---@param this json-adapters.ShapeJsonAdapter
---@param x json-adapters.Shape
---@param p std.json.JsonProducer
function ShapeJsonAdapter.methods.encodeToJson(this, x, p)
  x:encodeToJson(p)
end

---@param this json-adapters.ShapeJsonAdapter
---@param t std.json.JsonSyntaxTree
---@param ic std.json.InterchangeContext
---@return json-adapters.Shape|temper.Null
function ShapeJsonAdapter.methods.decodeFromJson(this, t, ic)
  return Shape.decodeFromJson(t, ic)
end

---@class json-adapters.HelloJsonAdapter: std.json.JsonAdapter
---@field encodeToJson fun(self: json-adapters.HelloJsonAdapter, x: json-adapters.Hello, p: std.json.JsonProducer)
---@field decodeFromJson fun(self: json-adapters.HelloJsonAdapter, t: std.json.JsonSyntaxTree, ic: std.json.InterchangeContext): json-adapters.Hello|temper.Null

---@class json-adapters.HelloJsonAdapter.type: temper.Type
---@operator call: json-adapters.HelloJsonAdapter
local HelloJsonAdapter = temper.type("json-adapters.HelloJsonAdapter", JsonAdapter)

---@param this json-adapters.HelloJsonAdapter
function HelloJsonAdapter.constructor(this)
end

---@param this json-adapters.HelloJsonAdapter
---@param x json-adapters.Hello
---@param p std.json.JsonProducer
function HelloJsonAdapter.methods.encodeToJson(this, x, p)
  x:encodeToJson(p)
end

---@param this json-adapters.HelloJsonAdapter
---@param t std.json.JsonSyntaxTree
---@param ic std.json.InterchangeContext
---@return json-adapters.Hello|temper.Null
function HelloJsonAdapter.methods.decodeFromJson(this, t, ic)
  return Hello.decodeFromJson(t, ic)
end

---@class json-adapters.Message
---@field encodeToJson fun(self: json-adapters.Message, p: std.json.JsonProducer)

---@class json-adapters.Message.type: temper.Type
local Message = temper.type("json-adapters.Message")

---@param t std.json.JsonSyntaxTree
---@param ic std.json.InterchangeContext
---@return json-adapters.Message|temper.Null
function Message.decodeFromJson(t, ic)
  do
    ---@type std.json.JsonObject
    local obj
    if temper.instance_of(t, JsonObject) then
      obj = t --[[@as std.json.JsonObject]]
    else
      return temper.null
    end
    local valueForKind = obj:propertyValueOrNull("kind")
    if not temper.is_null(valueForKind) and temper.instance_of(valueForKind --[[@as std.json.JsonSyntaxTree]], JsonString) then
      local subject = (valueForKind --[[@as std.json.JsonString]]).content
      if subject == "hello" then
        return Hello.jsonAdapter():decodeFromJson(obj, ic)
      elseif subject == "bye" then
        return Bye.jsonAdapter():decodeFromJson(obj, ic)
      end
    end
    return temper.null
  end
end

---@return std.json.JsonAdapter
function Message.jsonAdapter()
  return MessageJsonAdapter()
end

---@class json-adapters.Hello: json-adapters.Message
---@field text string
---@field encodeToJson fun(self: json-adapters.Hello, p: std.json.JsonProducer)

---@class json-adapters.Hello.type: temper.Type
---@operator call: json-adapters.Hello
Hello = temper.type("json-adapters.Hello", Message)

---@param this json-adapters.Hello
---@param text string
function Hello.constructor(this, text)
  this.text = text
end

---@param this json-adapters.Hello
---@param p std.json.JsonProducer
function Hello.methods.encodeToJson(this, p)
  p:startObject()
  p:objectKey("text")
  p:stringValue(this.text)
  p:objectKey("kind")
  p:stringValue("hello")
  p:endObject()
end

---@param t std.json.JsonSyntaxTree
---@param ic std.json.InterchangeContext
---@return json-adapters.Hello|temper.Null
function Hello.decodeFromJson(t, ic)
  ---@type std.json.JsonObject
  local obj
  if temper.instance_of(t, JsonObject) then
    obj = t --[[@as std.json.JsonObject]]
  else
    return temper.null
  end
  ---@type std.json.JsonSyntaxTree
  local textTree
  local subject = obj:propertyValueOrNull("text")
  if temper.is_null(subject) then
    return temper.null
  else
    textTree = subject --[[@as std.json.JsonSyntaxTree]]
  end
  ---@type std.json.JsonString
  local textJson
  if temper.instance_of(textTree, JsonString) then
    textJson = textTree --[[@as std.json.JsonString]]
  else
    return temper.null
  end
  local text = textJson.content
  return Hello(text)
end

---@return std.json.JsonAdapter
function Hello.jsonAdapter()
  return HelloJsonAdapter()
end

---@class json-adapters.ByeJsonAdapter: std.json.JsonAdapter
---@field encodeToJson fun(self: json-adapters.ByeJsonAdapter, x: json-adapters.Bye, p: std.json.JsonProducer)
---@field decodeFromJson fun(self: json-adapters.ByeJsonAdapter, t: std.json.JsonSyntaxTree, ic: std.json.InterchangeContext): json-adapters.Bye|temper.Null

---@class json-adapters.ByeJsonAdapter.type: temper.Type
---@operator call: json-adapters.ByeJsonAdapter
local ByeJsonAdapter = temper.type("json-adapters.ByeJsonAdapter", JsonAdapter)

---@param this json-adapters.ByeJsonAdapter
function ByeJsonAdapter.constructor(this)
end

---@param this json-adapters.ByeJsonAdapter
---@param x json-adapters.Bye
---@param p std.json.JsonProducer
function ByeJsonAdapter.methods.encodeToJson(this, x, p)
  x:encodeToJson(p)
end

---@param this json-adapters.ByeJsonAdapter
---@param t std.json.JsonSyntaxTree
---@param ic std.json.InterchangeContext
---@return json-adapters.Bye|temper.Null
function ByeJsonAdapter.methods.decodeFromJson(this, t, ic)
  return Bye.decodeFromJson(t, ic)
end

---@class json-adapters.Bye: json-adapters.Message
---@field text string
---@field encodeToJson fun(self: json-adapters.Bye, p: std.json.JsonProducer)

---@class json-adapters.Bye.type: temper.Type
---@operator call: json-adapters.Bye
Bye = temper.type("json-adapters.Bye", Message)

---@param this json-adapters.Bye
---@param text string
function Bye.constructor(this, text)
  this.text = text
end

---@param this json-adapters.Bye
---@param p std.json.JsonProducer
function Bye.methods.encodeToJson(this, p)
  p:startObject()
  p:objectKey("text")
  p:stringValue(this.text)
  p:objectKey("kind")
  p:stringValue("bye")
  p:endObject()
end

---@param t std.json.JsonSyntaxTree
---@param ic std.json.InterchangeContext
---@return json-adapters.Bye|temper.Null
function Bye.decodeFromJson(t, ic)
  ---@type std.json.JsonObject
  local obj
  if temper.instance_of(t, JsonObject) then
    obj = t --[[@as std.json.JsonObject]]
  else
    return temper.null
  end
  ---@type std.json.JsonSyntaxTree
  local textTree
  local subject = obj:propertyValueOrNull("text")
  if temper.is_null(subject) then
    return temper.null
  else
    textTree = subject --[[@as std.json.JsonSyntaxTree]]
  end
  ---@type std.json.JsonString
  local textJson
  if temper.instance_of(textTree, JsonString) then
    textJson = textTree --[[@as std.json.JsonString]]
  else
    return temper.null
  end
  local text = textJson.content
  return Bye(text)
end

---@return std.json.JsonAdapter
function Bye.jsonAdapter()
  return ByeJsonAdapter()
end

---@class json-adapters.MessageJsonAdapter: std.json.JsonAdapter
---@field encodeToJson fun(self: json-adapters.MessageJsonAdapter, x: json-adapters.Message, p: std.json.JsonProducer)
---@field decodeFromJson fun(self: json-adapters.MessageJsonAdapter, t: std.json.JsonSyntaxTree, ic: std.json.InterchangeContext): json-adapters.Message|temper.Null

---@class json-adapters.MessageJsonAdapter.type: temper.Type
---@operator call: json-adapters.MessageJsonAdapter
MessageJsonAdapter = temper.type("json-adapters.MessageJsonAdapter", JsonAdapter)

---@param this json-adapters.MessageJsonAdapter
function MessageJsonAdapter.constructor(this)
end

---@param this json-adapters.MessageJsonAdapter
---@param x json-adapters.Message
---@param p std.json.JsonProducer
function MessageJsonAdapter.methods.encodeToJson(this, x, p)
  x:encodeToJson(p)
end

---@param this json-adapters.MessageJsonAdapter
---@param t std.json.JsonSyntaxTree
---@param ic std.json.InterchangeContext
---@return json-adapters.Message|temper.Null
function MessageJsonAdapter.methods.decodeFromJson(this, t, ic)
  return Message.decodeFromJson(t, ic)
end

---@class json-adapters.CelsiusJsonAdapter: std.json.JsonAdapter
---@field encodeToJson fun(self: json-adapters.CelsiusJsonAdapter, x: json-adapters.Celsius, p: std.json.JsonProducer)
---@field decodeFromJson fun(self: json-adapters.CelsiusJsonAdapter, t: std.json.JsonSyntaxTree, ic: std.json.InterchangeContext): json-adapters.Celsius|temper.Null

---@class json-adapters.CelsiusJsonAdapter.type: temper.Type
---@operator call: json-adapters.CelsiusJsonAdapter
local CelsiusJsonAdapter = temper.type("json-adapters.CelsiusJsonAdapter", JsonAdapter)

---@param this json-adapters.CelsiusJsonAdapter
function CelsiusJsonAdapter.constructor(this)
end

---@param this json-adapters.CelsiusJsonAdapter
---@param x json-adapters.Celsius
---@param p std.json.JsonProducer
function CelsiusJsonAdapter.methods.encodeToJson(this, x, p)
  x:encodeToJson(p)
end

---@param this json-adapters.CelsiusJsonAdapter
---@param t std.json.JsonSyntaxTree
---@param ic std.json.InterchangeContext
---@return json-adapters.Celsius|temper.Null
function CelsiusJsonAdapter.methods.decodeFromJson(this, t, ic)
  return Celsius.decodeFromJson(t, ic)
end

---@class json-adapters.Celsius
---@field degrees integer
---@field encodeToJson fun(self: json-adapters.Celsius, p: std.json.JsonProducer)

---@class json-adapters.Celsius.type: temper.Type
---@operator call: json-adapters.Celsius
Celsius = temper.type("json-adapters.Celsius")

---@param this json-adapters.Celsius
---@param degrees integer
function Celsius.constructor(this, degrees)
  this.degrees = degrees
end

---@param this json-adapters.Celsius
---@param p std.json.JsonProducer
function Celsius.methods.encodeToJson(this, p)
  p:int32Value(this.degrees)
end

---@param t std.json.JsonSyntaxTree
---@param ic std.json.InterchangeContext
---@return json-adapters.Celsius|temper.Null
function Celsius.decodeFromJson(t, ic)
  ---@type integer
  local t2
  local subject = temper.cast_to(t, JsonNumeric):asInt32()
  if temper.is_null(subject) then
    return temper.null
  else
    t2 = subject --[[@as integer]]
  end
  return Celsius(t2)
end

---@return std.json.JsonAdapter
function Celsius.jsonAdapter()
  return CelsiusJsonAdapter()
end

---@generic T
---@param adapter std.json.JsonAdapter
---@param value T
---@return string
local function encode(adapter, value)
  local p = JsonTextProducer()
  adapter:encodeToJson(value, p)
  return p:toJsonString()
end

---@generic T
---@param adapter std.json.JsonAdapter
---@param text string
---@return T|temper.Null
local function decode(adapter, text)
  ---@type std.json.JsonSyntaxTree
  local t
  local subject = parseJson(text)
  if temper.is_null(subject) then
    return temper.null
  else
    t = subject --[[@as std.json.JsonSyntaxTree]]
  end
  return adapter:decodeFromJson(t, NullInterchangeContext.instance)
end

---@generic T
---@param adapter std.json.JsonAdapter
---@param value T
local function roundTrip(adapter, value)
  local text = encode(adapter, value)
  local subject = decode(adapter, text)
  local back = temper.is_null(subject) and error("panic") or (subject --[[@as any]])
  local again = encode(adapter, back)
  print(again == text and text or text .. " became " .. again)
end

roundTrip(Point.jsonAdapter(), Point(1, -2))
roundTrip(Record.jsonAdapter(), Record("Ada", true, 1.5, int64_123456789012, temper.null, { Point(3, 4) }))
local shapes = { Circle(2), Rect(3, 4) }
roundTrip(listJsonAdapter(Shape.jsonAdapter()), shapes)
local messages = { Hello("hi"), Bye("so long") }
roundTrip(listJsonAdapter(Message.jsonAdapter()), messages)
roundTrip(Celsius.jsonAdapter(), Celsius(21))
local subject = decode(Shape.jsonAdapter(), '{"height": 6, "width": 5}')
local shape = temper.is_null(subject) and error("panic") or (subject --[[@as json-adapters.Shape]])
if temper.instance_of(shape, Rect) then
  print("rect " .. (shape --[[@as json-adapters.Rect]]).width .. "x" .. (shape --[[@as json-adapters.Rect]]).height)
else
  print("not a rect")
end
local subject2 = decode(Record.jsonAdapter(), '{"name": "Bo", "is-active": false, "score": 2, "big": 7, "nickname": "B", "points": []}')
local record = temper.is_null(subject2) and error("panic") or (subject2 --[[@as json-adapters.Record]])
local string_ = record.name .. " " .. tostring(record.active) .. " "
local subject3 = record.nickname
print(string_ .. (temper.is_null(subject3) and "none" or (subject3 --[[@as string]])) .. " " .. temper.list_length(record.points))
local noY = decode(Point.jsonAdapter(), '{"x": 1}')
print(temper.is_null(noY) and "no y" or "decoded")
local noKind = decode(Message.jsonAdapter(), '{"kind": "what", "text": "?"}')
print(temper.is_null(noKind) and "no such kind" or "decoded")

return {}
