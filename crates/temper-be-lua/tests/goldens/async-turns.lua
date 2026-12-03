local temper = require("temper-core")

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

local t = ticks(2, function(i) temper.log("tick " .. i) end)
temper.generator_next(t)
temper.generator_next(t)
temper.generator_next(t)
local passed = passing({ 1, 2, 3 }, function(i) return i ~= 2 end)
temper.log("passing " .. temper.list_length(passed))
temper.log("fibonacci " .. shown(take(fibonacci(), 10)))
temper.log("collatz " .. shown(take(collatz(6), 100)))
local fib = fibonacci()
take(fib, 5)
temper.log("then " .. shown(take(fib, 3)))
c = Counter()
gateA = temper.promisebuilder_constructor()
gateB = temper.promisebuilder_constructor()

local function fn3()
  c:bump("A", 10000)
  ---@type integer
  local k
  if not temper.pcall(function()
    k = temper.promisebuilder_promise(gateA):await()
  end) then
    k = -1
  end
  c:bump("A" .. k, 10000)
end

temper.async(temper.adapt_generator_fn(fn3))

local function fn4()
  c:bump("B", 10000)
  ---@type integer
  local k
  if not temper.pcall(function()
    k = temper.promisebuilder_promise(gateB):await()
  end) then
    k = -1
  end
  c:bump("B" .. k, 10000)
end

temper.async(temper.adapt_generator_fn(fn4))

local function fn5()
  temper.log("opener: calling complete")
  temper.promisebuilder_complete(gateA, 1)
  temper.promisebuilder_complete(gateB, 2)
  temper.log("opener: complete returned")
end

temper.async(temper.adapt_generator_fn(fn5))

return {
  later = later,
  ticks = ticks,
  passing = passing,
  fibonacci = fibonacci,
  collatz = collatz,
}
