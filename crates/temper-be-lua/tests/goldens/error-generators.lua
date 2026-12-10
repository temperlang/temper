local temper = require("temper-core")

---@type temper.PromiseBuilder
local ready

---@class error-generators.ErrorGeneratorsError
---@field message string
---@field cause any

---@class error-generators.ErrorGeneratorsError.type: temper.Type
local ErrorGeneratorsError = temper.error_type("error-generators.ErrorGeneratorsError")

---@class error-generators.TooBig: error-generators.ErrorGeneratorsError
---@field n integer
---@field message string

---@class error-generators.TooBig.type: temper.Type
---@operator call: error-generators.TooBig
local TooBig = temper.type("error-generators.TooBig", ErrorGeneratorsError)

---@param this error-generators.TooBig
---@param n integer
function TooBig.constructor(this, n)
  this.n = n
end

---@param this error-generators.TooBig
---@return string
function TooBig.get.message(this)
  return "too big (n: " .. this.n .. ")"
end

---@generic T
---@param make fun(): temper.Generator
---@return temper.Generator
local function generated(make)
  return make()
end

---@generic T
---@param make fun(): temper.Generator
---@return temper.Generator
local function safely(make)
  return make()
end

---@param e any
---@return string
local function why(e)
  local mine = temper.instance_of(e, TooBig) and "too big " .. (e --[[@as error-generators.TooBig]]).n or temper.error_message(e)
  local cause = temper.error_cause(e)
  if temper.is_null(cause) then
    return mine
  else
    return mine .. ": " .. why(cause --[[@as any]])
  end
end

---@param g temper.Generator
---@param n integer
---@return string
local function take(g, n)
  local taken = temper.listbuilder_constructor()
  while temper.listbuilder_length(taken) < n do
    ---@type table
    local r
    local failed = false
    ---@type temper.BrokenGenerator|temper.Null
    local caught = temper.null
    ---@type table|temper.Null
    local held = temper.null
    local t, failure = temper.catch(function()
      held = { temper.generator_next(g) }
    end, temper.BrokenGenerator)
    if not t then
      caught = failure
      failed = true
    end
    if failed then
      local e = caught --[[@as temper.BrokenGenerator]]
      return temper.listed_join(taken, " ", function(s) return s end) .. " " .. why(e)
    else
      r = held --[[@as table]]
    end
    if r[1] ~= nil then
      temper.listbuilder_add(taken, tostring((r --[[@as table]])[2]))
    else
      temper.listbuilder_add(taken, "done")
      break
    end
  end
  return temper.listed_join(taken, " ", function(s2) return s2 end)
end

---@param limit integer
---@return temper.Generator
local function upTo(limit)
  local function fn()
    local t, caught = temper.catch(function()
      do
        local i = 1
        while true do
          if i > limit then
            error(TooBig(i))
          end
          temper.yield(i)
          i = temper.int32_add(i, 1)
        end
      end
    end, TooBig)
    if not t then
      error(temper.with_cause(temper.brokengenerator_constructor(), caught))
    end
  end
  return generated(temper.adapt_generator_fn(fn))
end

---@param n integer
---@param limit integer
---@return integer
local function checked(n, limit)
  if n > limit then
    error(TooBig(n))
  end
  return n
end

---@param limit integer
---@return temper.Generator
local function squares(limit)
  local function fn()
    local t_1, caught = temper.catch(function()
      do
        ---@type integer
        local t
        if not temper.catch(function()
          t = checked(50, limit)
        end, TooBig) then
          t = 0
        end
        temper.yield(t)
        local i = 1
        while true do
          temper.yield(checked(temper.int32_mul(i, i), limit))
          i = temper.int32_add(i, 1)
        end
      end
    end, TooBig)
    if not t_1 then
      error(temper.with_cause(temper.brokengenerator_constructor(), caught))
    end
  end
  return generated(temper.adapt_generator_fn(fn))
end

---@param n integer
---@return temper.Generator
local function count(n)
  local function fn()
    do
      local i = 1
      while i <= n do
        temper.yield(i)
        i = temper.int32_add(i, 1)
      end
    end
  end
  return safely(temper.adapt_generator_fn(fn))
end

---@param r table
---@return string
local function shown(r)
  if r[1] ~= nil then
    return tostring((r --[[@as table]])[2])
  else
    return "done"
  end
end

---@param g temper.Generator
---@return string
local function firstTwo(g)
  local a = shown({ temper.generator_next(g) })
  ---@type string
  local b
  if not temper.catch(function()
    b = shown({ temper.generator_next(g) })
  end, temper.BrokenGenerator) then
    b = "failed"
  end
  return a .. " " .. b
end

---@param inner temper.Generator
---@return temper.Generator
local function doubled(inner)
  local function fn()
    local t, caught = temper.catch(function()
      while true do
        local r = { temper.generator_next(inner) }
        if r[1] ~= nil then
          temper.yield(temper.int32_mul((r --[[@as table]])[2], 2))
        else
          break
        end
      end
    end, temper.BrokenGenerator)
    if not t then
      error(temper.with_cause(temper.brokengenerator_constructor(), caught))
    end
  end
  return generated(temper.adapt_generator_fn(fn))
end

---@class error-generators.Late: error-generators.ErrorGeneratorsError
---@field message string

---@class error-generators.Late.type: temper.Type
---@operator call: error-generators.Late
local Late = temper.type("error-generators.Late", ErrorGeneratorsError)

---@param this error-generators.Late
function Late.constructor(this)
end

---@param this error-generators.Late
---@return string
function Late.get.message(this)
  return "late"
end

---@param n integer
---@return integer
local function tooBig(n)
  error(TooBig(n))
end

temper.log(take(upTo(3), 9))
local one = upTo(1)
temper.log(take(one, 9))
temper.log(take(one, 9))
temper.log(take(squares(10), 9))
temper.log(take(count(2), 9))

local function fn()
  temper.yield(5)
end

temper.log(take(generated(temper.adapt_generator_fn(fn)), 9))
temper.log(firstTwo(count(1)))
temper.log(take(doubled(upTo(2)), 9))
temper.log(take(doubled(count(2)), 9))
ready = temper.promisebuilder_constructor()

local function fn2()
  local t_1, e2 = temper.catch(function()
    local t, e = temper.catch(function()
      tooBig(16)
    end, TooBig)
    if not t then
      if not temper.catch(function()
        temper.promisebuilder_promise(ready):await()
      end, temper.BrokenPromise) then
      end
      error(temper.with_cause(Late(), e))
    end
  end, Late)
  if not t_1 then
    temper.log("awaited: " .. why(e2))
  end
end

temper.async(temper.adapt_generator_fn(fn2))
temper.promisebuilder_complete(ready, 1)

return {}
