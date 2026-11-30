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

print(scan({ "a", "x", "stop", "a" }))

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
print(temper.listed_join(taken, " ", function(s) return s end))

return {
  ErrorJumpsError = ErrorJumpsError,
  NotFound = NotFound,
  lookup = lookup,
  scan = scan,
}
