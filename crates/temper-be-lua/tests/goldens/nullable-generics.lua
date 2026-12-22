local temper = require("temper-core")
local module = {}

---@generic T
---@param ls T[]
---@return T|temper.Null
local function firstOrNull(ls)
  if temper.listed_isempty(ls) then
    return temper.null
  else
    return temper.list_get(ls, 0)
  end
end

---@class nullable-generics.Slot
---@field value any
---@field kept fun(self: nullable-generics.Slot, keep: boolean): any|temper.Null

---@class nullable-generics.Slot.type: temper.Type
---@operator call: nullable-generics.Slot
local Slot = temper.type("nullable-generics.Slot")

---@param this nullable-generics.Slot
---@param value any
function Slot.constructor(this, value)
  this.value = value
end

---@param this nullable-generics.Slot
---@param keep boolean
---@return any|temper.Null
function Slot.methods.kept(this, keep)
  if keep then
    return this.value
  else
    return temper.null
  end
end

---@class nullable-generics.Named
---@field name string

---@class nullable-generics.Named.type: temper.Type
---@operator call: nullable-generics.Named
local Named = temper.type("nullable-generics.Named")

---@param this nullable-generics.Named
---@param name string
function Named.constructor(this, name)
  this.name = name
end

---@generic T
---@param x T
---@param y? T|temper.Null
---@return T
local function withDefault(x, y)
  if temper.is_null(y) then
    y = x
  end
  ---@cast y -temper.Null
  return y
end

---@generic A
---@generic B: nullable-generics.Named
---@param a A
---@return { key: A, value: B|temper.Null }
local function halfNamed(a)
  return temper.pair_constructor(a, temper.null)
end

---@generic T
---@param x T|temper.Null
---@return T
local function known(x)
  return temper.cast_to_not_null(x)
end

---@param n integer
---@return integer|temper.Null
local function positive(n)
  if n > 0 then
    return n
  else
    return temper.null
  end
end

---@generic T
---@param x T
---@param ls (T|temper.Null)[]
---@return T
local function pick(x, ls)
  do
    local subject = temper.list_get(ls, 0)
    if temper.is_null(subject) then
      return x
    else
      return subject --[[@as any]]
    end
  end
end

---@generic T
---@param x T
---@param f fun(arg0: T): T|temper.Null
---@return T
local function tryMap(x, f)
  do
    local subject = f(x)
    if temper.is_null(subject) then
      return x
    else
      return subject --[[@as any]]
    end
  end
end

---@class nullable-generics.Box
---@field item any
---@field all fun(self: nullable-generics.Box): (any|temper.Null)[]

---@class nullable-generics.Box.type: temper.Type
---@operator call: nullable-generics.Box
local Box = temper.type("nullable-generics.Box")

---@param this nullable-generics.Box
---@param item any
function Box.constructor(this, item)
  this.item = item
end

---@param this nullable-generics.Box
---@return (any|temper.Null)[]
function Box.methods.all(this)
  return { this.item, temper.null }
end

---@generic TA
---@generic TB
---@param a TA
---@param b TB
---@return { key: TA, value: TB|temper.Null }
local function pairUp(a, b)
  return temper.pair_constructor(a, b)
end

---@generic T
---@param ls (T|temper.Null)[]
---@return T[]
local function compact(ls)
  local b = temper.listbuilder_constructor()
  do
    local length = temper.list_length(ls)
    local i = 0
    while i < length do
      local x = temper.list_get(ls, i)
      i = temper.int32_add(i, 1)
      if not temper.is_null(x) then
        temper.listbuilder_add(b, x --[[@as any]])
      end
    end
  end
  return temper.listbuilder_tolist(b)
end

---@param b (integer|temper.Null)[]
local function fill(b)
  temper.listbuilder_add(b, temper.null)
  temper.listbuilder_add(b, 7)
end

---@param m table<string, integer|temper.Null>
---@return integer
local function total(m)
  local n = 0
  ---@param k string
  ---@param v integer|temper.Null
  local function fn(k, v)
    if not temper.is_null(v) then
      n = temper.int32_add(n, v --[[@as integer]])
    end
  end
  temper.mapped_foreach(m, fn)
  return n
end

---@generic W
---@param b nullable-generics.Box
---@return integer
local function size(b)
  return temper.list_length(b:all())
end

---@generic W
---@param w W
---@return W
local function relay(w)
  return pick(w, { temper.null })
end

---@param i integer
---@return integer|temper.Null
local function halve(i)
  if temper.int32_mod(i, 2) == 0 then
    return temper.int32_div(i, 2)
  else
    return temper.null
  end
end

---@param s string
---@return string|temper.Null
local function dropS(s)
  if s == "s" then
    return temper.null
  else
    return s
  end
end

---@class nullable-generics.Holder
---@field get fun(self: nullable-generics.Holder): any
---@field name fun(self: nullable-generics.Holder): string

---@class nullable-generics.Holder.type: temper.Type
local Holder = temper.type("nullable-generics.Holder")

---@param this nullable-generics.Holder
---@return string
function Holder.methods.name(this)
  return "h"
end

---@class nullable-generics.Mid: nullable-generics.Holder

---@class nullable-generics.Mid.type: temper.Type
local Mid = temper.type("nullable-generics.Mid", Holder)

---@class nullable-generics.Valued
---@field value any

---@class nullable-generics.Valued.type: temper.Type
local Valued = temper.type("nullable-generics.Valued")

---@class nullable-generics.Sink
---@field put fun(self: nullable-generics.Sink, x: any)

---@class nullable-generics.Sink.type: temper.Type
local Sink = temper.type("nullable-generics.Sink")

---@class nullable-generics.Held: nullable-generics.Holder
---@field item any
---@field get fun(self: nullable-generics.Held): any|temper.Null

---@class nullable-generics.Held.type: temper.Type
---@operator call: nullable-generics.Held
local Held = temper.type("nullable-generics.Held", Holder)

---@param this nullable-generics.Held
---@param item any
function Held.constructor(this, item)
  this.item = item
end

---@param this nullable-generics.Held
---@return any|temper.Null
function Held.methods.get(this)
  return this.item
end

---@class nullable-generics.Deep: nullable-generics.Mid
---@field item any
---@field get fun(self: nullable-generics.Deep): any|temper.Null

---@class nullable-generics.Deep.type: temper.Type
---@operator call: nullable-generics.Deep
local Deep = temper.type("nullable-generics.Deep", Mid)

---@param this nullable-generics.Deep
---@param item any
function Deep.constructor(this, item)
  this.item = item
end

---@param this nullable-generics.Deep
---@return any|temper.Null
function Deep.methods.get(this)
  return this.item
end

---@class nullable-generics.IntBox: nullable-generics.Holder
---@field item integer
---@field get fun(self: nullable-generics.IntBox): integer|temper.Null

---@class nullable-generics.IntBox.type: temper.Type
---@operator call: nullable-generics.IntBox
local IntBox = temper.type("nullable-generics.IntBox", Holder)

---@param this nullable-generics.IntBox
---@param item integer
function IntBox.constructor(this, item)
  this.item = item
end

---@param this nullable-generics.IntBox
---@return integer|temper.Null
function IntBox.methods.get(this)
  return this.item
end

---@class nullable-generics.Shelf: nullable-generics.Holder
---@field item any
---@field get fun(self: nullable-generics.Shelf): any|temper.Null

---@class nullable-generics.Shelf.type: temper.Type
---@operator call: nullable-generics.Shelf
local Shelf = temper.type("nullable-generics.Shelf", Holder)

---@param this nullable-generics.Shelf
---@param item any
function Shelf.constructor(this, item)
  this.item = item
end

---@param this nullable-generics.Shelf
---@return any|temper.Null
function Shelf.methods.get(this)
  return this.item
end

---@class nullable-generics.Empty: nullable-generics.Holder
---@field get fun(self: nullable-generics.Empty): any|temper.Null

---@class nullable-generics.Empty.type: temper.Type
---@operator call: nullable-generics.Empty
local Empty = temper.type("nullable-generics.Empty", Holder)

---@param this nullable-generics.Empty
function Empty.constructor(this)
end

---@param this nullable-generics.Empty
---@return any|temper.Null
function Empty.methods.get(this)
  return temper.null
end

---@class nullable-generics.IntCell: nullable-generics.Valued
---@field value integer|temper.Null

---@class nullable-generics.IntCell.type: temper.Type
---@operator call: nullable-generics.IntCell
local IntCell = temper.type("nullable-generics.IntCell", Valued)

---@param this nullable-generics.IntCell
---@param value integer|temper.Null
function IntCell.constructor(this, value)
  this.value = value
end

---@class nullable-generics.IntSink: nullable-generics.Sink
---@field last integer|temper.Null
---@field put fun(self: nullable-generics.IntSink, x: integer|temper.Null)

---@class nullable-generics.IntSink.type: temper.Type
---@operator call: nullable-generics.IntSink
local IntSink = temper.type("nullable-generics.IntSink", Sink)

---@param this nullable-generics.IntSink
function IntSink.constructor(this)
  this.last = 0
end

---@param this nullable-generics.IntSink
---@param x integer|temper.Null
function IntSink.methods.put(this, x)
  this.last = x
end

---@class nullable-generics.Pile
---@field all fun(self: nullable-generics.Pile): (any|temper.Null)[]

---@class nullable-generics.Pile.type: temper.Type
local Pile = temper.type("nullable-generics.Pile")

---@class nullable-generics.Labeled: nullable-generics.Pile
---@field top any
---@field label any
---@field all fun(self: nullable-generics.Labeled): (any|temper.Null)[]

---@class nullable-generics.Labeled.type: temper.Type
---@operator call: nullable-generics.Labeled
local Labeled = temper.type("nullable-generics.Labeled", Pile)

---@param this nullable-generics.Labeled
---@param top any
---@param label any
function Labeled.constructor(this, top, label)
  this.top = top
  this.label = label
end

---@param this nullable-generics.Labeled
---@return (any|temper.Null)[]
function Labeled.methods.all(this)
  return { this.top, temper.null }
end

---@generic T
---@param p nullable-generics.Pile
---@return integer
local function present(p)
  return temper.list_length(compact(p:all()))
end

---@param h nullable-generics.Holder
---@return integer
local function take(h)
  do
    local subject = h:get()
    if temper.is_null(subject) then
      return 0
    else
      return subject --[[@as integer]]
    end
  end
end

---@return nullable-generics.Holder
local function mk()
  return Held(3)
end

---@generic W
---@param b nullable-generics.Held
---@return nullable-generics.Holder
local function up(b)
  return b
end

---@param h nullable-generics.Holder
---@return string
local function shown(h)
  local subject = h:get()
  return tostring(temper.is_null(subject) and -1 or (subject --[[@as integer]]))
end

---@alias nullable-generics.IntMaybe fun(i: integer): integer|temper.Null

---@alias nullable-generics.OnMaybe fun(f: nullable-generics.IntMaybe): integer|temper.Null

---@param x integer
---@param f nullable-generics.IntMaybe
---@return integer
local function applyOr(x, f)
  do
    local subject = f(x)
    if temper.is_null(subject) then
      return -1
    else
      return subject --[[@as integer]]
    end
  end
end

---@param x integer
---@param f fun(arg0: integer): integer|temper.Null
---@return integer
local function mapIntOr(x, f)
  do
    local subject = f(x)
    if temper.is_null(subject) then
      return -1
    else
      return subject --[[@as integer]]
    end
  end
end

---@generic T
---@param x T
---@param keep boolean
---@return fun(arg0: T): T|temper.Null
local function maker(x, keep)
  if keep then
    return function(y) return x end
  else
    return function(y) return temper.null end
  end
end

---@class nullable-generics.Holds
---@field f fun(arg0: any): any|temper.Null

---@class nullable-generics.Holds.type: temper.Type
---@operator call: nullable-generics.Holds
local Holds = temper.type("nullable-generics.Holds")

---@param this nullable-generics.Holds
---@param f fun(arg0: any): any|temper.Null
function Holds.constructor(this, f)
  this.f = f
end

---@param x integer
---@param fs nullable-generics.IntMaybe[]
---@return integer
local function applyAll(x, fs)
  local sum = 0
  do
    local length = temper.list_length(fs)
    local i = 0
    while i < length do
      local f = temper.list_get(fs, i)
      i = temper.int32_add(i, 1)
      local subject = f(x)
      sum = temper.int32_add(sum, temper.is_null(subject) and -1 or (subject --[[@as integer]]))
    end
  end
  return sum
end

---@alias nullable-generics.Mixed<T> fun(x: T|temper.Null): integer|temper.Null

---@generic T
---@param x T|temper.Null
---@param fs nullable-generics.Mixed<T>[]
---@return integer
local function applyMixed(x, fs)
  local sum = 0
  do
    local length = temper.list_length(fs)
    local i = 0
    while i < length do
      local f = temper.list_get(fs, i)
      i = temper.int32_add(i, 1)
      local subject = f(x)
      sum = temper.int32_add(sum, temper.is_null(subject) and -1 or (subject --[[@as integer]]))
    end
  end
  return sum
end

---@param i integer
---@return integer|temper.Null
local function halveOr(i)
  if temper.int32_mod(i, 2) == 0 then
    return temper.int32_div(i, 2)
  else
    return temper.null
  end
end

---@param s string|temper.Null
---@return integer|temper.Null
function module.sized(s)
  if temper.is_null(s) then
    return temper.null
  else
    return 1
  end
end

---@alias nullable-generics.MaybeMaker fun(i: integer): (nullable-generics.IntMaybe)|temper.Null

---@alias nullable-generics.OnMaybeOr fun(f: (nullable-generics.IntMaybe)|temper.Null): integer|temper.Null

---@generic U
---@param ls (U|temper.Null)[]
---@return U|temper.Null
function module.firstOf(ls)
  return temper.list_get(ls, 0)
end

---@generic U
---@param x U
---@return U
function module.same(x)
  return x
end

---@generic U
---@param f fun(arg0: U|temper.Null): integer
---@param x U|temper.Null
---@return integer
function module.callWith(f, x)
  return f(x)
end

---@class nullable-generics.Pod
---@field item any
---@field spare any|temper.Null

---@class nullable-generics.Pod.type: temper.Type
---@operator call: nullable-generics.Pod
module.Pod = temper.type("nullable-generics.Pod")

---@param this nullable-generics.Pod
---@param item any
---@param spare any|temper.Null
function module.Pod.constructor(this, item, spare)
  this.item = item
  this.spare = spare
end

---@param i integer
---@return (nullable-generics.IntMaybe)|temper.Null
function module.makeMaybe(i)
  if i > 0 then
    return halveOr
  else
    return temper.null
  end
end

---@param f (nullable-generics.IntMaybe)|temper.Null
---@return integer|temper.Null
function module.onMaybeOr(f)
  if not temper.is_null(f) then
    return (f --[[@as nullable-generics.IntMaybe]])(10)
  else
    return temper.null
  end
end

---@param f (nullable-generics.IntMaybe)|temper.Null
---@param x integer
---@return integer
function module.callOr(f, x)
  if temper.is_null(f) then
    return -2
  end
  do
    local subject = (f --[[@as nullable-generics.IntMaybe]])(x)
    if temper.is_null(subject) then
      return -1
    else
      return subject --[[@as integer]]
    end
  end
end

---@param f (nullable-generics.MaybeMaker)|temper.Null
---@param i integer
---@param x integer
---@return integer
function module.makeOr(f, i, x)
  if not temper.is_null(f) then
    return module.callOr((f --[[@as nullable-generics.MaybeMaker]])(i), x)
  else
    return -3
  end
end

---@param f (nullable-generics.OnMaybeOr)|temper.Null
---@param g (nullable-generics.IntMaybe)|temper.Null
---@return integer
function module.onOr(f, g)
  if temper.is_null(f) then
    return -4
  end
  do
    local subject = (f --[[@as nullable-generics.OnMaybeOr]])(g)
    if temper.is_null(subject) then
      return -1
    else
      return subject --[[@as integer]]
    end
  end
end

---@param g (nullable-generics.IntMaybe)|temper.Null
---@return integer
function module.callSix(g)
  return module.callOr(g, 6)
end

---@param g (nullable-generics.MaybeMaker)|temper.Null
---@return integer
function module.makeFour(g)
  return module.makeOr(g, 1, 4)
end

---@alias nullable-generics.Make<T> fun(i: integer): T

---@alias nullable-generics.OnOr<T> fun(f: T): integer|temper.Null

---@param f (nullable-generics.Make<integer|temper.Null>)|temper.Null
---@param x integer
---@return integer
function module.mapOr(f, x)
  if temper.is_null(f) then
    return -2
  end
  do
    local subject = (f --[[@as nullable-generics.Make<integer|temper.Null>]])(x)
    if temper.is_null(subject) then
      return -1
    else
      return subject --[[@as integer]]
    end
  end
end

---@param i integer
---@return (nullable-generics.Make<integer|temper.Null>)|temper.Null
function module.makeMapper(i)
  if i > 0 then
    return halveOr
  else
    return temper.null
  end
end

---@param f (nullable-generics.Make<(nullable-generics.Make<integer|temper.Null>)|temper.Null>)|temper.Null
---@param i integer
---@param x integer
---@return integer
function module.makeMapOr(f, i, x)
  if not temper.is_null(f) then
    return module.mapOr((f --[[@as nullable-generics.Make<(nullable-generics.Make<integer|temper.Null>)|temper.Null>]])(i), x)
  else
    return -3
  end
end

---@param f (nullable-generics.Make<integer|temper.Null>)|temper.Null
---@return integer|temper.Null
function module.onMapper(f)
  if not temper.is_null(f) then
    return (f --[[@as nullable-generics.Make<integer|temper.Null>]])(10)
  else
    return temper.null
  end
end

---@param f (nullable-generics.OnOr<(nullable-generics.Make<integer|temper.Null>)|temper.Null>)|temper.Null
---@param g (nullable-generics.Make<integer|temper.Null>)|temper.Null
---@return integer
function module.onMapOr(f, g)
  if temper.is_null(f) then
    return -4
  end
  do
    local subject = (f --[[@as nullable-generics.OnOr<(nullable-generics.Make<integer|temper.Null>)|temper.Null>]])(g)
    if temper.is_null(subject) then
      return -1
    else
      return subject --[[@as integer]]
    end
  end
end

---@param g (nullable-generics.Make<integer|temper.Null>)|temper.Null
---@return integer
function module.mapSix(g)
  return module.mapOr(g, 6)
end

---@class nullable-generics.Perch
---@field held any|temper.Null

---@class nullable-generics.Perch.type: temper.Type
---@operator call: nullable-generics.Perch
module.Perch = temper.type("nullable-generics.Perch")

---@param this nullable-generics.Perch
---@param held any|temper.Null
function module.Perch.constructor(this, held)
  this.held = held
end

---@generic V
---@param a V|temper.Null
---@param b V|temper.Null
---@return V|temper.Null
function module.eitherOr(a, b)
  if not temper.is_null(a) then
    return a
  else
    return b
  end
end

---@class nullable-generics.Cell
---@field held any|temper.Null

---@class nullable-generics.Cell.type: temper.Type
---@operator call: nullable-generics.Cell
module.Cell = temper.type("nullable-generics.Cell")

---@param this nullable-generics.Cell
---@param held any|temper.Null
function module.Cell.constructor(this, held)
  this.held = held
end

---@param c nullable-generics.Cell
---@return string|temper.Null
function module.heldNow(c)
  return c.held
end

---@param ls integer[]
---@return boolean
function module.firstIsNull(ls)
  return temper.is_null(temper.list_get(ls, 0))
end

---@generic T
---@param ls T[]
---@param p fun(arg0: T): boolean
---@return boolean
function module.someOf(ls, p)
  do
    local i = 0
    while i < temper.list_length(ls) do
      if p(temper.list_get(ls, i)) then
        return true
      end
      i = temper.int32_add(i, 1)
    end
  end
  return false
end

---@param ls integer[]
---@return boolean
function module.anyNull(ls)
  return module.someOf(ls, function(x) return temper.is_null(x) end)
end

---@param ls integer[]
---@return integer
function module.countNulls(ls)
  return temper.list_length(temper.listed_filter(ls, function(x) return temper.is_null(x) end))
end

---@alias nullable-generics.Making<R> fun(): R

---@param m nullable-generics.Making<integer>
---@return boolean
function module.madeNull(m)
  return temper.is_null(m())
end

local strings = { "a", "b" }
local noStrings = {}
local ints = { 1, 2 }
local a = firstOrNull(strings)
local b = firstOrNull(noStrings)
local c = firstOrNull(ints)
temper.log(tostring(temper.is_null(a)) .. " " .. tostring(temper.is_null(b)) .. " " .. tostring(temper.is_null(c)))
local subject = firstOrNull({ "x" })
temper.log(temper.is_null(subject) and "none" or (subject --[[@as string]]))
local subject2 = firstOrNull(temper.listed_slice(ints, 1, 2))
local subject3 = firstOrNull({ 3 })
temper.log((temper.is_null(subject2) and -1 or (subject2 --[[@as integer]])) .. " " .. (temper.is_null(subject3) and -1 or (subject3 --[[@as integer]])))
local slot = Slot("s")
temper.log(tostring(temper.is_null(slot:kept(true))) .. " " .. tostring(temper.is_null(slot:kept(false))))
local subject4 = Slot("s"):kept(true)
temper.log(temper.is_null(subject4) and "none" or (subject4 --[[@as string]]))
local nameds = { Named("m") }
local noNameds = {}
local n = firstOrNull({ Named("n") })
local string_ = tostring(temper.is_null(firstOrNull(nameds))) .. " " .. tostring(temper.is_null(firstOrNull(noNameds))) .. " "
local subject5 = temper.is_null(n) and temper.null or (n --[[@as nullable-generics.Named]]).name
temper.log(string_ .. (temper.is_null(subject5) and "none" or (subject5 --[[@as string]])))
local subject7 = firstOrNull(noNameds)
local subject6 = temper.is_null(subject7) and temper.null or (subject7 --[[@as nullable-generics.Named]]).name
temper.log(temper.is_null(subject6) and "none" or (subject6 --[[@as string]]))
temper.log(withDefault("a", "b"))
temper.log(withDefault("a"))
temper.log(withDefault(1) .. " " .. withDefault("c") .. " " .. withDefault(4, 5))
local halfThree = halfNamed(3)
local halfMade = halfNamed(9)
temper.log(halfThree.key .. " " .. tostring(temper.is_null(halfThree.value)) .. " " .. tostring(temper.is_null(halfMade.value)))
---@type nullable-generics.Named
local got
if not temper.pcall(function()
  got = known(halfThree.value)
end) then
  got = Named("bubbled")
end
---@type integer
local minus
if not temper.pcall(function()
  minus = known(positive(0))
end) then
  minus = -1
end
temper.log(known(Named("n")).name .. " " .. got.name .. " " .. known(2) .. " " .. minus)
local someInts = { temper.null, 2 }
local someStrs = { "a", temper.null }
temper.log(pick(1, someInts) .. " " .. pick("b", someStrs) .. " " .. relay(6) .. " " .. relay("r"))
temper.log(tryMap(8, halve) .. " " .. tryMap(3, halve) .. " " .. tryMap("s", dropS) .. " " .. tryMap("t", function(s) return s .. "!" end))
local box = Box(4)
local all = box:all()
local value = temper.list_length(all) .. " "
local subject8 = temper.list_get(all, 0)
local subject9 = temper.list_get(all, 1)
temper.log(value .. (temper.is_null(subject8) and -1 or (subject8 --[[@as integer]])) .. " " .. (temper.is_null(subject9) and -1 or (subject9 --[[@as integer]])) .. " " .. size(Box("s")) .. " " .. size(box))
local pair = pairUp(1, "x")
local string_2 = pair.key .. " "
local subject10 = pair.value
local subject11 = pairUp("k", 2).value
temper.log(string_2 .. (temper.is_null(subject10) and "none" or (subject10 --[[@as string]])) .. " " .. (temper.is_null(subject11) and -1 or (subject11 --[[@as integer]])))
local built = temper.listbuilder_constructor()
temper.listbuilder_add(built, 1)
fill(built)
local counts = temper.map_constructor({ temper.pair_constructor("a", temper.null), temper.pair_constructor("b", 3) })
local subject12 = temper.listed_get(built, 1)
local second = temper.is_null(subject12) and -1 or (subject12 --[[@as integer]])
local subject13 = temper.listed_get(built, 2)
local third = temper.is_null(subject13) and -1 or (subject13 --[[@as integer]])
local subject14 = temper.mapped_getor(counts, "a", -1)
local gotA = temper.is_null(subject14) and -2 or (subject14 --[[@as integer]])
temper.log(temper.list_length(compact(someInts)) .. " " .. temper.list_get(compact(someStrs), 0) .. " " .. temper.listbuilder_length(built) .. " " .. second .. " " .. third .. " " .. temper.list_length(compact(temper.listbuilder_tolist(built))) .. " " .. total(counts) .. " " .. gotA)
local held = Held(1)
local holders = { Held(4), IntBox(5), Empty(), Deep(6) }
local mid = Deep(7)
local deep = Deep(8)
local nine = Held(9)
local subject15 = held:get()
local fromHeld = temper.is_null(subject15) and 0 or (subject15 --[[@as integer]])
local subject16 = mk():get()
local fromMk = temper.is_null(subject16) and 0 or (subject16 --[[@as integer]])
local subject17 = mid:get()
local fromMid = temper.is_null(subject17) and 0 or (subject17 --[[@as integer]])
local subject18 = deep:get()
local fromDeep = temper.is_null(subject18) and 0 or (subject18 --[[@as integer]])
temper.log(fromHeld .. " " .. take(Held(2)) .. " " .. fromMk .. " " .. temper.listed_join(holders, ",", shown) .. " " .. fromMid .. " " .. fromDeep .. " " .. nine:name())
local shelved = Shelf(Named("sh"))
local upped = up(Held("w"))
local valued = IntCell(temper.null)
local sink = IntSink()
local asSink = sink
asSink:put(temper.null)
local wasNull = temper.is_null(sink.last)
asSink:put(5)
local stack = Labeled(1, 2)
local subject20 = shelved:get()
local subject19 = temper.is_null(subject20) and temper.null or (subject20 --[[@as nullable-generics.Named]]).name
local shelf = temper.is_null(subject19) and "none" or (subject19 --[[@as string]])
local subject21 = upped:get()
local uppedOr = temper.is_null(subject21) and "none" or (subject21 --[[@as string]])
local subject22 = valued.value
local valuedOr = temper.is_null(subject22) and -1 or (subject22 --[[@as integer]])
local subject23 = sink.last
local lastOr = temper.is_null(subject23) and -1 or (subject23 --[[@as integer]])
local subject24 = temper.list_get(stack:all(), 0)
local top = temper.is_null(subject24) and -1 or (subject24 --[[@as integer]])
local subject25 = temper.list_get(stack:all(), 1)
local below = temper.is_null(subject25) and -1 or (subject25 --[[@as integer]])
temper.log(shelf .. " " .. uppedOr .. " " .. valuedOr .. " " .. tostring(wasNull) .. " " .. lastOr)
temper.log(top .. " " .. below .. " " .. present(stack))
local keeps = maker(5, true)
local drops = maker(5, false)
local holdsF = Holds(halveOr).f
local maybes = { halveOr, keeps }
local firstMaybe = temper.list_get(maybes, 0)
local secondMaybe = temper.list_get(maybes, 1)
local onMaybe = function(f) return f(4) end
local subject26 = holdsF(6)
local fromHeld6 = temper.is_null(subject26) and -1 or (subject26 --[[@as integer]])
local subject27 = holdsF(7)
module.fromHeld7 = temper.is_null(subject27) and -1 or (subject27 --[[@as integer]])
local subject28 = firstMaybe(3)
module.fromFirst = temper.is_null(subject28) and -1 or (subject28 --[[@as integer]])
local subject29 = secondMaybe(0)
module.fromSecond = temper.is_null(subject29) and -1 or (subject29 --[[@as integer]])
local subject30 = onMaybe(halveOr)
module.fromOn = temper.is_null(subject30) and -1 or (subject30 --[[@as integer]])
module.applied = applyOr(3, halveOr)
temper.log(applyOr(1, keeps) .. " " .. applyOr(1, drops) .. " " .. fromHeld6 .. " " .. module.fromHeld7)
temper.log(module.fromFirst .. " " .. module.fromSecond .. " " .. module.fromOn .. " " .. module.applied .. " " .. mapIntOr(6, halveOr) .. " " .. mapIntOr(5, halveOr))
module.mixeds = { module.sized, function(s) return temper.null end }
module.firstMixed = temper.list_get(module.mixeds, 0)
local string_3 = applyAll(4, maybes) .. " " .. applyAll(3, maybes) .. " " .. applyMixed("a", module.mixeds) .. " " .. applyMixed(temper.null, module.mixeds) .. " "
local subject31 = module.firstMixed("b")
temper.log(string_3 .. (temper.is_null(subject31) and -1 or (subject31 --[[@as integer]])))
module.m2 = module.firstOf({ halveOr, temper.null })
module.m2none = module.firstOf({ temper.null, halveOr })
temper.log(module.callOr(module.m2, 8) .. " " .. module.callOr(module.m2, 5) .. " " .. module.callOr(module.m2none, 8))
module.m3 = module.same(module.makeMaybe)
module.cell = module.Pod(module.makeMaybe, temper.null)
module.fromCell = module.cell.item
module.spare = module.cell.spare
temper.log(module.callOr(module.m3(1), 6) .. " " .. module.callOr(module.m3(1), 5) .. " " .. module.callOr(module.m3(0), 6) .. " " .. module.makeOr(module.fromCell, 1, 4) .. " " .. module.makeOr(module.spare, 1, 4))
module.m4 = module.firstOf({ module.makeMaybe, temper.null })
module.m4none = module.firstOf({ temper.null })
temper.log(module.makeOr(module.m4, 1, 2) .. " " .. module.makeOr(module.m4, 1, 3) .. " " .. module.makeOr(module.m4, 0, 2) .. " " .. module.makeOr(module.m4none, 1, 2))
module.p3 = module.same(module.onMaybeOr)
module.p4 = module.firstOf({ module.onMaybeOr })
local subject32 = module.p3(halveOr)
local subject33 = module.p3(temper.null)
temper.log((temper.is_null(subject32) and -1 or (subject32 --[[@as integer]])) .. " " .. (temper.is_null(subject33) and -1 or (subject33 --[[@as integer]])) .. " " .. module.onOr(module.p4, halveOr) .. " " .. module.onOr(module.p4, temper.null) .. " " .. module.onOr(module.firstOf({ temper.null }), halveOr))
module.w2 = module.callWith(module.callSix, halveOr)
module.w2none = module.callWith(module.callSix, temper.null)
module.w4 = module.callWith(module.makeFour, module.makeMaybe)
module.w4none = module.callWith(module.makeFour, temper.null)
temper.log(module.w2 .. " " .. module.w2none .. " " .. module.w4 .. " " .. module.w4none)
module.makers = { module.makeMaybe }
module.ors = { module.onMaybeOr, temper.null }
module.maker0 = temper.list_get(module.makers, 0)
temper.log(module.callOr(module.maker0(2), 8) .. " " .. module.makeOr(temper.list_get(module.makers, 0), 0, 8) .. " " .. module.onOr(temper.list_get(module.ors, 0), halveOr) .. " " .. module.onOr(temper.list_get(module.ors, 1), halveOr))
module.halves = { halveOr, temper.null }
module.nullFirst = { temper.null, halveOr }
module.g2 = module.firstOf(module.halves)
module.g2none = module.firstOf(module.nullFirst)
temper.log(module.mapOr(module.g2, 8) .. " " .. module.mapOr(module.g2, 5) .. " " .. module.mapOr(module.g2none, 8))
module.makers2 = { module.makeMapper, temper.null }
module.g3 = module.same(module.makeMapper)
module.g4 = module.firstOf(module.makers2)
module.g4none = module.firstOf({ temper.null })
temper.log(module.mapOr(module.g3(1), 6) .. " " .. module.mapOr(module.g3(0), 6) .. " " .. module.makeMapOr(module.g4, 1, 2) .. " " .. module.makeMapOr(module.g4, 0, 2) .. " " .. module.makeMapOr(module.g4none, 1, 2))
module.onMappers = { module.onMapper }
module.q5 = module.firstOf(module.onMappers)
module.w2m = module.callWith(module.mapSix, halveOr)
module.w2mNone = module.callWith(module.mapSix, temper.null)
temper.log(module.onMapOr(module.q5, halveOr) .. " " .. module.onMapOr(module.q5, temper.null) .. " " .. module.w2m .. " " .. module.w2mNone)
module.bag = temper.listbuilder_constructor()
temper.listbuilder_add(module.bag, temper.null)
temper.listbuilder_add(module.bag, halveOr)
temper.listbuilder_set(module.bag, 0, module.makeMaybe(1))
temper.listbuilder_add(module.bag, module.makeMaybe(0))
module.someMaker = module.makeMaybe
module.byName = temper.map_constructor({ temper.pair_constructor("m", module.someMaker), temper.pair_constructor("n", temper.null) })
module.onBuilder = temper.mapbuilder_constructor()
temper.mapbuilder_set(module.onBuilder, "o", module.onMaybeOr)
temper.mapbuilder_set(module.onBuilder, "p", temper.null)
module.perch = module.Perch(module.makeMaybe)
module.perch.held = temper.null
module.wasEmpty = module.makeOr(module.perch.held, 1, 4)
module.perch.held = module.makeMaybe
module.bagged = temper.listbuilder_tolist(module.bag)
temper.log(module.callOr(temper.listed_get(module.bag, 0), 6) .. " " .. module.callOr(temper.listed_get(module.bag, 1), 7) .. " " .. module.callOr(temper.list_get(module.bagged, 2), 6) .. " " .. temper.listbuilder_length(module.bag))
temper.log(module.makeOr(temper.mapped_getor(module.byName, "m", temper.null), 1, 2) .. " " .. module.makeOr(temper.mapped_getor(module.byName, "m", temper.null), 0, 2) .. " " .. module.makeOr(temper.mapped_getor(module.byName, "n", temper.null), 1, 2))
temper.log(module.onOr(temper.mapped_getor(module.onBuilder, "o", temper.null), halveOr) .. " " .. module.onOr(temper.mapped_getor(module.onBuilder, "o", temper.null), temper.null) .. " " .. module.onOr(temper.mapped_getor(module.onBuilder, "p", temper.null), halveOr) .. " " .. module.wasEmpty .. " " .. module.makeOr(module.perch.held, 1, 8))
module.mbag = temper.listbuilder_constructor()
temper.listbuilder_add(module.mbag, temper.null)
temper.listbuilder_add(module.mbag, halveOr)
temper.listbuilder_set(module.mbag, 0, module.makeMapper(1))
module.byKey = temper.map_constructor({ temper.pair_constructor("h", module.makeMapper(1)), temper.pair_constructor("n", temper.null) })
temper.log(module.mapOr(temper.listed_get(module.mbag, 0), 6) .. " " .. module.mapOr(temper.listed_get(module.mbag, 1), 7) .. " " .. temper.listbuilder_length(module.mbag) .. " " .. module.mapOr(temper.mapped_getor(module.byKey, "h", temper.null), 4) .. " " .. module.mapOr(temper.mapped_getor(module.byKey, "n", temper.null), 4))
module.noString = temper.null
module.stored = module.Cell(temper.null)
module.wasHeld = module.stored.held
module.stored.held = "c"
local part = module.eitherOr(module.noString, "b")
local part2 = module.eitherOr("a", "b")
local part3 = module.eitherOr(module.noString, module.noString)
local part4 = module.wasHeld
local part5 = module.heldNow(module.stored)
temper.log((temper.is_null(part) and "null" or (part --[[@as string]])) .. " " .. (temper.is_null(part2) and "null" or (part2 --[[@as string]])) .. " " .. (temper.is_null(part3) and "null" or (part3 --[[@as string]])) .. " " .. (temper.is_null(part4) and "null" or (part4 --[[@as string]])) .. " " .. (temper.is_null(part5) and "null" or (part5 --[[@as string]])))
module.some = { 3, 1, 2 }
temper.log(tostring(module.firstIsNull(module.some)) .. " " .. tostring(module.anyNull(module.some)) .. " " .. module.countNulls(module.some) .. " " .. tostring(module.madeNull(function() return 1 end)))

return {
  firstOrNull = firstOrNull,
  Slot = Slot,
  Named = Named,
  withDefault = withDefault,
  pick = pick,
  tryMap = tryMap,
  Box = Box,
  pairUp = pairUp,
  compact = compact,
  fill = fill,
  total = total,
  Pile = Pile,
  Labeled = Labeled,
  present = present,
  applyOr = applyOr,
  mapIntOr = mapIntOr,
  maker = maker,
  applyAll = applyAll,
  applyMixed = applyMixed,
  makeMaybe = module.makeMaybe,
  callOr = module.callOr,
  eitherOr = module.eitherOr,
  Cell = module.Cell,
  firstIsNull = module.firstIsNull,
  anyNull = module.anyNull,
  countNulls = module.countNulls,
  madeNull = module.madeNull,
}
