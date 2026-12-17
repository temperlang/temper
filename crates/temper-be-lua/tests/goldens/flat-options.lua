local temper = require("temper-core")

---Gives a class's instances a `__tostring` that calls their `toString`.
---@param class temper.Type
local function with_tostring(class)
  local construct = class.constructor
  ---@type table?
  local meta = nil
  class.constructor = function(this, ...)
    if meta == nil then
      meta = {}
      for k, v in _G.pairs(_G.getmetatable(this)) do
        meta[k] = v
      end
      meta.__tostring = function(self)
        return self:toString()
      end
    end
    _G.setmetatable(this, meta)
    construct(this, ...)
  end
end

---@class flat-options.Named
---@field name string

---@class flat-options.Named.type: temper.Type
---@operator call: flat-options.Named
local Named = temper.type("flat-options.Named")

---@param this flat-options.Named
---@param name string
function Named.constructor(this, name)
  this.name = name
end

---@generic U
---@param ls U[]
---@return U|temper.Null
local function firstOrNull(ls)
  if temper.listed_isempty(ls) then
    return temper.null
  else
    return temper.list_get(ls, 0)
  end
end

---@generic V
---@param a V|temper.Null
---@param b V|temper.Null
---@return V|temper.Null
local function eitherOr(a, b)
  if not temper.is_null(a) then
    return a
  else
    return b
  end
end

---@generic V
---@param x V|temper.Null
---@return boolean
local function isNull(x)
  return temper.is_null(x)
end

---@generic V
---@param x V|temper.Null
---@param y V|temper.Null
---@return V|temper.Null
local function orElse(x, y)
  if temper.is_null(x) then
    return y
  else
    return x
  end
end

---@generic U
---@generic T
---@param ls (T|temper.Null)[]
---@return U
local function firstNonNull(ls)
  do
    local length = temper.list_length(ls)
    local i = 0
    while i < length do
      local el = temper.list_get(ls, i)
      i = temper.int32_add(i, 1)
      if not temper.is_null(el) then
        return el --[[@as any]]
      end
    end
  end
  error("panic")
end

---@class flat-options.Titled
---@field title fun(self: flat-options.Titled): string

---@class flat-options.Titled.type: temper.Type
local Titled = temper.type("flat-options.Titled")

---@class flat-options.Sized
---@field size fun(self: flat-options.Sized): integer

---@class flat-options.Sized.type: temper.Type
local Sized = temper.type("flat-options.Sized")

---@class flat-options.Crate: flat-options.Titled, flat-options.Sized
---@field title fun(self: flat-options.Crate): string
---@field size fun(self: flat-options.Crate): integer

---@class flat-options.Crate.type: temper.Type
---@operator call: flat-options.Crate
local Crate = temper.type("flat-options.Crate", Titled, Sized)

---@param this flat-options.Crate
function Crate.constructor(this)
end

---@param this flat-options.Crate
---@return string
function Crate.methods.title(this)
  return "crate"
end

---@param this flat-options.Crate
---@return integer
function Crate.methods.size(this)
  return 3
end

---@generic V
---@param v V|temper.Null
---@return string
local function describe(v)
  if not temper.is_null(v) then
    return (v --[[@as any]]):title() .. ": " .. (v --[[@as flat-options.Sized]]):size()
  else
    return "none"
  end
end

---@generic W: flat-options.Titled
---@generic V: flat-options.Sized
---@param v V|temper.Null
---@return string
local function describeBoth(v)
  if not temper.is_null(v) then
    return (v --[[@as flat-options.Titled]]):title() .. " " .. (v --[[@as flat-options.Sized]]):size()
  else
    return "none"
  end
end

---@class flat-options.Labeled
---@field toString fun(self: flat-options.Labeled): string

---@class flat-options.Labeled.type: temper.Type
local Labeled = temper.type("flat-options.Labeled")

---@class flat-options.Tin: flat-options.Sized, flat-options.Labeled
---@field size fun(self: flat-options.Tin): integer
---@field toString fun(self: flat-options.Tin): string
---@field eq fun(self: flat-options.Tin, other: flat-options.Tin): boolean

---@class flat-options.Tin.type: temper.Type
---@operator call: flat-options.Tin
local Tin = temper.type("flat-options.Tin", Sized, Labeled)

---@param this flat-options.Tin
function Tin.constructor(this)
end

---@param this flat-options.Tin
---@return integer
function Tin.methods.size(this)
  return 1
end

---@param this flat-options.Tin
---@return string
function Tin.methods.toString(this)
  return "tin"
end

---@param this flat-options.Tin
---@param other flat-options.Tin
---@return boolean
function Tin.methods.eq(this, other)
  return this:size() == other:size()
end

with_tostring(Tin)

---@generic U
---@param u U
---@return string
local function label(u)
  return (u --[[@as flat-options.Labeled]]):toString()
end

---@generic U
---@generic W
---@param w W
---@return string
local function labelVia(w)
  return (w --[[@as flat-options.Labeled]]):toString()
end

---@generic V
---@param v V|temper.Null
---@return string
local function maybeLabel(v)
  return temper.is_null(v) and "null" or (v --[[@as flat-options.Labeled]]):toString()
end

---@generic U: flat-options.Tin
---@param tin flat-options.Tin
---@param u U
---@return boolean
local function sameTin(tin, u)
  return tin:eq(u)
end

---@param w string|temper.Null
---@return string
local function orNull(w)
  if temper.is_null(w) then
    return "null"
  else
    return w --[[@as string]]
  end
end

---@generic T
---@param a T
---@param b T
---@return T[]
local function listOf2(a, b)
  return { a, b }
end

---@generic T
---@param ls T[]
---@return T
local function lastOf(ls)
  local last = temper.list_get(ls, temper.int32_sub(temper.list_length(ls), 1))
  return last
end

---@class flat-options.Box
---@field item any
---@field get fun(self: flat-options.Box): any

---@class flat-options.Box.type: temper.Type
---@operator call: flat-options.Box
local Box = temper.type("flat-options.Box")

---@param this flat-options.Box
---@param item any
function Box.constructor(this, item)
  this.item = item
end

---@param this flat-options.Box
---@return any
function Box.methods.get(this)
  return this.item
end

---@generic T
---@param t T
---@return T
local function identity(t)
  return t
end

---@generic T
---@param t T
---@return T
local function relay(t)
  return identity(identity(t))
end

---@generic V
---@param x V|temper.Null
---@param y? V|temper.Null
---@return V|temper.Null
local function withDefault(x, y)
  if temper.is_null(y) then
    y = x
  end
  return y
end

---@generic U
---@param x U
---@param y? U|temper.Null
---@return U[]
local function pairWith(x, y)
  if temper.is_null(y) then
    y = x
  end
  ---@cast y -temper.Null
  return { x, y }
end

---@class flat-options.Cell
---@field held any|temper.Null
---@field swap fun(self: flat-options.Cell, v: any|temper.Null): any|temper.Null

---@class flat-options.Cell.type: temper.Type
---@operator call: flat-options.Cell
local Cell = temper.type("flat-options.Cell")

---@param this flat-options.Cell
---@param held any|temper.Null
function Cell.constructor(this, held)
  this.held = held
end

---@param this flat-options.Cell
---@param v any|temper.Null
---@return any|temper.Null
function Cell.methods.swap(this, v)
  local old = this.held
  this.held = v
  return old
end

---@param a integer|temper.Null
---@param b integer|temper.Null
---@return integer|temper.Null
local function eitherInt(a, b)
  if temper.is_null(a) then
    return b
  else
    return a
  end
end

local part = firstOrNull({})
local part2 = firstOrNull({ "foo" })
temper.log((temper.is_null(part) and "null" or (part --[[@as string]])) .. " " .. (temper.is_null(part2) and "null" or (part2 --[[@as string]])))
local noNameds = {}
local oneNamed = firstOrNull({ Named("n") })
local subject2 = firstOrNull(noNameds)
local subject = temper.is_null(subject2) and temper.null or (subject2 --[[@as flat-options.Named]]).name
local subject3 = temper.is_null(oneNamed) and temper.null or (oneNamed --[[@as flat-options.Named]]).name
local subject4 = firstOrNull({ 3 })
temper.log((temper.is_null(subject) and "none" or (subject --[[@as string]])) .. " " .. (temper.is_null(subject3) and "none" or (subject3 --[[@as string]])) .. " " .. (temper.is_null(subject4) and -1 or (subject4 --[[@as integer]])))
local part3 = eitherOr(temper.null, "b")
local part4 = eitherOr("a", "b")
local subject5 = eitherOr(temper.null, temper.null)
temper.log((temper.is_null(part3) and "null" or (part3 --[[@as string]])) .. " " .. (temper.is_null(part4) and "null" or (part4 --[[@as string]])) .. " " .. (temper.is_null(subject5) and -1 or (subject5 --[[@as integer]])))
temper.log(tostring(isNull(temper.null)) .. " " .. tostring(isNull("a")) .. " " .. tostring(isNull("a")))
temper.log(tostring(isNull(temper.null)) .. " " .. tostring(isNull(1)) .. " " .. tostring(isNull(1)))
temper.log(tostring(isNull(temper.null)) .. " " .. tostring(isNull(Named("n"))))
local subject6 = orElse(temper.null, "y")
local part5 = orElse("x", "y")
local subject7 = orElse(temper.null, 2)
temper.log((temper.is_null(subject6) and "null" or (subject6 --[[@as string]])) .. " " .. (temper.is_null(part5) and "null" or (part5 --[[@as string]])) .. " " .. (temper.is_null(subject7) and -1 or (subject7 --[[@as integer]])))
temper.log("firstNonNull: " .. firstNonNull({ temper.null, temper.null, "foo", "bar" }))
local maybeInts = { temper.null, 4 }
temper.log(temper.int32_add(firstNonNull(maybeInts), 1) .. " " .. firstNonNull({ Named("m") }).name)
temper.log(describe(Crate()) .. " " .. describe(temper.null) .. " " .. describeBoth(Crate()))
temper.log(label(Tin()) .. " " .. labelVia(Tin()) .. " " .. maybeLabel(temper.null) .. " " .. maybeLabel(Tin()) .. " " .. tostring(sameTin(Tin(), Tin())))
local words = { "a", temper.null, "c" }

---@param w string|temper.Null
---@return string|temper.Null
local function fn(w)
  if temper.is_null(w) then
    return temper.null
  else
    return (w --[[@as string]]) .. "!"
  end
end

local marked = temper.listed_map(words, fn)
local shown = temper.listed_join(marked, ",", orNull)
local noWord = temper.null

---@param acc string|temper.Null
---@param w string|temper.Null
---@return string|temper.Null
local function fn2(acc, w)
  if temper.is_null(w) then
    return acc
  else
    return w
  end
end

local lastWord = temper.listed_reducefrom(words, noWord, fn2)
local present = temper.listed_filter(words, function(w) return not temper.is_null(w) end)
temper.log(shown .. " " .. (temper.is_null(lastWord) and "null" or (lastWord --[[@as string]])) .. " " .. temper.list_length(present) .. " " .. firstNonNull(marked))
local maybes = listOf2(temper.null, "a")
local string_ = temper.list_length(maybes) .. " "
local subject8 = lastOf(maybes)
local subject9 = lastOf(listOf2(1, temper.null))
temper.log(string_ .. (temper.is_null(subject8) and "null" or (subject8 --[[@as string]])) .. " " .. (temper.is_null(subject9) and -1 or (subject9 --[[@as integer]])) .. " " .. lastOf(listOf2(2, 3)))
local empties = listOf2(temper.empty(), temper.empty())
local maybeEmpty = eitherOr(temper.null, temper.empty())
temper.log(temper.list_length(empties) .. " " .. tostring(not temper.is_null(maybeEmpty)) .. " " .. tostring(temper.is_null(firstOrNull({}))) .. " " .. tostring(isNull(temper.empty())))
local firsts = listOf2(firstOrNull({ "p" }), firstOrNull({}))
local value = temper.list_length(firsts) .. " "
local subject10 = relay(temper.list_get(firsts, 0))
local subject11 = relay(temper.list_get(firsts, 1))
temper.log(value .. (temper.is_null(subject10) and "null" or (subject10 --[[@as string]])) .. " " .. (temper.is_null(subject11) and "null" or (subject11 --[[@as string]])) .. " " .. tostring(temper.is_null(temper.list_get(firsts, 1))))
local subject12 = eitherOr(firstOrNull({}), firstOrNull({ "q" }))
temper.log(temper.is_null(subject12) and "null" or (subject12 --[[@as string]]))
local boxed = Box(temper.null)
local innerBox = Box(firstOrNull({ "r" }))
local boxedBox = Box(innerBox)
local subject13 = boxed:get()
local subject14 = boxedBox:get():get()
temper.log((temper.is_null(subject13) and "null" or (subject13 --[[@as string]])) .. " " .. (temper.is_null(subject14) and "null" or (subject14 --[[@as string]])))
local noString = temper.null
local subject15 = withDefault("a", noString)
local subject16 = withDefault("a", "b")
local subject17 = withDefault("a")
temper.log((temper.is_null(subject15) and "null" or (subject15 --[[@as string]])) .. " " .. (temper.is_null(subject16) and "null" or (subject16 --[[@as string]])) .. " " .. (temper.is_null(subject17) and "null" or (subject17 --[[@as string]])))
local subject18 = withDefault(1, temper.null)
local subject19 = withDefault("c")
temper.log((temper.is_null(subject18) and -1 or (subject18 --[[@as integer]])) .. " " .. (temper.is_null(subject19) and "null" or (subject19 --[[@as string]])))
local dd = pairWith("d")
local de = pairWith("d", "e")
temper.log(temper.list_get(dd, 0) .. temper.list_get(dd, 1) .. " " .. temper.list_get(de, 0) .. temper.list_get(de, 1))
local cells = { Cell(0), Cell(1) }
temper.list_get(cells, 0).held = temper.null
local old = temper.list_get(cells, 1):swap(temper.null)
local heldNow = temper.listed_map(cells, function(c) return c.held end)
local string_2 = (temper.is_null(old) and -1 or (old --[[@as integer]])) .. " "
local subject20 = temper.list_get(cells, 1).held
local subject21 = eitherInt(temper.null, 3)
local subject22 = lastOf(listOf2(2, temper.null))
temper.log(string_2 .. (temper.is_null(subject20) and -1 or (subject20 --[[@as integer]])) .. " " .. temper.list_length(heldNow) .. " " .. (temper.is_null(subject21) and -1 or (subject21 --[[@as integer]])) .. " " .. (temper.is_null(subject22) and -1 or (subject22 --[[@as integer]])))
local nothing = { temper.null }
temper.log("before")
temper.log(firstNonNull(nothing))
temper.log("after")

return {
  Named = Named,
  Titled = Titled,
  Sized = Sized,
  Crate = Crate,
  Labeled = Labeled,
  Tin = Tin,
  Box = Box,
}
