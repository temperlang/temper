local temper = require("temper-core")
local int64_2 = temper.int64_constructor(2)
local module = {}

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

---@generic U: flat-options.Named
---@param u U
---@return string
local function notNull(u)
  return tostring(true) .. " " .. tostring(false)
end

---@generic U: flat-options.Named
---@param u U
---@param fallback U
---@return string
local function nameOr(u, fallback)
  return u.name
end

---@generic U: flat-options.Named
---@param u U
---@return string|temper.Null
local function nameOf(u)
  return u.name
end

---@generic U: flat-options.Named
---@param u U
---@param fallback string
---@return string
local function nameOrElse(u, fallback)
  local subject = u.name
  return temper.is_null(subject) and fallback or subject
end

---@generic U: flat-options.Named
---@param u U
---@return string
local function branched(u)
  local s = u.name
  s = s .. "."
  s = s .. "!"
  while true do
    return s .. "~"
  end
end

---@class flat-options.Keep
---@field u any
---@field has fun(self: flat-options.Keep): boolean
---@field or_ fun(self: flat-options.Keep, o: any): any

---@class flat-options.Keep.type: temper.Type
---@operator call: flat-options.Keep
local Keep = temper.type("flat-options.Keep")

---@param this flat-options.Keep
---@param u any
function Keep.constructor(this, u)
  this.u = u
end

---@param this flat-options.Keep
---@return boolean
function Keep.methods.has(this)
  return true
end

---@param this flat-options.Keep
---@param o any
---@return any
function Keep.methods.or_(this, o)
  return this.u
end

---@generic U
---@param u U
---@param o U
---@return string
local function checked(u, o)
  return tostring(true) .. " " .. tostring(false) .. " " .. tostring(false)
end

---@generic U: flat-options.Named
---@param u U
---@return string
local function heldName(u)
  local name = u.name
  local empty = temper.is_null(name) and temper.null or name == ""
  return tostring(not temper.is_null(name)) .. " " .. tostring(temper.is_null(empty) or (empty --[[@as boolean]])) .. " " .. u.name
end

---@generic U: flat-options.Named
---@param u U
---@param fallback string
---@return string
local function keptName(u, fallback)
  local declared = u.name
  ---@type string|temper.Null
  local changing = u.name
  if fallback == "x" then
    changing = temper.null
  end
  local first = temper.is_null(declared) and fallback or (declared --[[@as string]])
  local part = temper.is_null(changing) and fallback or changing
  return first .. " " .. (temper.is_null(part) and "null" or (part --[[@as string]]))
end

---@param s string
---@return string
local function guarded(s)
  if temper.is_null(s) then
    return "was null"
  else
    return s
  end
end

---@param i integer
---@param j integer
---@return integer
local function sumOr(i, j)
  if temper.is_null(i) then
    return j
  else
    return i
  end
end

---@return integer
local function counted()
  temper.log("counted")
  return 1
end

---@return boolean
local function isCounted()
  return not temper.is_null(counted())
end

---@return boolean
local function yes()
  temper.log("yes")
  return true
end

---@return boolean
local function no()
  temper.log("no")
  return false
end

---@return boolean
local function orCounted()
  if yes() then
    return true
  else
    return not temper.is_null(counted())
  end
end

---@return boolean
local function andCounted()
  if no() then
    return temper.is_null(counted())
  else
    return false
  end
end

---@param n integer
---@return integer
local function countedPast(n)
  local i = 0
  while not temper.is_null(counted()) do
    i = temper.int32_add(i, 1)
    if i > n then
      return temper.int32_mul(i, 2)
    end
  end
  temper.log("past")
  return -1
end

---@param s string
---@param si integer
---@return string
local function indexed(s, si)
  local sio = si
  return tostring(temper.is_null(si)) .. " " .. tostring(not temper.is_null(sio)) .. " " .. temper.string_countbetween(s, si, temper.string_end(s))
end

---@param n flat-options.Named
---@param i integer
---@param l integer
---@param f number
---@param b boolean
---@return string
local function reads(n, i, l, f, b)
  return tostring(temper.is_null(n.name)) .. " " .. tostring(false) .. " " .. tostring(true) .. " " .. tostring(false) .. " " .. tostring(not temper.is_null(i)) .. " " .. tostring(temper.is_null(l)) .. " " .. tostring(not temper.is_null(f)) .. " " .. tostring(temper.is_null(b))
end

---@param i integer
---@param f number
---@return integer
local function looped(i, f)
  local n = 0
  if temper.is_null(i) then
    n = 1
  else
    n = temper.int32_add(n, 2)
  end
  if temper.is_null(f) then
    n = 30
  end
  if temper.is_null(counted()) then
    n = 10
  end
  while temper.is_null(i) do
    n = temper.int32_add(n, 1)
  end
  while temper.is_null(counted()) do
    n = temper.int32_add(n, 1)
  end
  while not temper.is_null(i) and temper.is_null(i) do
    n = temper.int32_add(n, 1)
  end
  if temper.is_null(i) or temper.is_null(i) then
    n = 20
  end
  return n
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

---@generic A
---@generic B
---@param b B
---@return string
local function throughA(b)
  return (b --[[@as flat-options.Titled]]):title() .. " " .. (b --[[@as flat-options.Sized]]):size()
end

---@generic W: flat-options.Titled
---@generic V: flat-options.Sized
---@param v V|temper.Null
---@return string
local function after(v)
  if not temper.is_null(v) then
    return (v --[[@as any]]):size() .. " " .. (v --[[@as flat-options.Titled]]):title()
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

---@generic T
---@generic W
---@generic X
---@param t T
---@param w W
---@param x X
---@return T[]
local function chain(t, w, x)
  return { t, w, x --[[@as any]] }
end

---@generic X
---@generic W
---@generic T
---@param x X
---@param w W
---@param t T
---@return T[]
local function forward(x, w, t)
  return { t, w, x --[[@as any]] }
end

---@generic S
---@generic T
---@generic W
---@param s S
---@param t T
---@param w W
---@return integer
local function sides(s, t, w)
  local ss = { s, w }
  local ts = { t, w --[[@as any]] }
  return temper.int32_add(temper.list_length(ss), temper.list_length(ts))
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
---@param make fun(): temper.Generator
---@return temper.Generator
local function generated(make)
  return make()
end

---@return temper.Generator
local function maybeWords()
  local function fn()
    local words = { temper.null, "a" }
    do
      local i = 0
      while i < temper.list_length(words) do
        temper.yield(temper.list_get(words, i))
        i = temper.int32_add(i, 1)
      end
    end
  end
  return generated(temper.adapt_generator_fn(fn))
end

---@param r table
---@return string
local function stepped(r)
  if r[1] ~= nil then
    do
      local subject = (r --[[@as table]])[2]
      if temper.is_null(subject) then
        return "null"
      else
        return subject --[[@as string]]
      end
    end
  else
    return "done"
  end
end

---@generic U: flat-options.Named
---@param u U
---@param what string
---@return U
local function loud(u, what)
  temper.log(what)
  return u
end

---@generic U: flat-options.Named
---@param u U
---@return string
local function folded(u)
  loud(u, "subject")
  local a = true
  local b = u.name
  local subject2 = loud(u, "chain")
  local subject = subject2.name
  local c = temper.is_null(subject) and loud(u, "never").name or subject
  return tostring(a) .. " " .. b .. " " .. c
end

---@generic U: flat-options.Named
---@param u U
---@param b boolean
---@return string
local function shownLoud(u, b)
  local string_ = tostring(b) .. " "
  local subject2 = loud(u, "shown")
  local subject = subject2.name
  return string_ .. (temper.is_null(subject) and "none" or subject)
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

---@generic U
---@param x U
---@param y? U|temper.Null
---@return U
local function maybeWith(x, y)
  if y == nil then
    y = temper.null
  end
  if temper.is_null(y) then
    return x
  else
    return y --[[@as any]]
  end
end

---@generic U
---@param x U
---@param y? U|temper.Null
---@return U
local function ignoring(x, y)
  if y == nil then
    y = temper.null
  end
  return x
end

---@param n integer
---@return integer|temper.Null
local function maybeInt(n)
  if n > 0 then
    return n
  else
    return temper.null
  end
end

---@param i integer|temper.Null
---@param what string
---@return integer|temper.Null
local function logged(i, what)
  temper.log(what)
  return i
end

---@param n integer
---@return string
local function radixed(n)
  return temper.int32_tostring(5, maybeInt(n))
end

---@param n integer
---@return integer[]|temper.Null
local function maybeList(n)
  if n > 0 then
    return { 8 }
  else
    return temper.null
  end
end

---@param n integer
---@return string
local function added(n)
  local b = temper.listbuilder_constructor()
  temper.listbuilder_add(b, 1)
  temper.listbuilder_add(b, 2)
  temper.listbuilder_add(b, 9, maybeInt(n))
  local subject = logged(7, "value")
  temper.listbuilder_add(b, temper.is_null(subject) and 0 or (subject --[[@as integer]]), logged(temper.null, "at"))
  temper.listbuilder_splice(b, 1, 0, maybeList(n))
  return temper.listed_join(temper.listbuilder_tolist(b), ",", function(i) return tostring(i) end)
end

---@param at integer
---@param count integer
---@param adding integer
---@return string
local function spliced(at, count, adding)
  local b = temper.listbuilder_constructor()
  temper.listbuilder_add(b, 1)
  temper.listbuilder_add(b, 2)
  temper.listbuilder_add(b, 3)
  local removed = temper.listbuilder_splice(b, maybeInt(at), maybeInt(count), maybeList(adding))
  local joined = temper.listed_join(temper.listbuilder_tolist(b), ",", function(i) return tostring(i) end)
  return joined .. "/" .. temper.list_length(removed)
end

---@param s string
---@param n integer
---@return integer|temper.Null
local function maybeStart(s, n)
  if n > 0 then
    return temper.string_next(s, 1)
  else
    return temper.null
  end
end

---@param n integer
---@return number|temper.Null
local function maybeTolerance(n)
  if n > 0 then
    return 0.1
  else
    return temper.null
  end
end

---@param n integer
---@return string|temper.Null
local function maybeName(n)
  if n > 0 then
    return "flat"
  else
    return temper.null
  end
end

---@param n integer
---@return string
local function others(n)
  local name = maybeName(n)
  temper.log("named " .. (temper.is_null(name) and "none" or (name --[[@as string]])))
  local b = temper.listbuilder_constructor()
  temper.listbuilder_add(b, 1)
  temper.listbuilder_addall(b, { 5, 6 }, maybeInt(n))
  local big = temper.int32_toint64(255)
  local r64 = temper.int64_tostring(big, maybeInt(temper.int32_mul(n, 16)))
  ---@type integer
  local p32
  if not temper.pcall(function()
    p32 = temper.string_toint32("11", maybeInt(temper.int32_mul(n, 2)))
  end) then
    p32 = -1
  end
  ---@type integer
  local p64
  if not temper.pcall(function()
    p64 = temper.string_toint64("11", maybeInt(temper.int32_mul(n, 2)))
  end) then
    p64 = big
  end
  local s = "abab"
  local found = temper.string_indexof(s, "a", maybeStart(s, n))
  local at = found >= 1 and temper.string_countbetween(s, 1, found --[[@as integer]]) or -1
  local near = temper.float64_near(1.0, 1.05, maybeTolerance(n), maybeTolerance(temper.int32_sub(n, 1)))
  return temper.listed_join(temper.listbuilder_tolist(b), ",", function(i) return tostring(i) end) .. " " .. r64 .. " " .. p32 .. " " .. temper.int64_tostring(p64) .. " " .. at .. " " .. tostring(near)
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
function module.eitherInt(a, b)
  if temper.is_null(a) then
    return b
  else
    return a
  end
end

---@generic V
---@param m table<string, V|temper.Null>
---@param k string
---@param fallback V|temper.Null
---@return V|temper.Null
function module.lookup(m, k, fallback)
  return temper.mapped_getor(m, k, fallback)
end

---@alias flat-options.Pick<V> fun(a: V|temper.Null, b: V|temper.Null): V|temper.Null

---@generic V
---@param p flat-options.Pick<V>
---@param a V|temper.Null
---@param b V|temper.Null
---@return V|temper.Null
function module.picked(p, a, b)
  return p(a, b)
end

---@class flat-options.Holder
---@field get fun(self: flat-options.Holder): any

---@class flat-options.Holder.type: temper.Type
module.Holder = temper.type("flat-options.Holder")

---@class flat-options.C5: flat-options.Holder
---@field w any|temper.Null
---@field get fun(self: flat-options.C5): any|temper.Null

---@class flat-options.C5.type: temper.Type
---@operator call: flat-options.C5
module.C5 = temper.type("flat-options.C5", module.Holder)

---@param this flat-options.C5
---@param w any|temper.Null
function module.C5.constructor(this, w)
  this.w = w
end

---@param this flat-options.C5
---@return any|temper.Null
function module.C5.methods.get(this)
  return this.w
end

---@generic W: flat-options.Named
---@param h flat-options.Holder
---@return string
function module.nameHeld(h)
  do
    local subject2 = h:get()
    local subject = temper.is_null(subject2) and temper.null or (subject2 --[[@as any]]).name
    if temper.is_null(subject) then
      return "none"
    else
      return subject --[[@as string]]
    end
  end
end

---@class flat-options.Source
---@field get fun(self: flat-options.Source): any|temper.Null
---@field put fun(self: flat-options.Source, v: any|temper.Null): string

---@class flat-options.Source.type: temper.Type
module.Source = temper.type("flat-options.Source")

---@param this flat-options.Source
---@param v any|temper.Null
---@return string
function module.Source.methods.put(this, v)
  if not temper.is_null(v) then
    return (v --[[@as any]]).name
  else
    return "none"
  end
end

---@class flat-options.Fixed: flat-options.Source
---@field held flat-options.Named|temper.Null
---@field get fun(self: flat-options.Fixed): flat-options.Named|temper.Null

---@class flat-options.Fixed.type: temper.Type
---@operator call: flat-options.Fixed
module.Fixed = temper.type("flat-options.Fixed", module.Source)

---@param this flat-options.Fixed
---@param held flat-options.Named|temper.Null
function module.Fixed.constructor(this, held)
  this.held = held
end

---@param this flat-options.Fixed
---@return flat-options.Named|temper.Null
function module.Fixed.methods.get(this)
  return this.held
end

---@class flat-options.Passing: flat-options.Source
---@field held any|temper.Null
---@field get fun(self: flat-options.Passing): any|temper.Null

---@class flat-options.Passing.type: temper.Type
---@operator call: flat-options.Passing
module.Passing = temper.type("flat-options.Passing", module.Source)

---@param this flat-options.Passing
---@param held any|temper.Null
function module.Passing.constructor(this, held)
  this.held = held
end

---@param this flat-options.Passing
---@return any|temper.Null
function module.Passing.methods.get(this)
  return this.held
end

---@class flat-options.Picker
---@field pick fun(self: flat-options.Picker, a: any|temper.Null, b: any|temper.Null): any|temper.Null

---@class flat-options.Picker.type: temper.Type
---@operator call: flat-options.Picker
module.Picker = temper.type("flat-options.Picker")

---@param this flat-options.Picker
function module.Picker.constructor(this)
end

---@param this flat-options.Picker
---@param a any|temper.Null
---@param b any|temper.Null
---@return any|temper.Null
function module.Picker.methods.pick(this, a, b)
  if not temper.is_null(a) then
    return a
  else
    return b
  end
end

---@generic V: flat-options.Named
---@param s flat-options.Source
---@return string
function module.sourceName(s)
  do
    local subject2 = s:get()
    local subject = temper.is_null(subject2) and temper.null or (subject2 --[[@as any]]).name
    if temper.is_null(subject) then
      return "none"
    else
      return subject --[[@as string]]
    end
  end
end

---@generic U
---@generic W
---@param w W|temper.Null
---@return U|temper.Null
function module.upFormal(w)
  return w
end

---@generic V
---@generic W
---@param w W|temper.Null
---@return V|temper.Null
function module.upNullableFormal(w)
  return w
end

---@generic W: flat-options.Titled
---@generic U
---@param u U|temper.Null
---@return flat-options.Titled|temper.Null
function module.upTitled(u)
  return u
end

---@class flat-options.Slot
---@field value any

---@class flat-options.Slot.type: temper.Type
module.Slot = temper.type("flat-options.Slot")

---@class flat-options.IntSlot: flat-options.Slot
---@field v integer|temper.Null
---@field value integer|temper.Null

---@class flat-options.IntSlot.type: temper.Type
---@operator call: flat-options.IntSlot
module.IntSlot = temper.type("flat-options.IntSlot", module.Slot)

---@param this flat-options.IntSlot
---@param v integer|temper.Null
function module.IntSlot.constructor(this, v)
  this.v = v
end

---@param this flat-options.IntSlot
---@return integer|temper.Null
function module.IntSlot.get.value(this)
  return this.v
end

---@param this flat-options.IntSlot
---@param x integer|temper.Null
function module.IntSlot.set.value(this, x)
  this.v = x
end

---@param s flat-options.Slot
function module.setSeven(s)
  s.value = 7
end

---@generic U
---@param f fun(arg0: U): U|temper.Null
---@return fun(arg0: U): U|temper.Null
function module.same(f)
  return f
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
local string_ = notNull(Named("n")) .. " " .. nameOr(Named("o"), Named("p")) .. " "
local subject5 = nameOf(Named("q"))
temper.log(string_ .. (temper.is_null(subject5) and "none" or (subject5 --[[@as string]])) .. " " .. nameOrElse(Named("r"), "s"))
temper.log(branched(Named("b")))
temper.log(tostring(Keep(1):has()) .. " " .. Keep(1):or_(2) .. " " .. checked(1, 2) .. " " .. checked(true, false) .. " " .. checked(1.5, 2.5))
temper.log(heldName(Named("t")) .. " " .. keptName(Named("v"), "v") .. " " .. keptName(Named("w"), "x"))
temper.log(guarded("g") .. " " .. sumOr(1, 2) .. " " .. tostring(isCounted()) .. " " .. tostring(orCounted()) .. " " .. tostring(andCounted()) .. " " .. countedPast(1))
temper.log(indexed("ab", 1) .. " " .. reads(Named("r"), 1, int64_2, 2.5, true) .. " " .. looped(1, 1.5))
local part3 = eitherOr(temper.null, "b")
local part4 = eitherOr("a", "b")
local subject6 = eitherOr(temper.null, temper.null)
temper.log((temper.is_null(part3) and "null" or (part3 --[[@as string]])) .. " " .. (temper.is_null(part4) and "null" or (part4 --[[@as string]])) .. " " .. (temper.is_null(subject6) and -1 or (subject6 --[[@as integer]])))
temper.log(tostring(isNull(temper.null)) .. " " .. tostring(isNull("a")) .. " " .. tostring(isNull("a")))
temper.log(tostring(isNull(temper.null)) .. " " .. tostring(isNull(1)) .. " " .. tostring(isNull(1)))
temper.log(tostring(isNull(temper.null)) .. " " .. tostring(isNull(Named("n"))))
local subject7 = orElse(temper.null, "y")
local part5 = orElse("x", "y")
local subject8 = orElse(temper.null, 2)
temper.log((temper.is_null(subject7) and "null" or (subject7 --[[@as string]])) .. " " .. (temper.is_null(part5) and "null" or (part5 --[[@as string]])) .. " " .. (temper.is_null(subject8) and -1 or (subject8 --[[@as integer]])))
temper.log("firstNonNull: " .. firstNonNull({ temper.null, temper.null, "foo", "bar" }))
local maybeInts = { temper.null, 4 }
temper.log(temper.int32_add(firstNonNull(maybeInts), 1) .. " " .. firstNonNull({ Named("m") }).name)
temper.log(describe(Crate()) .. " " .. describe(temper.null) .. " " .. describeBoth(Crate()))
temper.log(throughA(Crate()) .. " " .. after(Crate()) .. " " .. after(temper.null))
temper.log(label(Tin()) .. " " .. labelVia(Tin()) .. " " .. maybeLabel(temper.null) .. " " .. maybeLabel(Tin()))
local noInt = temper.null
local chained = chain(noInt, 1, 2)
local forwards = forward(3, 4, noInt)
local written = sides(noInt, noInt, 5)
local inferred = sides(noInt, noInt, 6)
local nulled = sides(temper.null, noInt, 7)
local value = temper.list_length(chained) .. " "
local subject9 = temper.list_get(chained, 0)
local subject10 = temper.list_get(forwards, 2)
temper.log(value .. (temper.is_null(subject9) and -1 or (subject9 --[[@as integer]])) .. " " .. (temper.is_null(subject10) and -1 or (subject10 --[[@as integer]])) .. " " .. written .. " " .. inferred .. " " .. nulled)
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
local steps = maybeWords()
local step1 = stepped({ temper.generator_next(steps) })
local step2 = stepped({ temper.generator_next(steps) })
local step3 = stepped({ temper.generator_next(steps) })
temper.log(step1 .. " " .. step2 .. " " .. step3)
temper.log(folded(Named("n")))
temper.log(shownLoud(Named("s"), true))
local maybes = listOf2(temper.null, "a")
local string_2 = temper.list_length(maybes) .. " "
local subject11 = lastOf(maybes)
local subject12 = lastOf(listOf2(1, temper.null))
temper.log(string_2 .. (temper.is_null(subject11) and "null" or (subject11 --[[@as string]])) .. " " .. (temper.is_null(subject12) and -1 or (subject12 --[[@as integer]])) .. " " .. lastOf(listOf2(2, 3)))
local empties = listOf2(temper.empty(), temper.empty())
local maybeEmpty = eitherOr(temper.null, temper.empty())
temper.log(temper.list_length(empties) .. " " .. tostring(not temper.is_null(maybeEmpty)) .. " " .. tostring(temper.is_null(firstOrNull({}))) .. " " .. tostring(isNull(temper.empty())))
local firsts = listOf2(firstOrNull({ "p" }), firstOrNull({}))
local string_3 = temper.list_length(firsts) .. " "
local subject13 = relay(temper.list_get(firsts, 0))
local subject14 = relay(temper.list_get(firsts, 1))
temper.log(string_3 .. (temper.is_null(subject13) and "null" or (subject13 --[[@as string]])) .. " " .. (temper.is_null(subject14) and "null" or (subject14 --[[@as string]])) .. " " .. tostring(temper.is_null(temper.list_get(firsts, 1))))
local subject15 = eitherOr(firstOrNull({}), firstOrNull({ "q" }))
temper.log(temper.is_null(subject15) and "null" or (subject15 --[[@as string]]))
local boxed = Box(temper.null)
local innerBox = Box(firstOrNull({ "r" }))
local boxedBox = Box(innerBox)
local subject16 = boxed:get()
local subject17 = boxedBox:get():get()
temper.log((temper.is_null(subject16) and "null" or (subject16 --[[@as string]])) .. " " .. (temper.is_null(subject17) and "null" or (subject17 --[[@as string]])))
local noString = temper.null
local subject18 = withDefault("a", noString)
local subject19 = withDefault("a", "b")
local subject20 = withDefault("a")
temper.log((temper.is_null(subject18) and "null" or (subject18 --[[@as string]])) .. " " .. (temper.is_null(subject19) and "null" or (subject19 --[[@as string]])) .. " " .. (temper.is_null(subject20) and "null" or (subject20 --[[@as string]])))
local subject21 = withDefault(1, temper.null)
local subject22 = withDefault("c")
temper.log((temper.is_null(subject21) and -1 or (subject21 --[[@as integer]])) .. " " .. (temper.is_null(subject22) and "null" or (subject22 --[[@as string]])))
local dd = pairWith("d")
local de = pairWith("d", "e")
local df = pairWith("f", temper.null)
local dg = pairWith("f", noString)
local string_4 = temper.list_get(dd, 0) .. temper.list_get(dd, 1) .. " " .. temper.list_get(de, 0) .. temper.list_get(de, 1) .. " " .. temper.list_get(df, 0) .. temper.list_get(df, 1) .. " " .. temper.list_get(dg, 0) .. temper.list_get(dg, 1) .. " "
local subject23 = withDefault("v", noString)
temper.log(string_4 .. (temper.is_null(subject23) and "null" or (subject23 --[[@as string]])))
temper.log(maybeWith("g") .. " " .. maybeWith("g", "h") .. " " .. maybeWith(1, temper.null) .. " " .. ignoring("i") .. " " .. ignoring(2, 3))
local string_5 = radixed(0) .. " " .. radixed(2) .. " "
local subject24 = logged(5, "receiver")
temper.log(string_5 .. temper.int32_tostring(temper.is_null(subject24) and 0 or (subject24 --[[@as integer]]), logged(temper.null, "radix")))
temper.log(added(0) .. " " .. added(1))
temper.log(spliced(1, -1, 1) .. " " .. spliced(-1, 1, 1) .. " " .. spliced(1, 1, -1) .. " " .. spliced(2, 0, 1))
temper.log(others(0) .. " " .. others(1))
module.cells = { Cell(temper.null), Cell(1) }
temper.list_get(module.cells, 0).held = temper.null
module.old = temper.list_get(module.cells, 1):swap(temper.null)
module.heldNow = temper.listed_map(module.cells, function(c) return c.held end)
local string_6 = (temper.is_null(module.old) and -1 or (module.old --[[@as integer]])) .. " "
local subject25 = temper.list_get(module.cells, 1).held
local subject26 = module.eitherInt(temper.null, 3)
local subject27 = lastOf(listOf2(2, temper.null))
temper.log(string_6 .. (temper.is_null(subject25) and -1 or (subject25 --[[@as integer]])) .. " " .. temper.list_length(module.heldNow) .. " " .. (temper.is_null(subject26) and -1 or (subject26 --[[@as integer]])) .. " " .. (temper.is_null(subject27) and -1 or (subject27 --[[@as integer]])))
module.byKey = temper.map_constructor({ temper.pair_constructor("a", temper.null), temper.pair_constructor("b", "x") })
module.fromA = module.lookup(module.byKey, "a", "f")
module.fromB = module.lookup(module.byKey, "b", temper.null)
module.fromC = module.lookup(module.byKey, "c", "f")

---@param a string|temper.Null
---@param b string|temper.Null
---@return string|temper.Null
local function fn5(a, b)
  if temper.is_null(a) then
    return b
  else
    return a
  end
end

module.firstOf = fn5
module.picked1 = module.picked(module.firstOf, temper.null, "y")
module.picked2 = module.picked(module.firstOf, "z", temper.null)
module.picked3 = module.picked(module.firstOf, temper.null, temper.null)
local part6 = module.fromA
local part7 = module.fromB
local part8 = module.fromC
local part9 = module.picked1
local part10 = module.picked2
local part11 = module.picked3
temper.log((temper.is_null(part6) and "null" or (part6 --[[@as string]])) .. " " .. (temper.is_null(part7) and "null" or (part7 --[[@as string]])) .. " " .. (temper.is_null(part8) and "null" or (part8 --[[@as string]])) .. " " .. (temper.is_null(part9) and "null" or (part9 --[[@as string]])) .. " " .. (temper.is_null(part10) and "null" or (part10 --[[@as string]])) .. " " .. (temper.is_null(part11) and "null" or (part11 --[[@as string]])))
temper.log(module.nameHeld(module.C5(temper.null)) .. " " .. module.nameHeld(module.C5(Named("w"))) .. " " .. module.nameHeld(module.C5(Named("v"))))
module.fixedNone = module.Fixed(temper.null)
module.fixedA = module.Fixed(Named("a"))
temper.log(module.sourceName(module.fixedNone) .. " " .. module.sourceName(module.fixedA) .. " " .. module.fixedNone:put(temper.null) .. " " .. module.fixedA:put(Named("b")))
module.picker = module.Picker()
local string_7 = module.sourceName(module.Passing(temper.null)) .. " " .. module.sourceName(module.Passing(Named("c"))) .. " "
local subject28 = module.picker:pick(temper.null, 1)
local part12 = module.picker:pick("d", "e")
temper.log(string_7 .. (temper.is_null(subject28) and -1 or (subject28 --[[@as integer]])) .. " " .. (temper.is_null(part12) and "null" or (part12 --[[@as string]])))
module.noTitled = module.upTitled(temper.null)
module.titled = module.upTitled(Crate())
local subject29 = module.upFormal(temper.null)
local subject30 = module.upFormal(2)
local subject31 = module.upNullableFormal(temper.null)
local subject32 = module.upNullableFormal(3)
local subject33 = temper.is_null(module.titled) and temper.null or (module.titled --[[@as flat-options.Titled]]):title()
temper.log((temper.is_null(subject29) and -1 or (subject29 --[[@as integer]])) .. " " .. (temper.is_null(subject30) and -1 or (subject30 --[[@as integer]])) .. " " .. (temper.is_null(subject31) and -1 or (subject31 --[[@as integer]])) .. " " .. (temper.is_null(subject32) and -1 or (subject32 --[[@as integer]])) .. " " .. tostring(temper.is_null(module.noTitled)) .. " " .. (temper.is_null(subject33) and "-" or (subject33 --[[@as string]])))
module.slot = module.IntSlot(1)
module.nextInt = temper.is_null(module.slot.value) and 1 or temper.null
module.slot.value = module.nextInt
local subject34 = module.slot.value
module.slotted = temper.is_null(subject34) and -1 or (subject34 --[[@as integer]])
module.setSeven(module.slot)

---@param s string
---@return string|temper.Null
local function fn6(s)
  if s == "" then
    return temper.null
  else
    return s .. "!"
  end
end

module.shout = fn6
do
  local i = 0
  while i < 200000 do
    module.shout = module.same(module.shout)
    i = temper.int32_add(i, 1)
  end
end
local string_8 = module.slotted .. " "
local subject35 = module.slot.value
local subject36 = module.shout("a")
local subject37 = module.shout("")
temper.log(string_8 .. (temper.is_null(subject35) and -1 or (subject35 --[[@as integer]])) .. " " .. (temper.is_null(subject36) and "null" or (subject36 --[[@as string]])) .. " " .. (temper.is_null(subject37) and "null" or (subject37 --[[@as string]])))
module.nothing = { temper.null }
temper.log("before")
temper.log(firstNonNull(module.nothing))
temper.log("after")

return {
  Named = Named,
  Keep = Keep,
  Titled = Titled,
  Sized = Sized,
  Crate = Crate,
  Labeled = Labeled,
  Tin = Tin,
  Box = Box,
  Source = module.Source,
  Fixed = module.Fixed,
  Passing = module.Passing,
}
