local temper = require("temper-core")

local _connected = {}

do
  ---@param n integer
  ---@return integer
  function _connected.hostFails(n)
    error("host io failed", 0)
  end

  -- A promise broken as Temper breaks one, as Lua's promises keep no
  -- reason.
  ---@return temper.Promise
  function _connected.hostBroken()
    local broken = temper.promisebuilder_constructor()
    temper.promisebuilder_breakpromise(broken)
    return temper.promisebuilder_promise(broken)
  end
end

---@class host-exceptions-a-panic-in-a-generator-s-step.OopsError
---@field message string
---@field cause any

---@class host-exceptions-a-panic-in-a-generator-s-step.OopsError.type: temper.Type
local OopsError = temper.error_type("host-exceptions-a-panic-in-a-generator-s-step.OopsError")

---@class host-exceptions-a-panic-in-a-generator-s-step.Oops: host-exceptions-a-panic-in-a-generator-s-step.OopsError
---@field message string

---@class host-exceptions-a-panic-in-a-generator-s-step.Oops.type: temper.Type
---@operator call: host-exceptions-a-panic-in-a-generator-s-step.Oops
local Oops = temper.type("host-exceptions-a-panic-in-a-generator-s-step.Oops", OopsError)

---@param this host-exceptions-a-panic-in-a-generator-s-step.Oops
function Oops.constructor(this)
end

---@param this host-exceptions-a-panic-in-a-generator-s-step.Oops
---@return string
function Oops.get.message(this)
  return "oops"
end

---@param n integer
---@return integer
local function hostFails(n)
  return _connected.hostFails(n)
end

---@param f fun(): integer
---@return integer
local function specific(f)
  ---@type integer
  local t
  if not temper.catch(function()
    t = f()
  end, Oops) then
    t = -1
  end
  return t
end

---@return temper.Promise
local function hostBroken()
  return _connected.hostBroken()
end

---@param make fun(): temper.Generator
---@return temper.Generator
local function generated(make)
  return make()
end

temper.log("before")

local function fn()
  local t, caught = temper.catch(function()
    do
      local ls = { 1 }
      if not temper.catch(function()
        temper.yield(temper.list_get(ls, 0))
        temper.yield(temper.list_get(ls, 5))
        error(Oops())
      end, Oops) then
        temper.yield(-1)
      end
      error(Oops())
    end
  end, Oops)
  if not t then
    error(temper.with_cause(temper.brokengenerator_constructor(), caught))
  end
end

local outOfBounds = generated(temper.adapt_generator_fn(fn))
if not temper.catch(function()
  local _ = { temper.generator_next(outOfBounds) }
end, temper.BrokenGenerator) then
end
---@type table|temper.Null
local r
local t_1, e = temper.catch(function()
  r = { temper.generator_next(outOfBounds) }
end, temper.BrokenGenerator)
if not t_1 then
  temper.log("caught " .. temper.error_message(e))
  r = temper.null
end
temper.log("after " .. tostring(temper.is_null(r)))

return {
  OopsError = OopsError,
  Oops = Oops,
  hostFails = hostFails,
  specific = specific,
  hostBroken = hostBroken,
}
