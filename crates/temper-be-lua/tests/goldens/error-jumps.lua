local temper = require("temper-core")

---@class error-jumps.ErrorJumpsError
---@field message string
---@field cause any

---@class error-jumps.ErrorJumpsError.type: temper.Type
local ErrorJumpsError = temper.error_type("error-jumps.ErrorJumpsError")

---@class error-jumps.NotFound: error-jumps.ErrorJumpsError
---@field key string
---@field message string

---@class error-jumps.NotFound.type: temper.Type
---@operator call: error-jumps.NotFound
local NotFound = temper.type("error-jumps.NotFound", ErrorJumpsError)

---@param this error-jumps.NotFound
---@param key string
function NotFound.constructor(this, key)
  this.key = key
end

---@param this error-jumps.NotFound
---@return string
function NotFound.get.message(this)
  return "not found (key: " .. this.key .. ")"
end

---@param key string
---@return integer
local function lookup(key)
  if key == "a" then
    return 1
  end
  error(NotFound(key))
end

---@param keys string[]
---@return string
local function scan(keys)
  local out = ""
  do
    local length = temper.list_length(keys)
    local i = 0
    while i < length do
      local k = temper.list_get(keys, i)
      i = temper.int32_add(i, 1)
      local t, t_1, t_2 = temper.catch(function()
        if k == "stop" then
          return "break", "flow"
        end
        out = out .. lookup(k)
      end, NotFound)
      if not t then
        local e = t_1
        out = out .. "!" .. e.key
      elseif t_1 == "break" then
        break
      end
    end
  end
  return out
end

---@class error-jumps.TooBig: error-jumps.ErrorJumpsError
---@field n integer
---@field message string

---@class error-jumps.TooBig.type: temper.Type
---@operator call: error-jumps.TooBig
local TooBig = temper.type("error-jumps.TooBig", ErrorJumpsError)

---@param this error-jumps.TooBig
---@param n integer
function TooBig.constructor(this, n)
  this.n = n
end

---@param this error-jumps.TooBig
---@return string
function TooBig.get.message(this)
  return "too big (n: " .. this.n .. ")"
end

---@param n integer
---@return integer
local function checked(n)
  if n > 2 then
    error(TooBig(n))
  end
  return n
end

---@param make fun(): temper.Generator
---@return temper.Generator
local function generated(make)
  return make()
end

---@param n integer
---@return temper.Promise
local function resolved(n)
  local b = temper.promisebuilder_constructor()
  temper.promisebuilder_complete(b, n)
  return temper.promisebuilder_promise(b)
end

---@return temper.Promise
local function broken()
  local b = temper.promisebuilder_constructor()
  temper.promisebuilder_breakpromise(b)
  return temper.promisebuilder_promise(b)
end

temper.log(scan({ "a", "x", "stop", "a" }))

local function fn()
  do
    local i = 1
    while i < 5 do
      local t, e = temper.catch(function()
        temper.yield(temper.int32_mul(i, 10))
        temper.yield(checked(i))
      end, TooBig)
      if not t then
        temper.yield(temper.int32_unm(e.n))
      end
      i = temper.int32_add(i, 1)
    end
  end
end

local caught = generated(temper.adapt_generator_fn(fn))
local taken = temper.listbuilder_constructor()
while true do
  ---@type table
  local r
  local failed = false
  ---@type table|temper.Null
  local held = temper.null
  if not temper.catch(function()
    held = { temper.generator_next(caught) }
  end, temper.BrokenGenerator) then
    failed = true
  end
  if failed then
    break
  else
    r = held --[[@as table]]
  end
  if r[1] ~= nil then
    temper.listbuilder_add(taken, tostring((r --[[@as table]])[2]))
  else
    break
  end
end
temper.log(temper.listed_join(taken, " ", function(s) return s end))

local function fn3()
  local t_2, caught = temper.catch(function()
    local t_1, e2 = temper.catch(function()
      temper.yield(1)
      local t, e = temper.catch(function()
        temper.yield(checked(5))
      end, TooBig)
      if not t then
        temper.yield(temper.int32_unm(e.n))
        temper.yield(checked(temper.int32_add(e.n, 1)))
      end
      temper.yield(99)
    end, TooBig)
    if not t_1 then
      temper.yield(temper.int32_mul(e2.n, 100))
    end
    temper.yield(checked(7))
  end, TooBig)
  if not t_2 then
    error(temper.with_cause(temper.brokengenerator_constructor(), caught))
  end
end

local nested = generated(temper.adapt_generator_fn(fn3))
local got = temper.listbuilder_constructor()
while true do
  ---@type table
  local r2
  local failed2 = false
  ---@type temper.BrokenGenerator|temper.Null
  local caught2 = temper.null
  ---@type table|temper.Null
  local held2 = temper.null
  local t_3, failure = temper.catch(function()
    held2 = { temper.generator_next(nested) }
  end, temper.BrokenGenerator)
  if not t_3 then
    caught2 = failure
    failed2 = true
  end
  if failed2 then
    local e = caught2 --[[@as temper.BrokenGenerator]]
    local subject2 = temper.error_cause(e)
    local subject = temper.is_null(subject2) and temper.null or temper.error_message(subject2 --[[@as any]])
    temper.listbuilder_add(got, "broken by " .. (temper.is_null(subject) and "nothing" or (subject --[[@as string]])))
    break
  else
    r2 = held2 --[[@as table]]
  end
  if r2[1] ~= nil then
    temper.listbuilder_add(got, tostring((r2 --[[@as table]])[2]))
  else
    break
  end
end
temper.log(temper.listed_join(got, " ", function(s) return s end))

local function fn5()
  ---@type integer
  local a
  local t_2, e = temper.catch(function()
    ---@type integer
    local t
    if not temper.catch(function()
      t = resolved(3):await()
    end, temper.BrokenPromise) then
      t = 0
    end
    a = checked(t)
  end, TooBig)
  if not t_2 then
    ---@type integer
    local t_1
    if not temper.catch(function()
      t_1 = resolved(100):await()
    end, temper.BrokenPromise) then
      t_1 = 0
    end
    a = temper.int32_add(t_1, e.n)
  end
  ---@type integer
  local b
  local t_5, e2 = temper.catch(function()
    ---@type integer
    local inner
    if not temper.catch(function()
      inner = broken():await()
    end, temper.BrokenPromise) then
      ---@type integer
      local t_3
      if not temper.catch(function()
        t_3 = resolved(7):await()
      end, temper.BrokenPromise) then
        t_3 = 0
      end
      inner = t_3
    end
    ---@type integer
    local t_4
    if not temper.catch(function()
      t_4 = resolved(1):await()
    end, temper.BrokenPromise) then
      t_4 = 0
    end
    b = checked(temper.int32_add(inner, t_4))
  end, TooBig)
  if not t_5 then
    b = temper.int32_unm(e2.n)
  end
  ---@type integer
  local d
  if not temper.catch(function()
    local x = resolved(1):await()
    d = temper.int32_add(x, broken():await())
  end, temper.BrokenPromise) then
    d = -1
  end
  local c = ""
  do
    local i = 1
    while i < 5 do
      local jump
      repeat
        local t_6, t_7, t_8 = temper.catch(function()
          ---@type integer
          local got
          if not temper.catch(function()
            got = resolved(i):await()
          end, temper.BrokenPromise) then
            got = 0
          end
          if got == 2 then
            i = temper.int32_add(i, 1)
            return "continue", "flow"
          end
          if got == 4 then
            return "break", "flow"
          end
          c = c .. " " .. checked(got)
        end, TooBig)
        if not t_6 then
          local e3 = t_7
          ---@type integer
          local n
          if not temper.catch(function()
            n = resolved(temper.int32_unm(e3.n)):await()
          end, temper.BrokenPromise) then
            n = 0
          end
          c = c .. " " .. n
        elseif t_7 == "continue" then
          break
        elseif t_7 == "break" then
          jump = "break"
          break
        end
        i = temper.int32_add(i, 1)
      until true
      if jump == "break" then
        break
      end
    end
  end
  temper.log(a .. " " .. b .. " " .. d .. c)
end

temper.async(temper.adapt_generator_fn(fn5))

return {
  ErrorJumpsError = ErrorJumpsError,
  NotFound = NotFound,
  lookup = lookup,
  scan = scan,
}
