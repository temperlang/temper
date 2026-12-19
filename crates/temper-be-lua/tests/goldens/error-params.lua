local temper = require("temper-core")
local Match = require("std/regex").Match
local Regex = require("std/regex").Regex
local RegexNode = require("std/regex").RegexNode
local Repeat = require("std/regex").Repeat
local CodeSet = require("std/regex").CodeSet
local CodePart = require("std/regex").CodePart
local CodeRange = require("std/regex").CodeRange
local CodePoints = require("std/regex").CodePoints

---@type string[]
local ks
---@type table<string, integer>
local m

---@class error-params.ErrorParamsError
---@field message string
---@field cause any

---@class error-params.ErrorParamsError.type: temper.Type
local ErrorParamsError = temper.error_type("error-params.ErrorParamsError")

---@class error-params.Missing: error-params.ErrorParamsError
---@field key string
---@field message string

---@class error-params.Missing.type: temper.Type
---@operator call: error-params.Missing
local Missing = temper.type("error-params.Missing", ErrorParamsError)

---@param this error-params.Missing
---@param key string
function Missing.constructor(this, key)
  this.key = key
end

---@param this error-params.Missing
---@return string
function Missing.get.message(this)
  return "missing (key: " .. this.key .. ")"
end

---@param key string
---@return integer
local function find(key)
  if key == "one" then
    return 1
  end
  if key == "two" then
    return 2
  end
  error(Missing(key))
end

---@generic T
---@generic R
---@param xs T[]
---@param f fun(arg0: T): R
---@return R[]
local function mapAll(xs, f)
  local out = temper.listbuilder_constructor()
  do
    local length = temper.list_length(xs)
    local i = 0
    while i < length do
      local x = temper.list_get(xs, i)
      i = temper.int32_add(i, 1)
      temper.listbuilder_add(out, f(x))
    end
  end
  return temper.listbuilder_tolist(out)
end

---@param keys string[]
---@return integer[]
local function found(keys)
  return mapAll(keys, function(k) return find(k) end)
end

---@param keys string[]
---@return string
local function shown(keys)
  ---@type integer[]
  local ns
  ---@type error-params.Missing|temper.Null
  local caught = temper.null
  ---@type integer[]|temper.Null
  local held = temper.null
  local t_1, failure = temper.catch(function()
    held = found(keys)
  end, Missing)
  if not t_1 then
    caught = failure
  end
  if temper.is_null(held) then
    local e = caught --[[@as error-params.Missing]]
    return "missing " .. e.key
  else
    ns = held --[=[@as integer[]]=]
  end
  return temper.listed_join(ns, ",", function(n) return tostring(n) end)
end

---@param f fun(arg0: integer): integer
---@param n integer
---@return integer
local function applied(f, n)
  return f(n)
end

---@param a fun(arg0: string): integer
---@param b fun(arg0: string): integer
---@param key string
---@return integer
local function both(a, b, key)
  return temper.int32_add(a(key), b(key))
end

---@class error-params.Unknown: error-params.ErrorParamsError
---@field word string
---@field message string

---@class error-params.Unknown.type: temper.Type
---@operator call: error-params.Unknown
local Unknown = temper.type("error-params.Unknown", ErrorParamsError)

---@param this error-params.Unknown
---@param word string
function Unknown.constructor(this, word)
  this.word = word
end

---@param this error-params.Unknown
---@return string
function Unknown.get.message(this)
  return "unknown (word: " .. this.word .. ")"
end

---@param key string
---@return integer
local function word(key)
  if key == "ten" then
    return 10
  end
  error(Unknown(key))
end

---@param key string
---@return string
local function either(key)
  ---@type integer
  local n
  ---@type error-params.ErrorParamsError|temper.Null
  local caught = temper.null
  ---@type integer|temper.Null
  local held = temper.null
  local t_1, failure = temper.catch(function()
    held = both(function(item) return find(item) end, function(item2) return word(item2) end, key)
  end, ErrorParamsError)
  if not t_1 then
    caught = failure
  end
  if temper.is_null(held) then
    local e = caught --[[@as error-params.ErrorParamsError]]
    return temper.instance_of(e, Missing) and "no " .. (e --[[@as error-params.Missing]]).key or (temper.instance_of(e, Unknown) and "unknown " .. (e --[[@as error-params.Unknown]]).word or error("panic"))
  else
    n = held --[[@as integer]]
  end
  return tostring(n)
end

---@param keys string[]
---@return string
local function parts(keys)
  local found = temper.listed_filter(keys, function(k) return find(k) > 1 end)
  local total = temper.listed_reducefrom(keys, 0, function(n, k2) return temper.int32_add(n, find(k2)) end)
  return temper.listed_join(found, ",", function(k3) return k3 end) .. " " .. total .. " " .. temper.listed_join(keys, "+", function(k4) return tostring(find(k4)) end)
end

---@return string
local function reduced()
  ---@param a string
  ---@param b string
  ---@return string
  local function fn(a, b)
    if find(b) > 0 then
      return a .. b
    else
      return a
    end
  end
  return temper.listed_reduce(ks, fn)
end

---@return string[]
local function sortedByKey()
  return temper.listed_sorted(ks, function(a, b) return temper.int32_sub(find(a), find(b)) end)
end

local function sortedHere()
  local b = temper.listbuilder_constructor()
  temper.listbuilder_addall(b, ks)
  temper.listbuilder_sort(b, function(x, y) return temper.int32_sub(find(y), find(x)) end)
end

local function each()
  do
    local length = temper.list_length(ks)
    local i = 0
    while i < length do
      local k = temper.list_get(ks, i)
      i = temper.int32_add(i, 1)
      temper.log("each " .. find(k))
    end
  end
end

local function codes()
  do
    local string_ = "ox"
    local i = 1
    while temper.string_hasindex(string_, i) do
      local c = temper.string_get(string_, i)
      i = temper.string_next(string_, i)
      temper.log("code " .. find(c == 111 and "one" or "six"))
    end
  end
end

local function entries()
  temper.mapped_foreach(m, function(k, v) temper.log("entry " .. k .. " " .. v) end)
  temper.mapped_foreach(m, function(k2, v2) temper.log("entry " .. find(k2) .. " " .. v2) end)
end

---@return integer[]
local function listed()
  return temper.mapped_tolistwith(m, function(k, v) return temper.int32_add(find(k), v) end)
end

---@return integer[]
local function built()
  return temper.list_tolistbuilder(temper.mapped_tolistwith(m, function(k, v) return temper.int32_add(find(k), v) end))
end

---@class error-params.Holder
---@field n integer

---@class error-params.Holder.type: temper.Type
---@operator call: error-params.Holder
local Holder = temper.type("error-params.Holder")

---@param this error-params.Holder
---@param f fun(arg0: string): integer
---@param key string
function Holder.constructor(this, f, key)
  this.n = f(key)
end

---@param key string
---@return error-params.Holder
local function holding(key)
  return Holder(find, key)
end

---@generic T
---@param xs T[]
---@param f fun(arg0: T): T
---@return T[]
local function mapTwice(xs, f)
  local once = mapAll(xs, f)
  return temper.listed_map(once, f)
end

---@param n integer
---@return integer
local function upToTwo(n)
  if n > 2 then
    error(Missing(tostring(n)))
  end
  return temper.int32_add(n, 1)
end

---@alias error-params.Step fun(x: integer): integer

---@alias error-params.PlainStep fun(x: integer): integer

---@param steps error-params.Step[]
---@param x integer
---@return integer
local function runSteps(steps, x)
  local t = 0
  do
    local length = temper.list_length(steps)
    local i = 0
    while i < length do
      local s = temper.list_get(steps, i)
      i = temper.int32_add(i, 1)
      t = temper.int32_add(t, s(x))
    end
  end
  return t
end

---@param steps error-params.Step[]
---@param f error-params.Step
local function addStep(steps, f)
  temper.listbuilder_add(steps, f)
end

---@param f error-params.PlainStep
---@param x integer
---@return integer
local function applyPlain(f, x)
  return f(x)
end

---@param n integer
---@return integer
local function plusOne(n)
  return temper.int32_add(n, 1)
end

---@param text string
---@return string
local function keyed(text)
  ---@param m std.regex.Match
  ---@return string
  local function fn(m)
    temper.log("seen " .. m.full.value)
    return tostring(find(m.full.value))
  end
  return Regex(Repeat(CodeSet({ CodeRange(97, 122) }, false), 1, temper.null, false)):replace(text, fn)
end

---@param m std.regex.Match
---@return string
local function bracketed(m)
  return "<" .. m.full.value .. ">"
end

local doubled = mapAll({ 1, 2, 3 }, function(n) return temper.int32_mul(n, 2) end)
local safe = function(n) return temper.int32_add(n, 1) end
temper.log(temper.listed_join(doubled, ",", function(n) return tostring(n) end) .. " " .. safe(1))
---@type integer[]
local named
if not temper.catch(function()
  named = mapAll({ "two", "one" }, find)
end, Missing) then
  named = {}
end
temper.log(shown({ "one", "two" }) .. " " .. shown({ "one", "six", "ten" }) .. " " .. temper.list_length(named))
---@type integer
local six
if not temper.catch(function()
  six = applied(function(n) return temper.int32_mul(n, 3) end, 2)
end, Missing) then
  six = -1
end
temper.log(tostring(six))
---@type integer
local twelve
if not temper.catch(function()
  twelve = both(find, function(k) return 10 end, "two")
end, Missing) then
  twelve = -1
end
---@type integer
local lost
local t_1, e = temper.catch(function()
  lost = both(find, find, "six")
end, Missing)
if not t_1 then
  temper.log("lost " .. e.key)
  lost = -1
end
temper.log(twelve .. " " .. lost)
temper.log(either("one") .. " " .. either("ten"))
---@type string
local t_2
if not temper.catch(function()
  t_2 = parts({ "one", "two" })
end, Missing) then
  t_2 = "?"
end
temper.log(t_2)
---@type string
local t_3
local t_4, e2 = temper.catch(function()
  t_3 = parts({ "one", "six" })
end, Missing)
if not t_4 then
  t_3 = "missing " .. e2.key
end
temper.log(t_3)
temper.log(temper.listed_join(temper.listed_sorted({ 3, 1, 2 }, function(a, b) return temper.int32_sub(a, b) end), ",", function(n) return tostring(n) end))
ks = { "one", "two", "six" }
m = temper.map_constructor({ temper.pair_constructor("one", 1), temper.pair_constructor("six", 2) })
local safeBuilt = temper.list_tolistbuilder(temper.mapped_tolistwith(m, function(k, v) return temper.int32_mul(v, 10) end))
temper.listbuilder_add(safeBuilt, 30)
---@type string
local t_5
if not temper.catch(function()
  t_5 = reduced()
end, Missing) then
  t_5 = "r"
end
---@type integer
local t_6
if not temper.catch(function()
  t_6 = temper.list_length(sortedByKey())
end, Missing) then
  t_6 = -1
end
temper.log(t_5 .. " " .. t_6)
if not temper.catch(function()
  sortedHere()
end, Missing) then
  temper.log("sort failed")
end
if not temper.catch(function()
  each()
end, Missing) then
  temper.log("each failed")
end
if not temper.catch(function()
  codes()
end, Missing) then
  temper.log("codes failed")
end
if not temper.catch(function()
  entries()
end, Missing) then
  temper.log("entries failed")
end
---@type integer
local t_7
if not temper.catch(function()
  t_7 = temper.list_length(listed())
end, Missing) then
  t_7 = -2
end
local string_ = t_7 .. " "
---@type integer
local t_8
if not temper.catch(function()
  t_8 = temper.listbuilder_length(built())
end, Missing) then
  t_8 = -3
end
temper.log(string_ .. t_8 .. " " .. temper.listed_join(safeBuilt, ",", function(n) return tostring(n) end))
local held = Holder(function(k) return 4 end, "four")
---@type error-params.Holder|temper.Null
local heldTwo
if not temper.catch(function()
  heldTwo = holding("two")
end, Missing) then
  heldTwo = temper.null
end
---@type error-params.Holder|temper.Null
local heldSix
local t_9, e3 = temper.catch(function()
  heldSix = holding("six")
end, Missing)
if not t_9 then
  temper.log("missing " .. e3.key)
  heldSix = temper.null
end
local string_2 = held.n .. " "
local subject = temper.is_null(heldTwo) and temper.null or (heldTwo --[[@as error-params.Holder]]).n
local value = string_2 .. (temper.is_null(subject) and -1 or (subject --[[@as integer]])) .. " "
local subject2 = temper.is_null(heldSix) and temper.null or (heldSix --[[@as error-params.Holder]]).n
temper.log(value .. (temper.is_null(subject2) and -1 or (subject2 --[[@as integer]])))
local bumped = temper.listed_map({ 1, 2 }, safe)
local twice = mapTwice({ 1, 2 }, safe)
---@type integer[]
local failed
local t_10, e4 = temper.catch(function()
  failed = mapTwice({ 1, 2 }, upToTwo)
end, Missing)
if not t_10 then
  temper.log("missing " .. e4.key)
  failed = {}
end
temper.log(temper.listed_join(bumped, ",", function(n) return tostring(n) end) .. " " .. temper.listed_join(twice, ",", function(n) return tostring(n) end) .. " " .. temper.list_length(failed))
local stepList = { plusOne, function(n) return temper.int32_mul(n, 2) end }
local stepBuilder = temper.listbuilder_constructor()
temper.listbuilder_add(stepBuilder, plusOne)
addStep(stepBuilder, function(n) return temper.int32_mul(n, 10) end)
temper.log("steps " .. runSteps(stepList, 3) .. " " .. runSteps(temper.listbuilder_tolist(stepBuilder), 1) .. " " .. temper.listbuilder_length(stepBuilder))
local failingSteps = temper.listbuilder_constructor()
addStep(failingSteps, function(n) return temper.int32_add(find("three"), n) end)
---@type integer
local stepsFailed
local t_11, e5 = temper.catch(function()
  stepsFailed = runSteps(temper.listbuilder_tolist(failingSteps), 0)
end, Missing)
if not t_11 then
  temper.log("missing " .. e5.key)
  stepsFailed = -1
end
local firstPlain = temper.listed_get(stepBuilder, 0)
local backToStep = firstPlain
local asMapper = firstPlain
local mappedOnce = temper.listed_map({ 1, 2 }, firstPlain)
local mappedKept = temper.listed_map({ 3 }, asMapper)
local mapperPlain = asMapper
temper.log("converted " .. firstPlain(1) .. " " .. applyPlain(firstPlain, 2) .. " " .. backToStep(3) .. " " .. runSteps({ backToStep, firstPlain }, 0) .. " " .. stepsFailed)
temper.log("mapped " .. temper.listed_join(mappedOnce, ",", function(n) return tostring(n) end) .. " " .. temper.list_get(mappedKept, 0) .. " " .. applyPlain(mapperPlain, 5))
---@type string
local allKeyed
if not temper.catch(function()
  allKeyed = keyed("one+two")
end, Missing) then
  allKeyed = "?"
end
---@type string
local noneKeyed
local t_12, e6 = temper.catch(function()
  noneKeyed = keyed("one+six+ten")
end, Missing)
if not t_12 then
  noneKeyed = "missing " .. e6.key
end
local plain = Regex(CodePoints("o")):replace("two", function(m) return "0" end)
temper.log(allKeyed .. " " .. noneKeyed .. " " .. plain .. " " .. Regex(CodePoints("w")):replace("two", bracketed))

return {}
