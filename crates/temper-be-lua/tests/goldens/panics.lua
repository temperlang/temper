local temper = require("temper-core")
local int64_neg7 = temper.int64_constructor(-7)
local int64_5000000000 = temper.int64_constructor(1, 705032704)
local Regex = require("std/regex").Regex
local RegexNode = require("std/regex").RegexNode
local Repeat = require("std/regex").Repeat
local CodeSet = require("std/regex").CodeSet
local CodePart = require("std/regex").CodePart
local CodeRange = require("std/regex").CodeRange
local Group = require("std/regex").Group
local Match = require("std/regex").Match
local JsonError = require("std/json").JsonError
local JsonTextProducer = require("std/json").JsonTextProducer
local JsonSyntaxError = require("std/json").JsonSyntaxError
local parseJson = require("std/json").parseJson
local Date = require("std/temporal").Date
local InvalidDate = require("std/temporal").InvalidDate
local InvalidIsoDate = require("std/temporal").InvalidIsoDate

---@class panics.Shape

---@class panics.Shape.type: temper.Type
local Shape = temper.type("panics.Shape")

---@class panics.Square: panics.Shape
---@field side integer

---@class panics.Square.type: temper.Type
---@operator call: panics.Square
local Square = temper.type("panics.Square", Shape)

---@param this panics.Square
---@param side integer
function Square.constructor(this, side)
  this.side = side
end

---@class panics.Circle: panics.Shape

---@class panics.Circle.type: temper.Type
---@operator call: panics.Circle
local Circle = temper.type("panics.Circle", Shape)

---@param this panics.Circle
function Circle.constructor(this)
end

---@class panics.Problem
---@field message string
---@field cause any

---@class panics.Problem.type: temper.Type
local Problem = temper.error_type("panics.Problem")

---@class panics.Positive: panics.Problem
---@field n integer
---@field message string

---@class panics.Positive.type: temper.Type
---@operator call: panics.Positive
local Positive = temper.type("panics.Positive", Problem)

---@param this panics.Positive
---@param n integer
function Positive.constructor(this, n)
  this.n = n
end

---@param this panics.Positive
---@return string
function Positive.get.message(this)
  return "positive (n: " .. this.n .. ")"
end

---@class panics.NotSquare: panics.Problem
---@field message string

---@class panics.NotSquare.type: temper.Type
---@operator call: panics.NotSquare
local NotSquare = temper.type("panics.NotSquare", Problem)

---@param this panics.NotSquare
function NotSquare.constructor(this)
end

---@param this panics.NotSquare
---@return string
function NotSquare.get.message(this)
  return "not square"
end

---@param n integer
---@return integer
local function failing(n)
  if n > 0 then
    error(Positive(n))
  end
  return n
end

---@param s panics.Shape
---@return panics.Square
local function downcast(s)
  if temper.instance_of(s, Square) then
    return s --[[@as panics.Square]]
  else
    error(NotSquare())
  end
end

---@param f fun(): integer
---@return integer
local function calling(f)
  ---@type integer
  local t_1
  if not temper.catch(function()
    t_1 = f()
  end, Problem) then
    t_1 = -9
  end
  return t_1
end

---@param codePoint integer
---@return string
local function appending(codePoint)
  local sb = temper.stringbuilder_constructor()
  temper.stringbuilder_appendcodepoint(sb, codePoint)
  return temper.stringbuilder_tostring(sb)
end

---@param text string
---@return string
local function parsing(text)
  parseJson(text)
  return "parsed"
end

---@param n integer
---@return integer
local function explode(n)
  if n > 0 then
    error("panic")
  end
  error(Positive(n))
end

---@param name string
---@return integer
local function noted(name)
  temper.log(name .. " fallback")
  return -2
end

---@return integer
local function inner()
  ---@type integer
  local t_1
  if not temper.catch(function()
    t_1 = explode(1)
  end, Positive) then
    t_1 = noted("inner")
  end
  return t_1
end

---@type integer
local zero
if not temper.catch(function()
  zero = failing(0)
end, Positive) then
  zero = -1
end
---@type integer
local a
if not temper.catch(function()
  a = failing(1)
end, Positive) then
  a = -1
end
---@type integer
local b
if not temper.catch(function()
  b = downcast(Circle()).side
end, NotSquare) then
  b = -2
end
---@type integer
local e
if not temper.catch(function()
  e = temper.string_toint32("nope")
end, temper.ParseError) then
  e = -5
end
---@type number
local f
if not temper.catch(function()
  f = temper.string_tofloat64("x")
end, temper.ParseError) then
  f = -6.0
end
---@type string
local g
if not temper.catch(function()
  g = temper.string_fromcodepoint(1114112)
end, temper.InvalidCodePoint) then
  g = "?"
end
local digits = Repeat(CodeSet({ CodeRange(48, 57) }, false), 1, temper.null, false):compiled()
local subject3 = digits:find("none")
local subject2 = temper.is_null(subject3) and temper.null or (subject3 --[[@as std.regex.Match]]).full
local subject = temper.is_null(subject2) and temper.null or (subject2 --[[@as std.regex.Group]]).value
local h = temper.is_null(subject) and "no digits" or (subject --[[@as string]])
local i = calling(function() return failing(2) end)
temper.log(a .. " " .. b .. " " .. e .. " " .. tostring(temper.float_eq(f, -6.0)) .. " " .. g .. " " .. h .. " " .. i)
---@type integer
local k
if not temper.catch(function()
  k = temper.string_toint64("zz")
end, temper.ParseError) then
  k = int64_neg7
end
---@type integer
local l
if not temper.catch(function()
  l = temper.string_toint32("99999999999")
end, temper.ParseError) then
  l = -8
end
---@type integer
local m
if not temper.catch(function()
  m = temper.float64_toint32(1e20)
end, temper.ParseError) then
  m = -9
end
---@type integer
local n
if not temper.catch(function()
  n = temper.int64_toint32(int64_5000000000)
end, temper.ParseError) then
  n = -10
end
local points = { 65, 1114112 }
---@type string
local o
local t_1, e2 = temper.catch(function()
  o = temper.string_fromcodepoints(points)
end, temper.InvalidCodePoint)
if not t_1 then
  o = temper.error_message(e2)
end
---@type string
local q
local t_2, e3 = temper.catch(function()
  q = appending(-1)
end, temper.InvalidCodePoint)
if not t_2 then
  q = temper.error_message(e3)
end
local builder = temper.mapbuilder_constructor()
---@type integer
local r
if not temper.catch(function()
  r = temper.mapped_get(builder, "x")
end, temper.MissingKey) then
  r = -11
end
---@type string
local r2
local t_3, e4 = temper.catch(function()
  r2 = tostring(temper.mapbuilder_remove(builder, "y"))
end, temper.MissingKey)
if not t_3 then
  r2 = temper.error_message(e4)
end
---@type string
local s
if not temper.catch(function()
  s = temper.date_tostring(temper.date_constructor(2023, 2, 30))
end, InvalidDate) then
  s = "no date"
end
---@type string
local t
if not temper.catch(function()
  t = temper.date_tostring(temper.date_fromisostring("2023-13-01"))
end, InvalidIsoDate) then
  t = "bad date"
end
---@type string
local u
if not temper.catch(function()
  u = parsing("[1,")
end, JsonError) then
  u = "bad json"
end
local partial = JsonTextProducer()
partial:startObject()
---@type string
local v
local t_4, e5 = temper.catch(function()
  v = partial:toJsonString()
end, JsonSyntaxError)
if not t_4 then
  v = e5.problem
end
temper.log(temper.int64_tostring(k) .. " " .. l .. " " .. m .. " " .. n .. " " .. o .. " " .. q .. " " .. r .. " " .. r2 .. " " .. s .. " " .. t .. " " .. u)
temper.log(v)
temper.log("panicking")
---@type integer
local p
if not temper.catch(function()
  p = inner()
end, Positive) then
  p = -1
end
temper.log("after the panic " .. p)

return {}
