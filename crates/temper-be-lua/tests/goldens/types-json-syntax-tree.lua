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
local int64JsonAdapter = require("std/json").int64JsonAdapter
local JsonString = require("std/json").JsonString
local JsonInt32 = require("std/json").JsonInt32
local JsonInt64 = require("std/json").JsonInt64
local JsonFloat64 = require("std/json").JsonFloat64
local JsonNumericToken = require("std/json").JsonNumericToken
local JsonBoolean = require("std/json").JsonBoolean

---@param s string
---@return string
local function quoteJson(s)
  local p = JsonTextProducer()
  p:stringValue(s)
  ---@type string
  local t_1
  if not temper.pcall(function()
    t_1 = p:toJsonString()
  end) then
    t_1 = "?!"
  end
  return t_1
end

---@param t std.json.JsonSyntaxTree
---@return string
local function describeJson(t)
  if temper.instance_of(t, JsonObject) then
    local parts = temper.listbuilder_constructor()
    temper.mapped_foreach((t --[[@as std.json.JsonObject]]).properties, function(k, vs) temper.listbuilder_add(parts, quoteJson(k) .. ":[" .. temper.listed_join(vs, ",", function(v) return describeJson(v) end) .. "]") end)
    return "{" .. temper.listed_join(parts, ",", function(p) return p end) .. "}"
  elseif temper.instance_of(t, JsonArray) then
    return "[" .. temper.listed_join((t --[[@as std.json.JsonArray]]).elements, ",", function(v) return describeJson(v) end) .. "]"
  elseif temper.instance_of(t, JsonString) then
    return quoteJson((t --[[@as std.json.JsonString]]).content) .. "#" .. temper.string_countbetween((t --[[@as std.json.JsonString]]).content, 1, temper.string_end((t --[[@as std.json.JsonString]]).content))
  elseif temper.instance_of(t, JsonInt32) then
    return "i32 " .. (t --[[@as std.json.JsonInt32]]).content
  elseif temper.instance_of(t, JsonInt64) then
    return "i64 " .. temper.int64_tostring((t --[[@as std.json.JsonInt64]]).content)
  elseif temper.instance_of(t, JsonFloat64) then
    return "f64 " .. temper.float64_tostring((t --[[@as std.json.JsonFloat64]]).content)
  elseif temper.instance_of(t, JsonNumericToken) then
    return "token " .. (t --[[@as std.json.JsonNumericToken]]).content
  elseif temper.instance_of(t, JsonBoolean) then
    return tostring((t --[[@as std.json.JsonBoolean]]).content)
  elseif temper.instance_of(t, JsonNull) then
    return "null"
  else
    return "?"
  end
end

---@param s string
---@return string
local function parseOutcome(s)
  local p = JsonSyntaxTreeProducer()
  parseJsonToProducer(s, p)
  local error_ = p.jsonError
  if not temper.is_null(error_) then
    return "error: " .. (error_ --[[@as string]])
  end
  ---@type string
  local t_1
  if not temper.pcall(function()
    t_1 = describeJson(p:toJsonSyntaxTree())
  end) then
    t_1 = "MISSING ERROR"
  end
  return t_1
end

do
  local list = { "[]", " [] ", " [ ] ", "[1]", "null" }
  local length = temper.list_length(list)
  local i = 0
  while i < length do
    local s = temper.list_get(list, i)
    i = temper.int32_add(i, 1)
    ---@type std.json.JsonSyntaxTree|temper.Null
    local jsonValue
    if not temper.pcall(function()
      jsonValue = parseJson(s)
    end) then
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
    local bubbled = false
    local p = JsonSyntaxTreeProducer()
    parseJsonToProducer(s2, p)
    if not temper.pcall(function()
      p:toJsonSyntaxTree()
    end) then
      bubbled = true
    end
    local error_ = p.jsonError
    temper.log("`" .. s2 .. "` has" .. (bubbled and "" or " no") .. " error: " .. (temper.is_null(error_) and "MISSING ERROR" or (error_ --[[@as string]])))
  end
end
local selectCodePoints = "\000\001\002\003\004\005\006\007\008\t\n\011\012\r\014\015\016\017\018\019\020\021\022\023\024\025\026\027\028\029\030\031 -𐀀--퟿\226\128\168\226\128\169\194\133"
do
  local p2 = JsonTextProducer(NullInterchangeContext.instance)
  p2:stringValue(selectCodePoints)
  ---@type string
  local t_1
  if not temper.pcall(function()
    t_1 = p2:toJsonString()
  end) then
    t_1 = "?!"
  end
  temper.log("string with select code points: " .. t_1)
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
  local ast = parseJson(s3)
  local obj = temper.cast_to(ast, JsonObject)
  local xAst = obj:propertyValueOrBubble("x")
  local yAst = obj:propertyValueOrBubble("y")
  temper.log("for x, got JSON null: " .. tostring(temper.instance_of(xAst, JsonNull)))
  temper.log("for y, got JSON numeric: " .. tostring(temper.instance_of(yAst, JsonNumeric)))
  local intOrNullAdapter2 = OrNullJsonAdapter(int32JsonAdapter())
  local x2 = intOrNullAdapter2:decodeFromJson(xAst, NullInterchangeContext.instance)
  local y2 = intOrNullAdapter2:decodeFromJson(yAst, NullInterchangeContext.instance)
  temper.log("x ?? -1 -> " .. (temper.is_null(x2) and -1 or (x2 --[[@as integer]])))
  temper.log("y ?? -1 -> " .. (temper.is_null(y2) and -1 or (y2 --[[@as integer]])))
  local zAst = obj:propertyValueOrBubble("z")
  local int64OrNullAdapter = OrNullJsonAdapter(int64JsonAdapter())
  local z = int64OrNullAdapter:decodeFromJson(zAst, NullInterchangeContext.instance)
  temper.log("z ?? -1 -> " .. temper.int64_tostring(temper.is_null(z) and int64_neg1 or (z --[[@as integer]])))
end
local normalJson = JsonTextProducer()
parseJsonToProducer('{\n  "foo": "bar",\n  "baz": [\n    "boo",\n    { "f": 1, "a": null, "r": 123.0 }\n  ]\n}\n', normalJson)
temper.log("Normalized:")
temper.log(normalJson:toJsonString())
do
  local list3 = { '""', '"abc"', '"😀é中"', '{"😀":"中"}', '"/"', '"\\/"', '"a\\"b"', '"\\""', '"\\\\"', '"a\\\\"', '"\\\\a"', '"a\\\\b\\/c\\b\\f\\n\\r\\t"', '"\\u0041\\u00e9\\u4e2d"', '"\\u00E9\\u00e9"', '"ab\\u0063"', '"\\uD83D\\uDE00"', '"\\ud83d\\ude00"', '"\\uD83D\\uDE00x"', '"x\\uD83D\\uDE00"', '["a","b\\n",""]', '{"a\\nb":"c\\td"}', '{"\\u0041":1}', '{"":1,"":""}', '"abc" ' }
  local length3 = temper.list_length(list3)
  local i3 = 0
  while i3 < length3 do
    local s4 = temper.list_get(list3, i3)
    i3 = temper.int32_add(i3, 1)
    temper.log("`" .. s4 .. "` -> " .. parseOutcome(s4))
  end
end
do
  local list4 = { '"abc', '"', '"a\\', '"\\', '"\\u', '"\\u00"', '"\\u004"x', '"\\u12"', '"\\u12g4"', '"a\\x"', '"\\U0041"', '"\\0"', '"abc"def', '{"a\\', '{"a', '{"', '{"a":"b' }
  local length4 = temper.list_length(list4)
  local i4 = 0
  while i4 < length4 do
    local s5 = temper.list_get(list4, i4)
    i4 = temper.int32_add(i4, 1)
    temper.log("`" .. s5 .. "` -> " .. parseOutcome(s5))
  end
end
do
  local list5 = { '["abc, "def"]', '{"a:1, "b":2}', '{"a":"b, "c":"d"}', '"a\\\\\\"b"', '["a\\\\", "b"]', '{"a\\\\":"\\\\"}', '{"a\\"":1}', '["x","a\\"b"]', '"a"b"', '{"a"x"b":1}' }
  local length5 = temper.list_length(list5)
  local i5 = 0
  while i5 < length5 do
    local s6 = temper.list_get(list5, i5)
    i5 = temper.int32_add(i5, 1)
    temper.log("`" .. s6 .. "` -> " .. parseOutcome(s6))
  end
end
do
  local sb = temper.stringbuilder_constructor()
  do
    local k = 0
    while k < 1000 do
      temper.stringbuilder_append(sb, "ab")
      k = temper.int32_add(k, 1)
    end
  end
  local ab = temper.stringbuilder_tostring(sb)
  local sb2 = temper.stringbuilder_constructor()
  do
    local k2 = 0
    while k2 < 300 do
      temper.stringbuilder_append(sb2, "é中😀")
      k2 = temper.int32_add(k2, 1)
    end
  end
  local wide = temper.stringbuilder_tostring(sb2)
  local longCases = { { "plain", '"' .. ab .. '"', ab }, { "escape at the end", '"' .. ab .. '\\n"', ab .. "\n" }, { "escape at the start", '"\\t' .. ab .. '"', "\t" .. ab }, { "escaped quote between", '"' .. ab .. '\\"' .. ab .. '"', ab .. '"' .. ab }, { "non-ASCII", '"' .. wide .. '"', wide }, { "non-ASCII and an escape", '"' .. wide .. "\\u00e9" .. wide .. '"', wide .. "é" .. wide } }
  do
    local length6 = temper.list_length(longCases)
    local i6 = 0
    while i6 < length6 do
      local c = temper.list_get(longCases, i6)
      i6 = temper.int32_add(i6, 1)
      ---@type std.json.JsonSyntaxTree|temper.Null
      local tree
      if not temper.pcall(function()
        tree = parseJson(temper.list_get(c, 1))
      end) then
        tree = temper.null
      end
      ---@type std.json.JsonSyntaxTree|temper.Null
      local keyTree
      if not temper.pcall(function()
        keyTree = parseJson("{" .. temper.list_get(c, 1) .. ":0}")
      end) then
        keyTree = temper.null
      end
      temper.log("long, " .. temper.list_get(c, 0) .. ": " .. tostring(not temper.is_null(tree) and temper.instance_of(tree --[[@as std.json.JsonSyntaxTree]], JsonString) and (tree --[[@as std.json.JsonString]]).content == temper.list_get(c, 2)) .. ", as a key: " .. tostring(not temper.is_null(keyTree) and temper.instance_of(keyTree --[[@as std.json.JsonSyntaxTree]], JsonObject) and temper.mapped_has((keyTree --[[@as std.json.JsonObject]]).properties, temper.list_get(c, 2))))
    end
  end
  temper.log("long, unclosed: " .. parseOutcome('"' .. ab))
  local badEscape = parseOutcome('"' .. ab .. "\\x" .. ab .. '"')
  temper.log("long, bad escape: " .. tostring(badEscape == "error: Expected escape sequence, but got `" .. ab .. '"`'))
end
do
  local list6 = { "0", "-0", "7", "-7", "100", "1000000", "123456789", "-123456789", "999999999", "-999999999", "1000000000", "-1000000000", "1234567890", "2147483647", "2147483648", "-2147483648", "-2147483649", "9223372036854775807", "-9223372036854775807", "9223372036854775808", "-9223372036854775809", "99999999999999999999", "12345678901234567890123", "[999999999,1000000000,-1234567890]", "[12345678901234567890,2]", '{"n":-2147483649}', "1.8e308", "1e999", "-1e999", "123456789 ", "1234567890 ", "[-0,0]" }
  local length7 = temper.list_length(list6)
  local i7 = 0
  while i7 < length7 do
    local s7 = temper.list_get(list6, i7)
    i7 = temper.int32_add(i7, 1)
    temper.log("`" .. s7 .. "` -> " .. parseOutcome(s7))
  end
end
do
  ---@type std.json.JsonSyntaxTree|temper.Null
  local negativeZero
  if not temper.pcall(function()
    negativeZero = parseJson("-0")
  end) then
    negativeZero = temper.null
  end
  local negativeZeroFloat = not temper.is_null(negativeZero) and temper.instance_of(negativeZero --[[@as std.json.JsonSyntaxTree]], JsonInt32) and temper.float64_tostring(temper.int32_tofloat64((negativeZero --[[@as std.json.JsonInt32]]).content)) or "?"
  temper.log("`-0` as Float64: " .. negativeZeroFloat)
end
local floatCases = { "0.5", "-0.5", "0.0", "-0.0", "2147483647.0", "123456789012.5", "9223372036854775807.5", "0.0000001", "1.25e3", "1E-2", "1e+2", "1e5", "0e0", "0E+0", "-0e-0", "1e-400", "1.7976931348623157e308", "123456789e2", "-123456789.5", "1234567890e0", "-1234567890.5" }
local floatValues = { 0.5, -0.5, 0.0, -1 / math.huge, 2147483647.0, 123456789012.5, 9.223372036854776e18, 1e-7, 1250.0, 0.01, 100.0, 100000.0, 0.0, 0.0, -1 / math.huge, 0.0, 1.7976931348623157e308, 12345678900.0, -123456789.5, 1234567890.0, -1234567890.5 }
do
  local k3 = 0
  while k3 < temper.list_length(floatCases) do
    local s8 = temper.list_get(floatCases, k3)
    ---@type std.json.JsonSyntaxTree|temper.Null
    local tree2
    if not temper.pcall(function()
      tree2 = parseJson(s8)
    end) then
      tree2 = temper.null
    end
    local ok = not temper.is_null(tree2) and temper.instance_of(tree2 --[[@as std.json.JsonSyntaxTree]], JsonFloat64) and temper.float64_tostring((tree2 --[[@as std.json.JsonFloat64]]).content) == temper.float64_tostring(temper.list_get(floatValues, k3))
    temper.log("`" .. s8 .. "` -> " .. (ok and "f64 as expected" or parseOutcome(s8)))
    k3 = temper.int32_add(k3, 1)
  end
end
do
  local list7 = { "01", "00", "-01", "007", "0x10", "-", "- 1", "--1", "+1", ".5", "-.5", "-a", "1.", "1.e5", "1.5.2", "1e", "1E", "1e+", "1.0e-", "0.5e+", "1ee5", "1e5e5", "12a" }
  local length8 = temper.list_length(list7)
  local i8 = 0
  while i8 < length8 do
    local s9 = temper.list_get(list7, i8)
    i8 = temper.int32_add(i8, 1)
    temper.log("`" .. s9 .. "` -> " .. parseOutcome(s9))
  end
end
do
  local list8 = { "true", "false", "null", "tru", "nul", "fals", "nulll", "falsey", "True", "NaN", "Infinity", "-Infinity", "true false", "", " ", "{}", "[]", ' { "a" : 1 , "b" : [ true , false , null ] } ', '{"a":1,"a":2,"b":3,"a":4}', '{"k":{"k":{"k":[]}},"j":{}}', '[{"id":1,"name":"x"},{"id":2,"name":"y","tags":["a","b"]}]', "{", '{"a"', '{"a":', '{"a":1', '{"a":1,', '{"a" 1}', '{"a":}', '{"a":1,}', '{"a":1 "b":2}', "{,}", "{1:2}", "[", "[1", "[1,", "[1,2", "[1 2]", '["a" "b"]', "[1]x" }
  local length9 = temper.list_length(list8)
  local i9 = 0
  while i9 < length9 do
    local s10 = temper.list_get(list8, i9)
    i9 = temper.int32_add(i9, 1)
    temper.log("`" .. s10 .. "` -> " .. parseOutcome(s10))
  end
end
temper.log("spaces: " .. parseOutcome(" \t\n\r[\t1\n,\r2 ] \n"))

return {}
