local temper = require("temper-core")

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
temper.log(top .. " " .. below)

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
}
