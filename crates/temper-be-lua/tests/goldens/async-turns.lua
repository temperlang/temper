local temper = require("temper-core")

---@type integer
local total
---@type async-turns.Counter
local c
---@type temper.PromiseBuilder
local gateA
---@type temper.PromiseBuilder
local gateB

---@param n integer
---@return temper.Promise
local function later(n)
  local pb = temper.promisebuilder_constructor()
  local function fn()
    temper.promisebuilder_complete(pb, temper.int32_mul(n, 2))
  end
  temper.async(temper.adapt_generator_fn(fn))
  return temper.promisebuilder_promise(pb)
end

---@alias async-turns.Tick fun(i: integer)

---@generic T
---@param make fun(): temper.Generator
---@return temper.Generator
local function generated(make)
  return make()
end

---@param n integer
---@param each async-turns.Tick
---@return temper.Generator
local function ticks(n, each)
  local function fn()
    do
      local i = 0
      while i < n do
        each(i)
        temper.yield()
        i = temper.int32_add(i, 1)
      end
    end
  end
  return generated(temper.adapt_generator_fn(fn))
end

---@param items integer[]
---@param test fun(arg0: integer): boolean
---@return integer[]
local function passing(items, test)
  return temper.listed_filter(items, test)
end

---@param items integer[]
---@param test (fun(arg0: integer): boolean)|temper.Null
---@return integer[]
local function keptOr(items, test)
  if not temper.is_null(test) then
    return temper.listed_filter(items, test --[[@as fun(arg0: integer): boolean]])
  else
    return items
  end
end

---@param items integer[]
---@param order fun(arg0: integer, arg1: integer): integer
---@return integer[]
local function orderedBy(items, order)
  return temper.listed_sorted(items, order)
end

---@generic TIn
---@generic TOut
---@param items TIn[]
---@param f fun(arg0: TIn): TOut
---@return TOut[]
local function mappedAll(items, f)
  return temper.listed_map(items, f)
end

---@param n integer
---@return fun(arg0: integer): boolean
local function above(n)
  return function(i) return i > n end
end

---@class async-turns.HalveError
---@field message string
---@field cause any

---@class async-turns.HalveError.type: temper.Type
local HalveError = temper.error_type("async-turns.HalveError")

---@class async-turns.Odd: async-turns.HalveError
---@field n integer
---@field message string

---@class async-turns.Odd.type: temper.Type
---@operator call: async-turns.Odd
local Odd = temper.type("async-turns.Odd", HalveError)

---@param this async-turns.Odd
---@param n integer
function Odd.constructor(this, n)
  this.n = n
end

---@param this async-turns.Odd
---@return string
function Odd.get.message(this)
  return "odd (n: " .. this.n .. ")"
end

---@alias async-turns.Risky fun(n: integer): integer

---@param f async-turns.Risky
---@param n integer
---@return integer
local function guarded(f, n)
  ---@type integer
  local t_1
  if not temper.catch(function()
    t_1 = f(n)
  end, Odd) then
    t_1 = -1
  end
  return t_1
end

---@alias async-turns.Wide fun(a1: integer, a2: integer, a3: integer, a4: integer, a5: integer, a6: integer, a7: integer, a8: integer, a9: integer, a10: integer, a11: integer, a12: integer, a13: integer, a14: integer, a15: integer, a16: integer, a17: integer): integer

---@param f async-turns.Wide
---@return integer
local function wideApplied(f)
  return f(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17)
end

---@param items integer[]
---@param f fun(arg0: integer)
local function eachOf(items, f)
  do
    local length = temper.list_length(items)
    local i = 0
    while i < length do
      local item = temper.list_get(items, i)
      i = temper.int32_add(i, 1)
      f(item)
    end
  end
end

---@class async-turns.Scaled
---@field factor integer
---@field adjust fun(arg0: integer): integer
---@field applied fun(self: async-turns.Scaled, f: fun(arg0: integer): integer): integer

---@class async-turns.Scaled.type: temper.Type
---@operator call: async-turns.Scaled
local Scaled = temper.type("async-turns.Scaled")

---@param this async-turns.Scaled
---@param factor integer
---@param adjust fun(arg0: integer): integer
function Scaled.constructor(this, factor, adjust)
  this.factor = factor
  this.adjust = adjust
end

---@param this async-turns.Scaled
---@param f fun(arg0: integer): integer
---@return integer
function Scaled.methods.applied(this, f)
  local a = this.adjust
  return a(f(this.factor))
end

---@alias async-turns.Filtering fun(items: integer[], test: fun(arg0: integer): boolean): integer[]

---@param f async-turns.Filtering
---@param test fun(arg0: integer): boolean
---@return integer[]
local function filteredBy(f, test)
  return f({ 1, 2, 3 }, test)
end

---@generic T
---@param start integer
---@param make fun(arg0: integer): temper.Generator
---@return temper.Generator
local function startedAt(start, make)
  return make(start)
end

---@return temper.Generator
local function fibonacci()
  local function fn()
    local a = 0
    local b = 1
    while true do
      temper.yield(a)
      local next_ = temper.int32_add(a, b)
      a = b
      b = next_
    end
  end
  return generated(temper.adapt_generator_fn(fn))
end

---@param start integer
---@return temper.Generator
local function collatz(start)
  ---@param first integer
  local function fn(first)
    local n = first
    while true do
      temper.yield(n)
      if n == 1 then
        break
      end
      if temper.int32_mod(n, 2) == 0 then
        n = temper.int32_div(n, 2)
      else
        n = temper.int32_add(temper.int32_mul(3, n), 1)
      end
    end
  end
  return startedAt(start, temper.adapt_generator_fn(fn))
end

---@param g temper.Generator
---@param n integer
---@return integer[]
local function take(g, n)
  local taken = temper.listbuilder_constructor()
  while temper.listbuilder_length(taken) < n do
    local r = { temper.generator_next(g) }
    if r[1] ~= nil then
      temper.listbuilder_add(taken, (r --[[@as table]])[2])
    else
      break
    end
  end
  return temper.listbuilder_tolist(taken)
end

---@param ints integer[]
---@return string
local function shown(ints)
  return temper.listed_join(ints, " ", function(i) return tostring(i) end)
end

---@class async-turns.Counter
---@field n integer
---@field bump fun(self: async-turns.Counter, tag: string, times: integer)

---@class async-turns.Counter.type: temper.Type
---@operator call: async-turns.Counter
local Counter = temper.type("async-turns.Counter")

---@param this async-turns.Counter
function Counter.constructor(this)
  this.n = 0
end

---@param this async-turns.Counter
---@param tag string
---@param times integer
function Counter.methods.bump(this, tag, times)
  temper.log(tag .. " start")
  do
    local i = 0
    while i < times do
      local before = this.n
      this.n = temper.int32_add(before, 1)
      i = temper.int32_add(i, 1)
    end
  end
  temper.log(tag .. " done n=" .. this.n)
end

---@param n integer
---@return integer
local function halve(n)
  if temper.int32_mod(n, 2) ~= 0 then
    error(Odd(n))
  end
  return temper.int32_div(n, 2)
end

local t = ticks(2, function(i) temper.log("tick " .. i) end)
temper.generator_next(t)
temper.generator_next(t)
temper.generator_next(t)
local passed = passing({ 1, 2, 3 }, function(i) return i ~= 2 end)
temper.log("passing " .. temper.list_length(passed))
local wideSum = function(a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17) return temper.int32_add(temper.int32_add(temper.int32_add(temper.int32_add(temper.int32_add(temper.int32_add(temper.int32_add(temper.int32_add(temper.int32_add(temper.int32_add(temper.int32_add(temper.int32_add(temper.int32_add(temper.int32_add(temper.int32_add(temper.int32_add(a1, a2), a3), a4), a5), a6), a7), a8), a9), a10), a11), a12), a13), a14), a15), a16), a17) end

---@param n integer
---@return integer
local function fn4(n)
  if n > 0 then
    return temper.int32_mul(n, 2)
  else
    error(Odd(n))
  end
end

local risky = fn4
local down = orderedBy({ 2, 3, 1 }, function(a, b) return temper.int32_sub(b, a) end)
local tagged = mappedAll({ 1, 2 }, function(i) return "#" .. i end)
temper.log("shapes " .. temper.list_length(keptOr({ 1, 2, 3 }, temper.null)) .. " " .. temper.list_length(keptOr({ 1, 2, 3 }, above(1))) .. " " .. temper.list_get(down, 0) .. " " .. temper.list_get(tagged, 1) .. " " .. guarded(risky, 0) .. " " .. guarded(risky, 4) .. " " .. wideApplied(wideSum))
local big = above(1)
total = 0

---@param i integer
local function fn7(i)
  total = temper.int32_add(total, i)
end

eachOf(filteredBy(passing, big), fn7)
local scaled = Scaled(3, function(n) return temper.int32_add(n, 1) end)
temper.log("plain " .. scaled:applied(function(n) return temper.int32_mul(n, 2) end) .. " " .. total)
temper.log("fibonacci " .. shown(take(fibonacci(), 10)))
temper.log("collatz " .. shown(take(collatz(6), 100)))
local fib = fibonacci()
take(fib, 5)
temper.log("then " .. shown(take(fib, 3)))
c = Counter()
gateA = temper.promisebuilder_constructor()
gateB = temper.promisebuilder_constructor()

local function fn10()
  c:bump("A", 10000)
  ---@type integer
  local k
  if not temper.catch(function()
    k = temper.promisebuilder_promise(gateA):await()
  end, temper.BrokenPromise) then
    k = -1
  end
  c:bump("A" .. k, 10000)
end

temper.async(temper.adapt_generator_fn(fn10))

local function fn11()
  c:bump("B", 10000)
  ---@type integer
  local k
  if not temper.catch(function()
    k = temper.promisebuilder_promise(gateB):await()
  end, temper.BrokenPromise) then
    k = -1
  end
  c:bump("B" .. k, 10000)
end

temper.async(temper.adapt_generator_fn(fn11))

local function fn12()
  temper.log("opener: calling complete")
  temper.promisebuilder_complete(gateA, 1)
  temper.promisebuilder_complete(gateB, 2)
  temper.log("opener: complete returned")
end

temper.async(temper.adapt_generator_fn(fn12))

return {
  later = later,
  ticks = ticks,
  passing = passing,
  keptOr = keptOr,
  orderedBy = orderedBy,
  mappedAll = mappedAll,
  above = above,
  HalveError = HalveError,
  Odd = Odd,
  guarded = guarded,
  wideSum = wideSum,
  wideApplied = wideApplied,
  eachOf = eachOf,
  Scaled = Scaled,
  fibonacci = fibonacci,
  collatz = collatz,
  halve = halve,
}
