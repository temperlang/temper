local temper = require("temper-core")
local int64_neg1 = temper.int64_constructor(-1)
local JsonTextProducer = require("std/json").JsonTextProducer
local JsonProducer = require("std/json").JsonProducer
local JsonSyntaxTree = require("std/json").JsonSyntaxTree
local JsonSyntaxError = require("std/json").JsonSyntaxError
local JsonError = require("std/json").JsonError
local parseJson = require("std/json").parseJson
local JsonArray = require("std/json").JsonArray
local JsonSyntaxTreeProducer = require("std/json").JsonSyntaxTreeProducer
local parseJsonToProducer = require("std/json").parseJsonToProducer
local JsonAdapter = require("std/json").JsonAdapter
local InterchangeContext = require("std/json").InterchangeContext
local int32JsonAdapter = require("std/json").int32JsonAdapter
local NullInterchangeContext = require("std/json").NullInterchangeContext
local listJsonAdapter = require("std/json").listJsonAdapter
local OrNullJsonAdapter = require("std/json").OrNullJsonAdapter
local JsonObject = require("std/json").JsonObject
local JsonNull = require("std/json").JsonNull
local JsonNumeric = require("std/json").JsonNumeric
local int64JsonAdapter = require("std/json").int64JsonAdapter

do
  local list = { "[]", " [] ", " [ ] ", "[1]", "null" }
  local length = temper.list_length(list)
  local i = 0
  while i < length do
    local s = temper.list_get(list, i)
    i = temper.int32_add(i, 1)
    ---@type std.json.JsonSyntaxTree|temper.Null
    local jsonValue
    if not temper.catch(function()
      jsonValue = parseJson(s)
    end, JsonSyntaxError) then
      jsonValue = temper.null
    end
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
    local failed = false
    local p = JsonSyntaxTreeProducer()
    parseJsonToProducer(s2, p)
    if not temper.catch(function()
      p:toJsonSyntaxTree()
    end, JsonSyntaxError) then
      failed = true
    end
    local error_ = p.jsonError
    temper.log("`" .. s2 .. "` has" .. (failed and "" or " no") .. " error: " .. (temper.is_null(error_) and "MISSING ERROR" or (error_ --[[@as string]])))
  end
end
do
  local list3 = { "[1,]", '"a"', "7" }
  local length3 = temper.list_length(list3)
  local i3 = 0
  while i3 < length3 do
    local s3 = temper.list_get(list3, i3)
    i3 = temper.int32_add(i3, 1)
    ---@type string
    local decoded
    local t, e = temper.catch(function()
      local tree = parseJson(s3)
      decoded = tostring(int32JsonAdapter():decodeFromJson(tree, NullInterchangeContext.instance))
    end, JsonError)
    if not t then
      decoded = temper.error_message(e)
    end
    temper.log(decoded)
  end
end
---@type string
local notArray
local t_3, e2 = temper.catch(function()
  local jsonAdapter = listJsonAdapter(int32JsonAdapter())
  ---@type std.json.JsonSyntaxTree
  local t_1
  local t_2, failure = temper.catch(function()
    t_1 = parseJson("7")
  end, JsonSyntaxError)
  if not t_2 then
    error("panic\ncaused by: " .. tostring(failure))
  end
  notArray = tostring(temper.list_length(jsonAdapter:decodeFromJson(t_1, NullInterchangeContext.instance)))
end, JsonError)
if not t_3 then
  notArray = temper.error_message(e2)
end
temper.log(notArray)
local selectCodePoints = "\000\001\002\003\004\005\006\007\008\t\n\011\012\r\014\015\016\017\018\019\020\021\022\023\024\025\026\027\028\029\030\031 -𐀀--퟿\226\128\168\226\128\169\194\133"
do
  local p2 = JsonTextProducer(NullInterchangeContext.instance)
  p2:stringValue(selectCodePoints)
  ---@type string
  local t_4
  if not temper.catch(function()
    t_4 = p2:toJsonString()
  end, JsonSyntaxError) then
    t_4 = "?!"
  end
  temper.log("string with select code points: " .. t_4)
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
  local s4 = '{"x":null,"y":123,"z":123456789012}'
  local ast = parseJson(s4)
  local obj = temper.cast_to(ast, JsonObject)
  local xAst = obj:propertyValueOrThrow("x")
  local yAst = obj:propertyValueOrThrow("y")
  temper.log("for x, got JSON null: " .. tostring(temper.instance_of(xAst, JsonNull)))
  temper.log("for y, got JSON numeric: " .. tostring(temper.instance_of(yAst, JsonNumeric)))
  local intOrNullAdapter2 = OrNullJsonAdapter(int32JsonAdapter())
  local x2 = intOrNullAdapter2:decodeFromJson(xAst, NullInterchangeContext.instance)
  local y2 = intOrNullAdapter2:decodeFromJson(yAst, NullInterchangeContext.instance)
  temper.log("x ?? -1 -> " .. (temper.is_null(x2) and -1 or (x2 --[[@as integer]])))
  temper.log("y ?? -1 -> " .. (temper.is_null(y2) and -1 or (y2 --[[@as integer]])))
  local zAst = obj:propertyValueOrThrow("z")
  local int64OrNullAdapter = OrNullJsonAdapter(int64JsonAdapter())
  local z = int64OrNullAdapter:decodeFromJson(zAst, NullInterchangeContext.instance)
  temper.log("z ?? -1 -> " .. temper.int64_tostring(temper.is_null(z) and int64_neg1 or (z --[[@as integer]])))
end
local normalJson = JsonTextProducer()
parseJsonToProducer('{\n  "foo": "bar",\n  "baz": [\n    "boo",\n    { "f": 1, "a": null, "r": 123.0 }\n  ]\n}\n', normalJson)
temper.log("Normalized:")
temper.log(normalJson:toJsonString())

return {}
