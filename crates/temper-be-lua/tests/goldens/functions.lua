local temper = require("temper-core")
local int64_3 = temper.int64_constructor(3)
local int64_2 = temper.int64_constructor(2)
local int64_1 = temper.int64_constructor(1)
local int64_9 = temper.int64_constructor(9)
local int64_4 = temper.int64_constructor(4)
local int64_5 = temper.int64_constructor(5)
local int64_7 = temper.int64_constructor(7)
local module = {}

---@type integer[]
local ns
---@type table<string, integer>
local named
---@type string
local seen
---@type integer
local consumed
---@type functions.Tally
local tallyNow
---@type integer
local tallies

---@alias functions.Counter fun(): integer

---@alias functions.IntOp fun(x: integer): integer

---@param start integer
---@return functions.Counter
local function makeCounter(start)
  local count = start
  ---@return integer
  local function fn()
    count = temper.int32_add(count, 1)
    return count
  end
  return fn
end

---@param f functions.IntOp
---@return functions.IntOp
local function twice(f)
  return function(x) return f(f(x)) end
end

---@param f functions.IntOp
---@param x integer
---@return integer
local function applyTo(f, x)
  return f(x)
end

---@param x integer
---@return integer
local function addOne(x)
  return temper.int32_add(x, 1)
end

---@class functions.Scaler

---@class functions.Scaler.type: temper.Type
---@operator call: functions.Scaler
local Scaler = temper.type("functions.Scaler")

---@param this functions.Scaler
function Scaler.constructor(this)
end

---@param x integer
---@return integer
function Scaler.triple(x)
  return temper.int32_mul(x, 3)
end

---@class functions.Button
---@field label string
---@field onPress functions.Counter
---@field press fun(self: functions.Button): string

---@class functions.Button.type: temper.Type
---@operator call: functions.Button
local Button = temper.type("functions.Button")

---@param this functions.Button
---@param label string
---@param onPress functions.Counter
function Button.constructor(this, label, onPress)
  this.label = label
  this.onPress = onPress
end

---@param this functions.Button
---@return string
function Button.methods.press(this)
  return this.label .. " " .. this.onPress()
end

---@param steps integer
---@param body fun(): temper.Generator
local function drive(steps, body)
  local g = body()
  do
    local s = 0
    while s < steps do
      temper.generator_next(g)
      s = temper.int32_add(s, 1)
    end
  end
end

---@param xs integer[]
---@param least integer
---@return integer
local function sumFrom(xs, least)
  local sum = 0
  do
    local length = temper.list_length(xs)
    local i = 0
    while i < length do
      repeat
        local x = temper.list_get(xs, i)
        i = temper.int32_add(i, 1)
        if x < least then
          break
        end
        sum = temper.int32_add(sum, x)
      until true
    end
  end
  return sum
end

---@param s string
---@return integer
local function doubles(s)
  local n = 0
  local end_ = temper.string_end(s)
  do
    local i = 1
    local prev = i
    while i - end_ < 0 do
      if prev - i < 0 and temper.string_get(s, prev) == temper.string_get(s, i) then
        n = temper.int32_add(n, 1)
      end
      prev = i
      i = temper.string_next(s, i)
    end
  end
  return n
end

---@param x integer
---@return integer
local function climb(x)
  ---@type integer
  local d
  if x == 0 then
    ---@param n integer
    ---@return integer
    local function down(n)
      if n <= x then
        return 0
      else
        return temper.int32_add(down(temper.int32_sub(n, 1)), 1)
      end
    end
    d = down(3)
  else
    return -1
  end
  d = temper.int32_add(d, 1)
  if d == 4 then
    local top = temper.int32_add(d, 1)
    ---@param n integer
    ---@return integer
    local function up(n)
      if n >= top then
        return n
      else
        return up(temper.int32_add(n, 1))
      end
    end
    return up(d)
  else
    return d
  end
end

---@param limit integer
---@return functions.IntOp
local function parity(limit)
  local calls = 0
  ---@type fun(arg0: integer): boolean
  local isOdd
  ---@param n integer
  ---@return boolean
  local function isEven(n)
    calls = temper.int32_add(calls, 1)
    if n == 0 then
      return true
    else
      return isOdd(temper.int32_sub(n, 1))
    end
  end
  ---@param n2 integer
  ---@return boolean
  function isOdd(n2)
    if n2 ~= 0 then
      return isEven(temper.int32_sub(n2, 1))
    else
      return false
    end
  end
  ---@param n3 integer
  ---@return integer
  local function fn3(n3)
    if n3 <= limit and isEven(n3) then
      return calls
    else
      return temper.int32_unm(calls)
    end
  end
  return fn3
end

---@param seed integer
---@return functions.Counter
local function escaping(seed)
  local v = seed
  ---@type fun(arg0: integer): integer
  local pong
  ---@param n integer
  ---@return functions.Counter
  local function ping(n)
    if n <= 0 then
      ---@return integer
      local function fn2()
        v = temper.int32_add(v, 1)
        return pong(v)
      end
      return fn2
    else
      return ping(temper.int32_sub(n, 1))
    end
  end
  ---@param k integer
  ---@return integer
  function pong(k)
    v = temper.int32_add(v, 1)
    return temper.int32_mul(k, 2)
  end
  return ping(3)
end

---@class functions.Countdown
---@field left integer
---@field stepper fun(self: functions.Countdown): functions.Counter

---@class functions.Countdown.type: temper.Type
---@operator call: functions.Countdown
local Countdown = temper.type("functions.Countdown")

---@param this functions.Countdown
---@param left integer
function Countdown.constructor(this, left)
  this.left = left
end

---@param this functions.Countdown
---@return functions.Counter
function Countdown.methods.stepper(this)
  ---@param n integer
  ---@return integer
  local function down(n)
    if n <= 0 then
      return this.left
    else
      this.left = temper.int32_sub(this.left, 1)
      return down(temper.int32_sub(n, 1))
    end
  end
  return function() return down(2) end
end

---@class functions.Gate
---@field check (functions.IntOp)|temper.Null
---@field allows fun(self: functions.Gate, n: integer): boolean
---@field passed fun(self: functions.Gate, n: integer): integer

---@class functions.Gate.type: temper.Type
---@operator call: functions.Gate
local Gate = temper.type("functions.Gate")

---@param this functions.Gate
function Gate.constructor(this)
  this.check = temper.null
end

---@param this functions.Gate
---@param n integer
---@return boolean
function Gate.methods.allows(this, n)
  local c = this.check
  if temper.is_null(c) then
    return true
  else
    return (c --[[@as functions.IntOp]])(n) > 0
  end
end

---@param this functions.Gate
---@param n integer
---@return integer
function Gate.methods.passed(this, n)
  local c = this.check
  if not temper.is_null(c) then
    return (c --[[@as functions.IntOp]])(n)
  else
    return n
  end
end

---@param s string
---@return boolean
local function stringIsPalindrome(s)
  local i = 1
  local j = temper.string_end(s)
  while i - j < 0 do
    j = temper.string_prev(s, j)
    if temper.string_get(s, i) ~= temper.string_get(s, j) then
      return false
    end
    i = temper.string_next(s, i)
  end
  return true
end

---@param n integer|temper.Null
---@return integer
local function intOrZero(n)
  if temper.is_null(n) then
    return 0
  else
    return n --[[@as integer]]
  end
end

---@generic T
---@param ls T[]
---@param d T
---@return T
local function listFirstOr(ls, d)
  if temper.listed_isempty(ls) then
    return d
  else
    return temper.list_get(ls, 0)
  end
end

---@param s string
---@param n integer
---@param fill? string|temper.Null
---@return string
local function stringPadded(s, n, fill)
  if temper.is_null(fill) then
    fill = "."
  end
  ---@cast fill string
  local out = s
  do
    local i = 0
    while i < n do
      out = out .. fill
      i = temper.int32_add(i, 1)
    end
  end
  return out
end

---@param g functions.Gate
---@param s string
---@return string
local function gatePassed(g, s)
  return s .. " " .. tostring(g:allows(1))
end

---@generic T
---@generic O
---@param ls T[]
---@param f fun(arg0: T): O
---@return O
local function listFirstThrough(ls, f)
  return f(temper.list_get(ls, 0))
end

---@alias functions.Step fun(n: integer): integer

---@alias functions.Mapping<A, B> fun(a: A): B

---@param xs integer[]
---@param keep fun(arg0: integer): boolean
---@return integer[]
local function kept(xs, keep)
  return temper.listed_filter(xs, keep)
end

---@param xs integer[]
---@param order fun(arg0: integer, arg1: integer): integer
---@return integer[]
local function ordered(xs, order)
  return temper.listed_sorted(xs, order)
end

---@param xs integer[]
---@param add fun(arg0: integer, arg1: integer): integer
---@return integer
local function summed(xs, add)
  return temper.listed_reducefrom(xs, 0, add)
end

---@param m table<string, integer>
---@param show fun(arg0: string, arg1: integer): string
---@return string[]
local function shown(m, show)
  return temper.mapped_tolistwith(m, show)
end

---@param m table<string, integer>
---@param see fun(arg0: string, arg1: integer)
local function visited(m, see)
  temper.mapped_foreach(m, see)
end

---@alias functions.IntOrder fun(a: integer, b: integer): integer

---@param a integer
---@param b integer
---@return integer
local function backwards(a, b)
  return temper.int32_sub(b, a)
end

---@alias functions.MaybeInt fun(n: integer): integer|temper.Null

---@param n integer|temper.Null
---@return integer
local function orZero(n)
  if temper.is_null(n) then
    return 0
  else
    return n --[[@as integer]]
  end
end

---@param m functions.MaybeInt
---@param n integer
---@return integer
local function orLess(m, n)
  do
    local subject = m(n)
    if temper.is_null(subject) then
      return -1
    else
      return subject --[[@as integer]]
    end
  end
end

---@param xs number[]
---@param f fun(arg0: number): number
---@return number[]
local function scaleAll(xs, f)
  return temper.listed_map(xs, f)
end

---@param xs string[]
---@param f fun(arg0: string): integer
---@return integer[]
local function sizeAll(xs, f)
  return temper.listed_map(xs, f)
end

---@param xs integer[]
---@param f fun(arg0: integer): string
---@return string[]
local function nameAll(xs, f)
  return temper.listed_map(xs, f)
end

---@param xs integer[]
---@param f fun(arg0: integer): number
---@return number[]
local function halveAll(xs, f)
  return temper.listed_map(xs, f)
end

---@generic T
---@param f fun(arg0: T): T
---@param x T
---@return T
local function mapTwice(f, x)
  return f(f(x))
end

---@param k number
---@return fun(arg0: number): number
local function scaler(k)
  return function(x) return x * k end
end

---@param n integer
---@param f? (fun(arg0: integer): integer)|temper.Null
---@return integer
local function bumpWith(n, f)
  if temper.is_null(f) then
    f = addOne
  end
  ---@cast f fun(arg0: integer): integer
  return f(n)
end

---@param maybe (fun(arg0: number): boolean)|temper.Null
---@return fun(arg0: number): boolean
local function orNever(maybe)
  if temper.is_null(maybe) then
    return function(x) return false end
  else
    return maybe --[[@as fun(arg0: number): boolean]]
  end
end

local function primitiveRoles()
  local incr = addOne
  local doubleIt = scaler(2.0)
  ---@param n integer
  ---@return integer
  local function wide(n)
    return n * int64_3
  end
  ---@param x number
  ---@return boolean
  local function tiny(x)
    return temper.float_cmp(x, 1.0) < 0
  end
  ---@return integer
  local function three()
    return 3
  end
  ---@return number
  local function half()
    return 0.5
  end
  ---@return boolean
  local function yes()
    return true
  end
  local tally = 0
  ---@param n2 integer
  local function count(n2)
    tally = temper.int32_add(tally, n2)
  end
  ---@param a number
  ---@param x2 number
  ---@return number
  local function times(a, x2)
    return a * x2
  end
  ---@param k string
  ---@param v integer
  ---@return integer
  local function keyed(k, v)
    return temper.int32_mul(v, 10)
  end
  local notes = ""
  ---@param k2 string
  ---@param v2 integer
  local function note(k2, v2)
    notes = notes .. k2 .. v2
  end
  local floats = { 0.5, 1.5, 2.0 }
  do
    local length = temper.list_length(ns)
    local i = 0
    while i < length do
      local item = temper.list_get(ns, i)
      i = temper.int32_add(i, 1)
      count(item)
    end
  end
  temper.mapped_foreach(named, note)
  local scaled = scaleAll(floats, doubleIt)
  ---@param s string
  ---@return integer
  local function fn10(s)
    if s == "c" then
      return 1
    else
      return 2
    end
  end
  local sizes = sizeAll({ "ab", "c" }, fn10)
  local names = nameAll({ 1, 2 }, function(n3) return "n" .. n3 end)
  local halves = halveAll({ 1, 3 }, function(n4) return temper.int32_tofloat64(n4) * 0.5 end)
  temper.log("primitive " .. temper.float64_tostring(temper.list_get(scaled, 2)) .. " " .. temper.list_get(sizes, 0) .. " " .. temper.list_get(names, 1) .. " " .. temper.float64_tostring(temper.list_get(halves, 1)) .. " " .. mapTwice(incr, 3) .. " " .. temper.float64_tostring(mapTwice(doubleIt, 1.5)) .. " " .. applyTo(incr, 1) .. " " .. temper.int64_tostring(wide(int64_2)))
  temper.log("primitive " .. temper.list_length(temper.listed_filter(floats, tiny)) .. " " .. three() .. " " .. temper.float64_tostring(half()) .. " " .. tostring(yes()) .. " " .. tally .. " " .. temper.float64_tostring(temper.listed_reducefrom(floats, 1.0, times)) .. " " .. temper.list_get(temper.mapped_tolistwith(named, keyed), 1) .. " " .. notes)
  local scalers = { doubleIt, scaler(3.0) }
  local maybeTiny = tiny
  local tinyAgain = orNever(maybeTiny)
  local kept = temper.listed_filter(floats, temper.is_null(maybeTiny) and function(x3) return true end or (maybeTiny --[[@as fun(arg0: number): boolean]]))
  temper.log("held " .. temper.float64_tostring(temper.list_get(scalers, 1)(2.0)) .. " " .. temper.float64_tostring(temper.list_get(scaleAll(floats, temper.list_get(scalers, 0)), 1)) .. " " .. bumpWith(1) .. " " .. bumpWith(2, incr) .. " " .. tostring(tinyAgain(0.5)) .. " " .. temper.list_length(temper.listed_filter(floats, tinyAgain)) .. " " .. tostring(orNever(temper.null)(0.5)) .. " " .. temper.list_length(kept))
  local checks = { temper.is_null(maybeTiny) and function(x4) return true end or (maybeTiny --[[@as fun(arg0: number): boolean]]), tiny }
  local bumps = { function(x5) return temper.int32_add(x5, 1) end }
  temper.log("listed " .. tostring(temper.list_get(checks, 0)(0.5)) .. " " .. temper.list_length(temper.listed_filter(floats, temper.list_get(checks, 1))) .. " " .. temper.list_get(bumps, 0)(2))
end

---@alias functions.Pred fun(x: integer): boolean

---@generic T
---@param f fun(arg0: T): T
---@param x T
---@return T
local function applied(f, x)
  return f(x)
end

---@param p (fun(arg0: number): boolean)|temper.Null
---@return boolean
local function tinyOrNot(p)
  if not temper.is_null(p) then
    return (p --[[@as fun(arg0: number): boolean]])(0.5)
  else
    return false
  end
end

---@class functions.Tally
---@field n integer
---@field get fun(self: functions.Tally): integer

---@class functions.Tally.type: temper.Type
---@operator call: functions.Tally
local Tally = temper.type("functions.Tally")

---@param this functions.Tally
---@param n integer
function Tally.constructor(this, n)
  this.n = n
end

---@param this functions.Tally
---@return integer
function Tally.methods.get(this)
  return this.n
end

local function retally()
  tallyNow = Tally(2)
end

---@return functions.Tally
local function nextTally()
  tallies = temper.int32_add(tallies, 1)
  return Tally(temper.int32_mul(tallies, 10))
end

---@return string
local function boundLocal()
  local t = Tally(3)
  local receiver = t
  local g = function() return receiver:get() end
  t = Tally(4)
  return g() .. " " .. t:get()
end

---@param n integer
---@return integer
local function factorialOf(n)
  if n <= 1 then
    return 1
  else
    return temper.int32_mul(n, factorialOf(temper.int32_sub(n, 1)))
  end
end

---@param x integer
---@return integer
function module.halfOf(x)
  return temper.int32_div(x, 2)
end

---@return integer
function module.untypedLocal()
  ---@param x integer
  ---@return integer
  local function thrice(x)
    return temper.int32_mul(x, 3)
  end
  ---@param n integer
  ---@return integer
  local function countDown(n)
    if n <= 0 then
      return 0
    else
      return temper.int32_add(countDown(temper.int32_sub(n, 1)), 2)
    end
  end
  return temper.int32_add(temper.int32_add(thrice(2), applyTo(thrice, 3)), countDown(2))
end

---@return integer
function module.solvedLocal()
  local doubled = temper.listed_map({ 1, 2, 3 }, function(n) return temper.int32_mul(n, 2) end)
  return temper.list_get(doubled, 2)
end

---@return string
function module.selfReferring()
  local step = 2
  ---@param n integer
  ---@return boolean
  local function evenly(n)
    return n == 0 or n > 0 and evenly(temper.int32_sub(n, step))
  end
  ---@param n2 integer
  ---@return string
  local function sizes(n2)
    if n2 <= 0 then
      return "."
    else
      return n2 .. sizes(temper.int32_sub(n2, 1))
    end
  end
  ---@param x integer
  ---@return integer
  local function passed(x)
    if x <= 1 then
      return x
    else
      return applyTo(passed, temper.int32_sub(x, 2))
    end
  end
  return tostring(evenly(6)) .. " " .. tostring(evenly(3)) .. " " .. sizes(3) .. " " .. passed(7)
end

---@alias functions.IntCheck fun(n: integer): boolean

---@param maybe (fun(arg0: integer): boolean)|temper.Null
---@return functions.IntCheck
function module.checkOf(maybe)
  return temper.is_null(maybe) and function(n) return n > 5 end or (maybe --[[@as fun(arg0: integer): boolean]])
end

---@generic T
---@param x T
---@return T
function module.same(x)
  return x
end

---@param c boolean
---@return boolean
function module.pickedHere(c)
  local held = c and function(n) return n < 0 end or function(n2) return n2 > 0 end
  return held(-1)
end

---@class functions.Climber
---@field limit integer
---@field scaled fun(self: functions.Climber, x: integer): integer
---@field evens fun(self: functions.Climber): string
---@field odds fun(self: functions.Climber, from: integer): integer
---@field ping fun(self: functions.Climber, k: integer): integer

---@class functions.Climber.type: temper.Type
---@operator call: functions.Climber
module.Climber = temper.type("functions.Climber")

---@param this functions.Climber
---@param limit integer
function module.Climber.constructor(this, limit)
  this.limit = limit
end

---@param this functions.Climber
---@param x integer
---@return integer
function module.Climber.methods.scaled(this, x)
  return temper.int32_mul(x, this.limit)
end

---@param this functions.Climber
---@return string
function module.Climber.methods.evens(this)
  ---@param n integer
  ---@return integer
  local function descend(n)
    if n <= this.limit then
      return 0
    else
      return temper.int32_add(descend(temper.int32_sub(n, 2)), 1)
    end
  end
  return descend(10) .. " " .. temper.listed_join(temper.listed_map({ 5, 7 }, descend), ",", function(n2) return tostring(n2) end)
end

---@param this functions.Climber
---@param from integer
---@return integer
function module.Climber.methods.odds(this, from)
  ---@param n integer
  ---@return integer
  local function ascend(n)
    if n >= this.limit then
      return n
    else
      return ascend(temper.int32_add(n, 2))
    end
  end
  return ascend(from)
end

---@param this functions.Climber
---@param k integer
---@return integer
function module.Climber.methods.ping(this, k)
  ---@type fun(arg0: integer): integer
  local ponged
  ---@param j integer
  ---@return integer
  local function pinged(j)
    if j <= 0 then
      return this.limit
    else
      return ponged(temper.int32_sub(j, 1))
    end
  end
  ---@param j2 integer
  ---@return integer
  function ponged(j2)
    return temper.int32_add(pinged(temper.int32_sub(j2, 1)), temper.list_get(temper.listed_map({ 1 }, function(x) return this:scaled(x) end), 0))
  end
  return pinged(k)
end

---@param n integer
---@return integer
function module.bumpedBy(n)
  module.voided = temper.int32_add(module.voided, n)
  return n
end

---@class functions.Named
---@field name string

---@class functions.Named.type: temper.Type
module.Named = temper.type("functions.Named")

---@class functions.Dog: functions.Named
---@field name string

---@class functions.Dog.type: temper.Type
---@operator call: functions.Dog
module.Dog = temper.type("functions.Dog", module.Named)

---@param this functions.Dog
---@param name string
function module.Dog.constructor(this, name)
  this.name = name
end

---@alias functions.Flip<A, B> fun(b: B): A

---@alias functions.Tagged<T> fun(x: integer): integer

---@alias functions.Namer<T> fun(x: T): string

---@param f functions.Flip<integer, string>
---@return integer
function module.flipped(f)
  return f("abc")
end

---@generic T
---@param t functions.Tagged<T>
---@return integer
function module.tagged(t)
  return t(1)
end

---@generic T: functions.Named
---@param n functions.Namer<T>
---@param x T
---@return string
function module.nameWith(n, x)
  return n(x) .. "/" .. x.name
end

---@class functions.TagBox
---@field run fun(self: functions.TagBox, t: functions.Tagged<any>): integer

---@class functions.TagBox.type: temper.Type
---@operator call: functions.TagBox
module.TagBox = temper.type("functions.TagBox")

---@param this functions.TagBox
function module.TagBox.constructor(this)
end

---@param this functions.TagBox
---@param t functions.Tagged<any>
---@return integer
function module.TagBox.methods.run(this, t)
  return t(2)
end

function module.specialized()
  local longs = { int64_1, int64_2, int64_3 }
  local halves = { 0.5, 1.5 }
  local counts = { 3, 1, 2 }
  local byFloat = temper.map_constructor({ temper.pair_constructor("a", 1.5), temper.pair_constructor("b", 2.5) })
  local byLong = temper.map_constructor({ temper.pair_constructor("a", int64_1) })
  local byInt = temper.map_constructor({ temper.pair_constructor(1, 2) })
  ---@param a number
  ---@param x number
  ---@return number
  local function addD(a, x)
    return a + x
  end
  ---@param a2 integer
  ---@param x2 integer
  ---@return integer
  local function addI(a2, x2)
    return temper.int32_add(a2, x2)
  end
  ---@param a3 integer
  ---@param x3 integer
  ---@return integer
  local function addL(a3, x3)
    return a3 + x3
  end
  ---@param a4 integer
  ---@param b integer
  ---@return integer
  local function downL(a4, b)
    if a4 < b then
      return 1
    elseif a4 > b then
      return -1
    else
      return 0
    end
  end
  temper.log("accumulated " .. temper.float64_tostring(temper.listed_reducefrom(halves, 1.0, addD)) .. " " .. temper.listed_reducefrom(counts, 0, addI) .. " " .. temper.int64_tostring(temper.listed_reduce(longs, addL)) .. " " .. temper.float64_tostring(addD(1.0, 2.0)) .. " " .. addI(1, 2) .. " " .. temper.int64_tostring(addL(int64_1, int64_2)) .. " " .. temper.int64_tostring(temper.list_get(temper.listed_sorted(longs, downL), 0)) .. " " .. downL(int64_1, int64_2))
  local sunk = ""
  ---@param x4 number
  local function sinkD(x4)
    sunk = sunk .. " d" .. temper.float64_tostring(x4)
  end
  ---@param x5 integer
  local function sinkI(x5)
    sunk = sunk .. " i" .. x5
  end
  ---@param x6 integer
  local function sinkL(x6)
    sunk = sunk .. " l" .. temper.int64_tostring(x6)
  end
  ---@param k string
  ---@param v number
  local function seeD(k, v)
    sunk = sunk .. " " .. k .. temper.float64_tostring(v)
  end
  ---@param k2 integer
  ---@param v2 integer
  local function seeI(k2, v2)
    sunk = sunk .. " " .. k2 .. ":" .. v2
  end
  ---@param k3 string
  ---@param v3 integer
  local function seeL(k3, v3)
    sunk = sunk .. " " .. k3 .. temper.int64_tostring(v3)
  end
  do
    local length = temper.list_length(halves)
    local i = 0
    while i < length do
      local item = temper.list_get(halves, i)
      i = temper.int32_add(i, 1)
      sinkD(item)
    end
  end
  do
    local length = temper.list_length(counts)
    local i = 0
    while i < length do
      local item = temper.list_get(counts, i)
      i = temper.int32_add(i, 1)
      sinkI(item)
    end
  end
  do
    local length = temper.list_length(longs)
    local i = 0
    while i < length do
      local item = temper.list_get(longs, i)
      i = temper.int32_add(i, 1)
      sinkL(item)
    end
  end
  temper.mapped_foreach(byFloat, seeD)
  temper.mapped_foreach(byInt, seeI)
  temper.mapped_foreach(byLong, seeL)
  sinkD(9.5)
  sinkI(9)
  sinkL(int64_9)
  seeD("z", 0.5)
  seeI(7, 8)
  seeL("y", int64_4)
  temper.log("consumed" .. sunk)
  ---@param k4 number
  ---@param v4 number
  ---@return number
  local function mixD(k4, v4)
    return k4 * v4
  end
  ---@param k5 integer
  ---@param v5 integer
  ---@return integer
  local function mixI(k5, v5)
    return temper.int32_add(k5, v5)
  end
  ---@param k6 integer
  ---@param v6 integer
  ---@return integer
  local function mixL(k6, v6)
    return k6 - v6
  end
  ---@param k7 string
  ---@param v7 number
  ---@return number
  local function toD(k7, v7)
    return v7 * 2.0
  end
  ---@param k8 string
  ---@param v8 integer
  ---@return integer
  local function toI(k8, v8)
    return 7
  end
  ---@param k9 string
  ---@param v9 integer
  ---@return integer
  local function toL(k9, v9)
    return v9 + int64_1
  end
  temper.log("entries " .. temper.float64_tostring(mixD(2.0, 1.5)) .. " " .. mixI(1, 2) .. " " .. temper.int64_tostring(mixL(int64_5, int64_2)) .. " " .. temper.list_get(temper.mapped_tolistwith(byInt, mixI), 0) .. " " .. temper.float64_tostring(temper.list_get(temper.mapped_tolistwith(byFloat, toD), 1)) .. " " .. temper.list_get(temper.mapped_tolistwith(byLong, toI), 0) .. " " .. temper.int64_tostring(temper.list_get(temper.mapped_tolistwith(byLong, toL), 0)) .. " " .. temper.float64_tostring(toD("k", 1.0)) .. " " .. toI("k", int64_1) .. " " .. temper.int64_tostring(toL("k", int64_1)))
  ---@param x7 number
  ---@return number
  local function mDD(x7)
    return x7 * 2.0
  end
  ---@param x8 number
  ---@return integer
  local function mDI(x8)
    if temper.float_cmp(x8, 1.0) > 0 then
      return 1
    else
      return 0
    end
  end
  ---@param x9 number
  ---@return integer
  local function mDL(x9)
    return int64_2
  end
  ---@param x10 integer
  ---@return number
  local function mID(x10)
    return temper.int32_tofloat64(x10) * 0.25
  end
  ---@param x11 integer
  ---@return integer
  local function mII(x11)
    return temper.int32_mul(x11, 10)
  end
  ---@param x12 integer
  ---@return integer
  local function mIL(x12)
    return temper.int32_toint64(x12)
  end
  ---@param x13 integer
  ---@return number
  local function mLD(x13)
    return 0.25
  end
  ---@param x14 integer
  ---@return integer
  local function mLI(x14)
    return 4
  end
  ---@param x15 integer
  ---@return integer
  local function mLL(x15)
    return x15 * int64_3
  end
  ---@param x16 number
  ---@return string
  local function mDO(x16)
    return "d" .. temper.float64_tostring(x16)
  end
  ---@param x17 integer
  ---@return string
  local function mIO(x17)
    return "i" .. x17
  end
  ---@param x18 integer
  ---@return string
  local function mLO(x18)
    return "l" .. temper.int64_tostring(x18)
  end
  ---@param s string
  ---@return number
  local function mOD(s)
    return 1.0
  end
  ---@param s2 string
  ---@return integer
  local function mOI(s2)
    return 5
  end
  ---@param s3 string
  ---@return integer
  local function mOL(s3)
    return int64_9
  end
  temper.log("mapped " .. temper.float64_tostring(temper.list_get(temper.listed_map(halves, mDD), 1)) .. " " .. temper.list_get(temper.listed_map(halves, mDI), 1) .. " " .. temper.int64_tostring(temper.list_get(temper.listed_map(halves, mDL), 0)) .. " " .. temper.float64_tostring(temper.list_get(temper.listed_map(counts, mID), 0)) .. " " .. temper.list_get(temper.listed_map(counts, mII), 1) .. " " .. temper.int64_tostring(temper.list_get(temper.listed_map(counts, mIL), 2)) .. " " .. temper.float64_tostring(temper.list_get(temper.listed_map(longs, mLD), 0)) .. " " .. temper.list_get(temper.listed_map(longs, mLI), 0) .. " " .. temper.int64_tostring(temper.list_get(temper.listed_map(longs, mLL), 2)))
  temper.log("mapped " .. temper.list_get(temper.listed_map(halves, mDO), 0) .. " " .. temper.list_get(temper.listed_map(counts, mIO), 0) .. " " .. temper.list_get(temper.listed_map(longs, mLO), 0) .. " " .. temper.float64_tostring(temper.list_get(temper.listed_map({ "s" }, mOD), 0)) .. " " .. temper.list_get(temper.listed_map({ "s" }, mOI), 0) .. " " .. temper.int64_tostring(temper.list_get(temper.listed_map({ "s" }, mOL), 0)))
  temper.log("mapped " .. temper.float64_tostring(mDD(1.0)) .. " " .. mDI(0.5) .. " " .. temper.int64_tostring(mDL(0.5)) .. " " .. temper.float64_tostring(mID(2)) .. " " .. mII(2) .. " " .. temper.int64_tostring(mIL(2)) .. " " .. temper.float64_tostring(mLD(int64_1)) .. " " .. mLI(int64_1) .. " " .. temper.int64_tostring(mLL(int64_2)) .. " " .. mDO(1.5) .. " " .. mIO(2) .. " " .. mLO(int64_3) .. " " .. temper.float64_tostring(mOD("s")) .. " " .. mOI("s") .. " " .. temper.int64_tostring(mOL("s")))
  ---@param x19 number
  ---@return boolean
  local function pD(x19)
    return temper.float_cmp(x19, 1.0) < 0
  end
  ---@param x20 integer
  ---@return boolean
  local function pI(x20)
    return x20 > 1
  end
  ---@param n integer
  ---@return boolean
  local function pL(n)
    return n > int64_1
  end
  ---@return boolean
  local function sB()
    return true
  end
  ---@return number
  local function sD()
    return 0.5
  end
  ---@return integer
  local function sI()
    return 3
  end
  ---@return integer
  local function sL()
    return int64_7
  end
  local maybeL = pL
  local noL = temper.null
  temper.log("tested " .. temper.list_length(temper.listed_filter(halves, pD)) .. " " .. temper.list_length(temper.listed_filter(counts, pI)) .. " " .. temper.list_length(temper.listed_filter(longs, pL)) .. " " .. tostring(pD(0.5)) .. " " .. tostring(pI(1)) .. " " .. tostring(pL(int64_2)) .. " " .. tostring(sB()) .. " " .. temper.float64_tostring(sD()) .. " " .. sI() .. " " .. temper.int64_tostring(sL()) .. " " .. temper.list_length(temper.listed_filter(longs, temper.is_null(maybeL) and function(n2) return true end or (maybeL --[[@as fun(arg0: integer): boolean]]))) .. " " .. temper.list_length(temper.listed_filter(longs, temper.is_null(noL) and function(n3) return true end or (noL --[[@as fun(arg0: integer): boolean]]))))
end

local counter = makeCounter(10)
counter()
temper.log("count " .. counter())
local other = makeCounter(0)
temper.log("other " .. other() .. " count " .. counter())
local addTwo = twice(addOne)
temper.log("twice " .. addTwo(5) .. " " .. applyTo(addOne, 1))
temper.log("triple " .. applyTo(Scaler.triple, 4) .. " " .. twice(Scaler.triple)(2))
ns = { 5, 2, 8, 1, 4 }
local doubled = temper.listed_map(ns, function(n) return temper.int32_mul(n, 2) end)
local big = temper.listed_filter(doubled, function(n) return n > 4 end)
temper.log(temper.listed_join(big, ", ", function(n) return tostring(n) end))
local order = temper.listed_sorted(ns, function(a, b) return temper.int32_sub(a, b) end)
temper.log(temper.listed_join(order, " ", function(n) return tostring(n) end))
local total = 0
do
  local length = temper.list_length(ns)
  local i2 = 0
  while i2 < length do
    local n = temper.list_get(ns, i2)
    i2 = temper.int32_add(i2, 1)
    total = temper.int32_add(total, n)
  end
end
temper.log("total " .. total)
local button = Button("hits", makeCounter(0))
button:press()
temper.log(button:press())
local makers = temper.listbuilder_constructor()
do
  local i = 0
  while i < 3 do
    local k = temper.int32_mul(i, 10)
    temper.listbuilder_add(makers, function() return k end)
    i = temper.int32_add(i, 1)
  end
end
temper.log(temper.listed_join(makers, " ", function(c) return tostring(c()) end))

local function fn8()
  local fs = temper.listbuilder_constructor()
  do
    local i = 0
    while i < 3 do
      local j = temper.int32_mul(i, 10)
      temper.listbuilder_add(fs, function() return j end)
      temper.yield()
      temper.listbuilder_add(fs, function() return temper.int32_add(j, 1) end)
      i = temper.int32_add(i, 1)
    end
  end
  temper.log(temper.listed_join(fs, " ", function(c) return tostring(c()) end))
  temper.yield()
end

drive(5, temper.adapt_generator_fn(fn8))
temper.log("sum " .. sumFrom(ns, 4) .. " doubles " .. doubles("bookkeeper"))
temper.log("climb " .. climb(0) .. " " .. climb(1))
local even = parity(10)
local esc = escaping(4)
esc()
local step = Countdown(9):stepper()
step()
temper.log("escaped " .. even(4) .. " " .. even(3) .. " " .. esc() .. " " .. step())
local gate = Gate()
temper.log("gate " .. tostring(gate:allows(0)) .. " " .. gate:passed(4))
gate.check = function(x) return temper.int32_sub(x, 1) end
temper.log("gate " .. tostring(gate:allows(1)) .. " " .. tostring(gate:allows(2)) .. " " .. gate:passed(4))
local none = gate:allows(0) and 3 or temper.null
temper.log(tostring(stringIsPalindrome("step on no pets")) .. " " .. tostring(stringIsPalindrome("steps")))
temper.log(intOrZero(none) .. " " .. listFirstOr({ 4, 5 }, 0) .. " " .. listFirstOr({ "x" }, "-"))
temper.log(stringPadded("ab", 2) .. " " .. stringPadded("ab", 1, "*"))
temper.log(gate:passed(4) .. " " .. gatePassed(gate, "gate"))
local tags = temper.listed_map(ns, function(n) return "<" .. n .. ">" end)
local digits = temper.listed_reducefrom(ns, "", function(s, n) return s .. n end)
named = temper.map_constructor({ temper.pair_constructor("a", 1), temper.pair_constructor("b", 2) })
local entries = temper.mapped_tolistwith(named, function(k, v) return k .. "=" .. v end)
temper.log(temper.list_get(tags, 0) .. temper.list_get(tags, 4) .. " " .. digits .. " " .. temper.listed_join(entries, ",", function(e) return e end))
local hashed = listFirstThrough({ 3 }, function(n) return "#" .. n end)
local bumped = listFirstThrough({ 3 }, function(n) return temper.int32_add(n, 1) end)
temper.log(hashed .. " " .. bumped .. " " .. listFirstOr({ 4, 5 }, 0))
local viaStep = addTwo
local backToOp = viaStep
local stepRef = addOne
local mapping = stepRef
local explicit = viaStep
temper.log("converted " .. viaStep(1) .. " " .. backToOp(2) .. " " .. applyTo(stepRef, 4) .. " " .. mapping(5) .. " " .. explicit(6))
local odd = kept(ns, function(n) return temper.int32_mod(n, 2) == 1 end)
local down = ordered(ns, function(a, b) return temper.int32_sub(b, a) end)
local sum = summed(ns, function(a, n) return temper.int32_add(a, n) end)
local pairs_ = shown(named, function(k, v) return k .. v end)
local reversed = backwards
local viaOrder = reversed
local back = ordered(ns, viaOrder)
local widened = function(x) return orZero(x) end
local maybeRef = function(n) return addOne(n) end
local f = widened
local maybeVal = function(n) return f(n) end
seen = ""

---@param k string
---@param v integer
local function fn23(k, v)
  seen = seen .. k
end

visited(named, fn23)
temper.log("roles " .. temper.listed_join(odd, ",", function(n) return tostring(n) end) .. " " .. temper.list_get(down, 0) .. " " .. sum .. " " .. temper.listed_join(pairs_, ",", function(e) return e end) .. " " .. seen .. " " .. viaOrder(1, 2) .. " " .. temper.list_get(back, 0))
temper.log("adapted " .. orZero(4) .. " " .. orLess(maybeRef, 1) .. " " .. orLess(maybeVal, 2))
primitiveRoles()
local positive = function(x) return x > 0 end
local doubler = function(x) return temper.int32_mul(x, 2) end
consumed = 0

---@param n integer
local function fn28(n)
  consumed = temper.int32_add(consumed, n)
end

local consume = fn28
local maybeDouble = positive(1) and doubler or temper.null
if not temper.is_null(maybeDouble) then
  temper.log("module " .. tostring(positive(2)) .. " " .. doubler(3) .. " " .. (maybeDouble --[[@as functions.IntOp]])(4) .. " " .. (maybeDouble --[[@as functions.IntOp]])(5))
end
consume(1)
consume(2)
local shownAs = function(n) return "n" .. n end
local plusOne = addOne
local cmp = function(a, b) return temper.int32_sub(a, b) end
temper.log("applied " .. tostring(positive(-1)) .. " " .. doubler(6) .. " " .. consumed .. " " .. shownAs(7) .. " " .. applied(plusOne, 8) .. " " .. plusOne(9) .. " " .. cmp(1, 2) .. " " .. tostring(tinyOrNot(function(x) return temper.float_cmp(x, 1.0) < 0 end)))
tallyNow = Tally(1)
local receiver = tallyNow
local boundEarly = function() return receiver:get() end
tallies = 0
local receiver2 = nextTally()
local fromNext = function() return receiver2:get() end
retally()
temper.log("bound " .. boundEarly() .. " " .. tallyNow:get() .. " " .. boundLocal() .. " " .. tallies .. " " .. fromNext() .. " " .. fromNext() .. " " .. tallies)
module.earlyFactorial = factorialOf(5)
temper.log("declared " .. module.earlyFactorial .. " " .. module.halfOf(9) .. " " .. applyTo(module.halfOf, 7) .. " " .. twice(factorialOf)(3) .. " " .. module.untypedLocal())
module.solvedShown = temper.listed_map({ 1, 22 }, function(n) return tostring(n) end)
module.marked = temper.listed_map({ 3, 4 }, function(x) return x .. "!" end)
temper.log("solved " .. temper.list_get(module.solvedShown, 1) .. " " .. module.solvedLocal() .. " " .. temper.list_get(module.marked, 0))
module.selfCalled = function(n) return n <= 0 or not module.selfCalled(temper.int32_sub(n, 1)) end
module.oddAtTop = function(n) return n ~= 0 and module.evenAtTop(temper.int32_sub(n, 1)) end
module.evenAtTop = function(n) return n == 0 or module.oddAtTop(temper.int32_sub(n, 1)) end
temper.log("itself " .. tostring(module.selfCalled(4)) .. " " .. tostring(module.selfCalled(3)) .. " " .. tostring(module.evenAtTop(4)) .. " " .. tostring(module.oddAtTop(3)) .. " " .. module.selfReferring())
module.picked = module.checkOf(temper.null)(6) and function(n) return n < 0 end or function(n) return n > 0 end
module.sameLiteral = module.same(function(x) return temper.int32_add(x, 2) end)
module.sameRef = module.same(addOne)
temper.log("branches " .. tostring(module.checkOf(temper.null)(6)) .. " " .. tostring(module.checkOf(module.selfCalled)(3)) .. " " .. tostring(module.picked(-1)) .. " " .. module.sameLiteral(1) .. " " .. module.sameRef(1) .. " " .. tostring(module.pickedHere(false)))
module.climber = module.Climber(3)
temper.log("this " .. module.climber:evens() .. " " .. module.climber:odds(1) .. " " .. module.climber:ping(3))
module.voided = 0

---@param n integer
local function fn42(n)
  module.voided = temper.int32_add(module.voided, n)
end

module.pureLast = fn42

---@param s string
local function fn43(s)
end

module.compared = fn43

---@param k string
---@param v integer
local function fn44(k, v)
end

module.emptyKey = fn44
module.calledLast = function(n) module.bumpedBy(n) end

---@param n integer
local function fn46(n)
  if n > 0 then
    module.bumpedBy(n)
  end
end

module.shortCut = fn46

---@param n integer
local function fn47(n)
  if n > 0 then
    module.bumpedBy(n)
  end
end

module.branchedLast = fn47
module.pureLast(1)
module.compared("x")
module.emptyKey("", 1)
module.calledLast(10)
module.shortCut(-1)
module.shortCut(100)
module.branchedLast(1000)
do
  local list = { 1, 2 }
  local length2 = temper.list_length(list)
  local i3 = 0
  while i3 < length2 do
    local n2 = temper.list_get(list, i3)
    i3 = temper.int32_add(i3, 1)
  end
end
do
  local list2 = { 20000, 0 }
  local length3 = temper.list_length(list2)
  local i4 = 0
  while i4 < length3 do
    local n3 = temper.list_get(list2, i4)
    i4 = temper.int32_add(i4, 1)
    module.bumpedBy(n3)
  end
end
temper.log("voided " .. module.voided)
module.anyPositive = positive
module.mixed = { positive, 1, "two", doubler }
module.anyMap = temper.map_constructor({ temper.pair_constructor("p", module.anyPositive) })
module.maybeAny = maybeDouble
module.maybeInt = positive(2) and 3 or temper.null
module.maybeAnyInt = module.maybeInt
temper.log("any " .. temper.list_length(module.mixed) .. " " .. temper.mapped_length(module.anyMap) .. " " .. tostring(not temper.is_null(module.maybeAny)) .. " " .. tostring(not temper.is_null(module.maybeAnyInt)))

---@param s string
---@return integer
local function fn48(s)
  if s == "abc" then
    return 3
  else
    return 0
  end
end

module.flip = fn48
module.tag = function(x) return temper.int32_add(x, 1) end
module.namer = function(d) return "<" .. d.name .. ">" end
module.shownInt = function(i) return tostring(i) end
temper.log("shapes " .. module.flipped(module.flip) .. " " .. module.tagged(module.tag) .. " " .. module.tagged(function(x) return temper.int32_mul(x, 5) end) .. " " .. module.TagBox():run(module.tag) .. " " .. module.nameWith(module.namer, module.Dog("rex")) .. " " .. module.shownInt(5))
module.specialized()

return { halfOf = module.halfOf }
