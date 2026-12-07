local temper = require("temper-core")
local int64_3 = temper.int64_constructor(3)
local int64_2 = temper.int64_constructor(2)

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
---@type fun(arg0: integer): boolean
local selfCalled
---@type fun(arg0: integer): boolean
local oddAtTop
---@type fun(arg0: integer): boolean
local evenAtTop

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
local function halfOf(x)
  return temper.int32_div(x, 2)
end

---@return integer
local function untypedLocal()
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
local function solvedLocal()
  local doubled = temper.listed_map({ 1, 2, 3 }, function(n) return temper.int32_mul(n, 2) end)
  return temper.list_get(doubled, 2)
end

---@alias functions.Wide fun(a1: integer, a2: integer, a3: integer, a4: integer, a5: integer, a6: integer, a7: integer, a8: integer, a9: integer, a10: integer, a11: integer, a12: integer, a13: integer, a14: integer, a15: integer, a16: integer, a17: integer): integer

---@return string
local function selfReferring()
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
local function checkOf(maybe)
  return temper.is_null(maybe) and function(n) return n > 5 end or (maybe --[[@as fun(arg0: integer): boolean]])
end

---@generic T
---@param x T
---@return T
local function same(x)
  return x
end

---@param c boolean
---@return boolean
local function pickedHere(c)
  local held = c and function(n) return n < 0 end or function(n2) return n2 > 0 end
  return held(-1)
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
local earlyFactorial = factorialOf(5)
temper.log("declared " .. earlyFactorial .. " " .. halfOf(9) .. " " .. applyTo(halfOf, 7) .. " " .. twice(factorialOf)(3) .. " " .. untypedLocal())
local solvedShown = temper.listed_map({ 1, 22 }, function(n) return tostring(n) end)
local marked = temper.listed_map({ 3, 4 }, function(x) return x .. "!" end)
local wideSum = function(a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17) return temper.int32_add(temper.int32_add(temper.int32_add(temper.int32_add(temper.int32_add(temper.int32_add(temper.int32_add(temper.int32_add(temper.int32_add(temper.int32_add(temper.int32_add(temper.int32_add(temper.int32_add(temper.int32_add(temper.int32_add(temper.int32_add(a1, a2), a3), a4), a5), a6), a7), a8), a9), a10), a11), a12), a13), a14), a15), a16), a17) end
temper.log("solved " .. temper.list_get(solvedShown, 1) .. " " .. solvedLocal() .. " " .. temper.list_get(marked, 0) .. " " .. wideSum(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17))
selfCalled = function(n) return n <= 0 or not selfCalled(temper.int32_sub(n, 1)) end
oddAtTop = function(n) return n ~= 0 and evenAtTop(temper.int32_sub(n, 1)) end
evenAtTop = function(n) return n == 0 or oddAtTop(temper.int32_sub(n, 1)) end
temper.log("itself " .. tostring(selfCalled(4)) .. " " .. tostring(selfCalled(3)) .. " " .. tostring(evenAtTop(4)) .. " " .. tostring(oddAtTop(3)) .. " " .. selfReferring())
local picked = checkOf(temper.null)(6) and function(n) return n < 0 end or function(n) return n > 0 end
local sameLiteral = same(function(x) return temper.int32_add(x, 2) end)
local sameRef = same(addOne)
temper.log("branches " .. tostring(checkOf(temper.null)(6)) .. " " .. tostring(checkOf(selfCalled)(3)) .. " " .. tostring(picked(-1)) .. " " .. sameLiteral(1) .. " " .. sameRef(1) .. " " .. tostring(pickedHere(false)))

return { halfOf = halfOf, wideSum = wideSum }
