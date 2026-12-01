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

---@class host-exceptions-a-generator-s-step.OopsError
---@field message string
---@field cause any

---@class host-exceptions-a-generator-s-step.OopsError.type: temper.Type
local OopsError = temper.error_type("host-exceptions-a-generator-s-step.OopsError")

---@class host-exceptions-a-generator-s-step.Oops: host-exceptions-a-generator-s-step.OopsError
---@field message string

---@class host-exceptions-a-generator-s-step.Oops.type: temper.Type
---@operator call: host-exceptions-a-generator-s-step.Oops
local Oops = temper.type("host-exceptions-a-generator-s-step.Oops", OopsError)

---@param this host-exceptions-a-generator-s-step.Oops
function Oops.constructor(this)
end

---@param this host-exceptions-a-generator-s-step.Oops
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

---@param host boolean
---@return temper.Generator
local function steps(host)
  local function fn()
    local t, caught = temper.catch(function()
      if not temper.catch(function()
        temper.yield(0)
        if host then
          hostFails(1)
        end
      end, Oops) then
        temper.yield(-1)
      end
      error(Oops())
    end, Oops)
    if not t then
      error(temper.with_cause(temper.brokengenerator_constructor(), caught))
    end
  end
  return generated(temper.adapt_generator_fn(fn))
end

---@param g temper.Generator
---@return string
local function stepped(g)
  if not temper.catch(function()
    local _ = { temper.generator_next(g) }
  end, temper.BrokenGenerator) then
  end
  local failed = false
  ---@type temper.BrokenGenerator|temper.Null
  local caught = temper.null
  local t, failure = temper.catch(function()
    temper.generator_next(g)
  end, temper.BrokenGenerator)
  if not t then
    caught = failure
    failed = true
  end
  if failed then
    do
      local e = caught --[[@as temper.BrokenGenerator]]
      local string_ = temper.error_message(e) .. ", caused by an Oops: "
      local it = temper.error_cause(e)
      return string_ .. tostring(not temper.is_null(it) and temper.instance_of(it --[[@as any]], Oops))
    end
  end
  return "no error"
end

temper.log("before")
temper.log(stepped(steps(false)))
temper.log(stepped(steps(true)))

return {
  OopsError = OopsError,
  Oops = Oops,
  hostFails = hostFails,
  specific = specific,
  hostBroken = hostBroken,
}
