local temper = require("temper-core")
local int64_neg1 = temper.int64_constructor(-1)
local JsonTextProducer = require("std/json").JsonTextProducer
local JsonProducer = require("std/json").JsonProducer
local JsonSyntaxTree = require("std/json").JsonSyntaxTree
local parseJson = require("std/json").parseJson
local JsonArray = require("std/json").JsonArray
local JsonSyntaxTreeProducer = require("std/json").JsonSyntaxTreeProducer
local parseJsonToProducer = require("std/json").parseJsonToProducer
local InterchangeContext = require("std/json").InterchangeContext
local NullInterchangeContext = require("std/json").NullInterchangeContext
local OrNullJsonAdapter = require("std/json").OrNullJsonAdapter
local int32JsonAdapter = require("std/json").int32JsonAdapter
local JsonObject = require("std/json").JsonObject
local JsonNull = require("std/json").JsonNull
local JsonNumeric = require("std/json").JsonNumeric
local JsonDecodingContext = require("std/json").JsonDecodingContext
local int64JsonAdapter = require("std/json").int64JsonAdapter

do
  local list = { "[]", " [] ", " [ ] ", "[1]", "null" }
  local length = temper.list_length(list)
  local i = 0
  while i < length do
    local s = temper.list_get(list, i)
    i = temper.int32_add(i, 1)
    local jsonValue = parseJson(s)
    temper.log("`" .. s .. "` is empty array: " .. tostring(not temper.is_null(jsonValue) and temper.instance_of(jsonValue --[[@as std.json.JsonSyntaxTree]], JsonArray) and temper.listed_isempty((jsonValue --[[@as std.json.JsonArray]]).elements)))
  end
end
do
  local list2 = { "[", "]", "[,]", "[]]", "[1,]", "[1,,2]" }
  local length2 = temper.list_length(list2)
  local i2 = 0
  while i2 < length2 do
    local s2 = temper.list_get(list2, i2)
    i2 = temper.int32_add(i2, 1)
    local p = JsonSyntaxTreeProducer()
    parseJsonToProducer(s2, p)
    local failed = temper.is_null(p:toJsonSyntaxTree())
    local error_ = p.jsonError
    temper.log("`" .. s2 .. "` has" .. (failed and "" or " no") .. " error: " .. (temper.is_null(error_) and "MISSING ERROR" or (error_ --[[@as string]])))
  end
end
local selectCodePoints = "\000\001\002\003\004\005\006\007\008\t\n\011\012\r\014\015\016\017\018\019\020\021\022\023\024\025\026\027\028\029\030\031 -𐀀--퟿\226\128\168\226\128\169\194\133"
do
  local p2 = JsonTextProducer(NullInterchangeContext.instance)
  p2:stringValue(selectCodePoints)
  temper.log("string with select code points: " .. p2:toJsonString())
end
do
  local p3 = JsonTextProducer(NullInterchangeContext.instance)
  p3:startObject()
  local intOrNullAdapter = OrNullJsonAdapter(int32JsonAdapter())
  ---@type integer|temper.Null
  local x = temper.null
  ---@type integer|temper.Null
  local y = 123
  p3:objectKey("x")
  intOrNullAdapter:encodeToJson(x, p3)
  p3:objectKey("y")
  intOrNullAdapter:encodeToJson(y, p3)
  p3:endObject()
  temper.log(p3:toJsonString())
end
do
  local s3 = '{"x":null,"y":123,"z":123456789012}'
  local subject = parseJson(s3)
  local ast = temper.is_null(subject) and error("panic") or (subject --[[@as std.json.JsonSyntaxTree]])
  local obj = temper.cast_to(ast, JsonObject)
  local subject2 = obj:propertyValueOrNull("x")
  local xAst = temper.is_null(subject2) and error("panic") or (subject2 --[[@as std.json.JsonSyntaxTree]])
  local subject3 = obj:propertyValueOrNull("y")
  local yAst = temper.is_null(subject3) and error("panic") or (subject3 --[[@as std.json.JsonSyntaxTree]])
  temper.log("for x, got JSON null: " .. tostring(temper.instance_of(xAst, JsonNull)))
  temper.log("for y, got JSON numeric: " .. tostring(temper.instance_of(yAst, JsonNumeric)))
  local d = JsonDecodingContext(NullInterchangeContext.instance)
  local intOrNullAdapter2 = OrNullJsonAdapter(int32JsonAdapter())
  local x2 = intOrNullAdapter2:decodeFromJson(xAst, d)
  local y2 = intOrNullAdapter2:decodeFromJson(yAst, d)
  temper.log("x ?? -1 -> " .. (temper.is_null(x2) and -1 or (x2 --[[@as integer]])))
  temper.log("y ?? -1 -> " .. (temper.is_null(y2) and -1 or (y2 --[[@as integer]])))
  local subject4 = obj:propertyValueOrNull("z")
  local zAst = temper.is_null(subject4) and error("panic") or (subject4 --[[@as std.json.JsonSyntaxTree]])
  local int64OrNullAdapter = OrNullJsonAdapter(int64JsonAdapter())
  local z = int64OrNullAdapter:decodeFromJson(zAst, d)
  temper.log("z ?? -1 -> " .. temper.int64_tostring(temper.is_null(z) and int64_neg1 or (z --[[@as integer]])))
  temper.log("all fit: " .. tostring(not d.failed))
end
local normalJson = JsonTextProducer()
parseJsonToProducer('{\n  "foo": "bar",\n  "baz": [\n    "boo",\n    { "f": 1, "a": null, "r": 123.0 }\n  ]\n}\n', normalJson)
temper.log("Normalized:")
temper.log(normalJson:toJsonString())

return {}
