local temper = require("temper-core")

---@type spreads.Box
local a
---@type spreads.Box
local u
---@type temper.PromiseBuilder
local gate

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

---@class spreads.Sized
---@field area fun(self: spreads.Sized): integer

---@class spreads.Sized.type: temper.Type
local Sized = temper.type("spreads.Sized")

---@class spreads.Box: spreads.Sized
---@field w integer
---@field h integer
---@field label string|temper.Null
---@field area fun(self: spreads.Box): integer
---@field toString fun(self: spreads.Box): string

---@class spreads.Box.type: temper.Type
---@operator call: spreads.Box
local Box = temper.type("spreads.Box", Sized)

---@param this spreads.Box
---@param w integer
---@param h integer
---@param label? string|temper.Null
function Box.constructor(this, w, h, label)
  if label == nil then
    label = temper.null
  end
  this.w = w
  this.h = h
  this.label = label
end

---@param this spreads.Box
---@return integer
function Box.methods.area(this)
  return temper.int32_mul(this.w, this.h)
end

---@param this spreads.Box
---@return string
function Box.methods.toString(this)
  local subject = this.label
  return (temper.is_null(subject) and "box" or (subject --[[@as string]])) .. " " .. this.w .. "x" .. this.h
end

with_tostring(Box)

---@class spreads.Two
---@field first any
---@field second any

---@class spreads.Two.type: temper.Type
---@operator call: spreads.Two
local Two = temper.type("spreads.Two")

---@param this spreads.Two
---@param first any
---@param second any
function Two.constructor(this, first, second)
  this.first = first
  this.second = second
end

---@param b spreads.Box
---@return spreads.Box
local function grown(b)
  return Box(temper.int32_add(b.w, 1), b.h, b.label)
end

---@param s spreads.Sized
---@return integer
local function areaOf(s)
  return s:area()
end

---@param s string
---@param n integer
---@return integer
local function said(s, n)
  temper.log(s)
  return n
end

---@param x integer
---@param b spreads.Box
---@return string
local function both(x, b)
  return x .. " " .. b:toString()
end

---@param b spreads.Box
---@param n integer
---@return integer
local function widths(b, n)
  local t = b
  do
    local i = 0
    while i < n do
      local spread = t
      t = Box(t.h, temper.int32_add(t.w, 1), spread.label)
      i = temper.int32_add(i, 1)
    end
  end
  while true do
    local spread = t
    if Box(spread.w, 1, spread.label):area() >= 9 then
      break
    end
    local spread2 = t
    t = Box(temper.int32_add(t.w, 1), spread2.h, spread2.label)
  end
  do
    local i = 0
    while i < 2 do
      local spread = t
      local arg = said("h", t.w)
      local arg2 = said("w", t.h)
      local arg3 = spread.label
      t = Box(arg2, arg, arg3)
      i = temper.int32_add(i, 1)
    end
  end
  if t.w > 0 then
    local b2 = Box(b.w, b.h, "inner")
    temper.log(b2:toString())
  end
  return t.w
end

---@class spreads.Step
---@field n integer
---@field tag string
---@field next fun(self: spreads.Step): spreads.Step

---@class spreads.Step.type: temper.Type
---@operator call: spreads.Step
local Step = temper.type("spreads.Step")

---@param this spreads.Step
---@param n integer
---@param tag string
function Step.constructor(this, n, tag)
  this.n = n
  this.tag = tag
end

---@param this spreads.Step
---@return spreads.Step
function Step.methods.next(this)
  return Step(temper.int32_add(this.n, 1), this.tag)
end

---@generic T
---@param t spreads.Two
---@return spreads.Two
local function swapped(t)
  do
    local spread = t
    return Two(t.second, t.first)
  end
end

---@class spreads.Shape

---@class spreads.Shape.type: temper.Type
local Shape = temper.type("spreads.Shape")

---@class spreads.Circle: spreads.Shape
---@field r integer

---@class spreads.Circle.type: temper.Type
---@operator call: spreads.Circle
local Circle = temper.type("spreads.Circle", Shape)

---@param this spreads.Circle
---@param r integer
function Circle.constructor(this, r)
  this.r = r
end

---@class spreads.Square: spreads.Shape
---@field side integer

---@class spreads.Square.type: temper.Type
---@operator call: spreads.Square
local Square = temper.type("spreads.Square", Shape)

---@param this spreads.Square
---@param side integer
function Square.constructor(this, side)
  this.side = side
end

---@param x spreads.Shape
---@return spreads.Shape
local function doubled(x)
  ---@type spreads.Shape
  local shape
  if temper.instance_of(x, Circle) then
    local spread = x --[[@as spreads.Circle]]
    shape = Circle(temper.int32_mul((x --[[@as spreads.Circle]]).r, 2))
  else
    ---@type spreads.Square
    local square
    if temper.instance_of(x, Square) then
      local spread = x --[[@as spreads.Square]]
      square = Square(temper.int32_mul((x --[[@as spreads.Square]]).side, 2))
    else
      error("panic")
    end
    shape = square
  end
  local made = shape
  return made
end

---@param x spreads.Shape
---@return integer
local function size(x)
  local n = temper.instance_of(x, Circle) and (x --[[@as spreads.Circle]]).r or (temper.instance_of(x, Square) and (x --[[@as spreads.Square]]).side or error("panic"))
  return n
end

---@param c boolean
---@return spreads.Box
local function picked(c)
  if c then
    return Box(9, a.h, a.label)
  else
    return a
  end
end

---@param f fun(arg0: integer): spreads.Box
---@return spreads.Box
local function applied(f)
  return f(4)
end

---@class spreads.Dial
---@field level integer
---@field note string|temper.Null
---@field twice integer

---@class spreads.Dial.type: temper.Type
---@operator call: spreads.Dial
local Dial = temper.type("spreads.Dial")

---@param this spreads.Dial
---@param level? integer|temper.Null
---@param note? string|temper.Null
---@param twice? integer|temper.Null
function Dial.constructor(this, level, note, twice)
  if temper.is_null(level) then
    level = 5
  end
  ---@cast level integer
  if temper.is_null(note) then
    note = "n"
  end
  ---@cast note string|temper.Null
  if temper.is_null(twice) then
    twice = temper.int32_mul(level, 2)
  end
  ---@cast twice integer
  this.level = level
  this.note = note
  this.twice = twice
end

---@class spreads.Mark
---@field note string|temper.Null
---@field size integer

---@class spreads.Mark.type: temper.Type
---@operator call: spreads.Mark
local Mark = temper.type("spreads.Mark")

---@param this spreads.Mark
---@param note? string|temper.Null
---@param size? integer|temper.Null
function Mark.constructor(this, note, size)
  if temper.is_null(note) then
    note = "n"
  end
  ---@cast note string|temper.Null
  if temper.is_null(size) then
    size = 2
  end
  ---@cast size integer
  this.note = note
  this.size = size
end

---@class spreads.Counted
---@field n integer
---@field tag string

---@class spreads.Counted.type: temper.Type
---@field zero integer
---@field label string
---@operator call: spreads.Counted
local Counted = temper.type("spreads.Counted")

---@param this spreads.Counted
---@param n integer
---@param tag string
function Counted.constructor(this, n, tag)
  this.n = n
  this.tag = tag
end

---@return spreads.Counted
function Counted.one()
  return Counted(1, Counted.label)
end

---@return integer
local function moved()
  u = Box(7, 7)
  return 0
end

---@param maybe spreads.Box|temper.Null
---@param any any
---@return integer
local function checked(maybe, any)
  local n = 0
  if not temper.is_null(maybe) then
    local spread = maybe --[[@as spreads.Box]]
    n = temper.int32_add(n, Box(1, spread.h, spread.label).h)
  end
  if temper.instance_of(any, Box) then
    local spread = any --[[@as spreads.Box]]
    n = temper.int32_add(n, Box(spread.w, 2, spread.label).w)
  end
  return n
end

---@param n integer
---@return integer
local function positive(n)
  if n < 0 then
    return temper.bubble()
  end
  return n
end

---@param b spreads.Box
---@param n integer
---@return spreads.Box
local function sized(b, n)
  return Box(positive(n), b.h, b.label)
end

---@param c boolean
---@param b spreads.Box
---@return integer
local function jumped(c, b)
  ---@type spreads.Box
  local x
  if c then
    x = b
  else
    return 0
  end
  local y = Box(5, x.h, x.label)
  ---@type spreads.Box
  local spread
  if c then
    spread = b
  else
    return 1
  end
  local z = Box(spread.w, 6, spread.label)
  return temper.int32_add(y:area(), z:area())
end

---@param n integer
---@return integer
local function looped(n)
  local sum = 0
  do
    local i = 0
    while i < n do
      ---@type spreads.Box
      local x
      if i < 2 then
        x = a
      else
        break
      end
      ---@type spreads.Box
      local spread
      if i < 2 then
        spread = a
      else
        break
      end
      local y = Box(spread.w, i, spread.label)
      sum = temper.int32_add(sum, temper.int32_add(Box(i, x.h, x.label):area(), y:area()))
      i = temper.int32_add(i, 1)
    end
  end
  return sum
end

---@param b spreads.Box
---@param n integer
---@return integer
local function rescued(b, n)
  ---@type spreads.Box
  local x
  ---@type spreads.Box|temper.Null
  local held = temper.null
  if not temper.pcall(function()
    held = sized(b, n)
  end) then
  end
  if temper.is_null(held) then
    return 0
  else
    x = held --[[@as spreads.Box]]
  end
  return Box(x.w, 2, x.label):area()
end

a = Box(2, 3)
local b = grown(a)
temper.log(a:toString() .. " " .. b:toString() .. " " .. areaOf(b))
temper.log(Box(b.w, b.h, "named"):toString())
local wide = a.w > 1 and Box(10, a.h, a.label):area() > 20
local p = Two(1, 2)
local q = Two(p.first, 5)
temper.log(tostring(wide) .. " " .. q.first .. " " .. q.second)
local spread = Box(7, a.h, a.label)
local nested = Box(spread.w, 8, spread.label)
temper.log(both(said("one", 1), Box(a.w, said("two", 2), a.label)))
temper.log(nested:toString() .. " " .. tostring(a.w > 5 or Box(said("three", 3), a.h, a.label).w == 3))
temper.log(tostring(widths(a, 3)))
local s = Step(1, "s"):next():next()
local same = Two(q.first, q.second)
local words = Two("a", "b")
local flipped = swapped(words)
temper.log(s.n .. " " .. s.tag .. " " .. same.first .. same.second .. " " .. flipped.first .. flipped.second)
temper.log(size(doubled(Circle(3))) .. " " .. size(doubled(Square(5))))
local made = applied(function(n) return Box(a.w, n, a.label) end)
temper.log(picked(true):toString() .. " " .. picked(false):toString() .. " " .. made:toString())
local dial = Dial(1, temper.null)
dial.level = 4
local turned = Dial(dial.level, "m", dial.twice)
local mark = Mark(temper.null)
local bigger = Mark(mark.note, 3)
local string_ = turned.level .. " "
local subject = turned.note
local subject2 = bigger.note
temper.log(string_ .. (temper.is_null(subject) and "-" or (subject --[[@as string]])) .. " " .. turned.twice .. " " .. (temper.is_null(subject2) and "-" or (subject2 --[[@as string]])) .. " " .. bigger.size)
Counted.zero = 0
Counted.label = "c"
local spread2 = Counted.one()
local counted = Counted(Counted.zero, spread2.tag)
temper.log(counted.n .. " " .. counted.tag .. " " .. Counted.label .. " " .. Counted.one().n)
u = Box(1, 1)
local spread3 = u
local kept = Box(moved(), spread3.h, spread3.label)
temper.log(kept:toString() .. " " .. u:toString() .. " " .. checked(a, b))
---@type integer
local t_1
if not temper.pcall(function()
  t_1 = positive(-1)
end) then
  t_1 = 0
end
---@type integer
local t_2
if not temper.pcall(function()
  t_2 = positive(5)
end) then
  t_2 = -1
end
local caught = Box(t_1, t_2, a.label)
local value = caught:toString() .. " "
---@type string
local t_3
if not temper.pcall(function()
  t_3 = sized(a, 4):toString()
end) then
  t_3 = "-"
end
temper.log(value .. t_3)
---@type string
local t_4
if not temper.pcall(function()
  sized(a, -1)
  t_4 = "sized"
end) then
  t_4 = "bubbled"
end
temper.log(t_4)
temper.log(jumped(true, a) .. " " .. jumped(false, a) .. " " .. looped(5))
temper.log(rescued(a, 4) .. " " .. rescued(a, -1))
gate = temper.promisebuilder_constructor()

local function fn2()
  local arg = a.w
  ---@type integer
  local arg2
  if not temper.pcall(function()
    arg2 = temper.promisebuilder_promise(gate):await()
  end) then
    arg2 = -1
  end
  local later = Box(arg, arg2, "later")
  temper.log(later:toString())
end

temper.async(temper.adapt_generator_fn(fn2))
temper.promisebuilder_complete(gate, 6)

return {}
