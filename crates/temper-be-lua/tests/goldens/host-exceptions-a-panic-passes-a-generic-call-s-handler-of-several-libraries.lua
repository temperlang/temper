local temper = require("temper-core")
local CountError = require("count-errors").CountError
local parseCount = require("count-errors").parseCount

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

---@class host-exceptions-a-panic-passes-a-generic-call-s-handler-of-several-libraries.OopsError
---@field message string
---@field cause any

---@class host-exceptions-a-panic-passes-a-generic-call-s-handler-of-several-libraries.OopsError.type: temper.Type
local OopsError = temper.error_type("host-exceptions-a-panic-passes-a-generic-call-s-handler-of-several-libraries.OopsError")

---@class host-exceptions-a-panic-passes-a-generic-call-s-handler-of-several-libraries.Oops: host-exceptions-a-panic-passes-a-generic-call-s-handler-of-several-libraries.OopsError
---@field message string

---@class host-exceptions-a-panic-passes-a-generic-call-s-handler-of-several-libraries.Oops.type: temper.Type
---@operator call: host-exceptions-a-panic-passes-a-generic-call-s-handler-of-several-libraries.Oops
local Oops = temper.type("host-exceptions-a-panic-passes-a-generic-call-s-handler-of-several-libraries.Oops", OopsError)

---@param this host-exceptions-a-panic-passes-a-generic-call-s-handler-of-several-libraries.Oops
function Oops.constructor(this)
end

---@param this host-exceptions-a-panic-passes-a-generic-call-s-handler-of-several-libraries.Oops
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
  local t_1
  if not temper.catch(function()
    t_1 = f()
  end, Oops) then
    t_1 = -1
  end
  return t_1
end

---@return temper.Promise
local function hostBroken()
  return _connected.hostBroken()
end

---@param n integer
---@return integer
local function divided(n)
  if n < 0 then
    error(Oops())
  end
  return temper.int32_div(10, n)
end

temper.log("before")
---@type integer[]
local d
if not temper.catch(function()
  d = temper.listed_map({ "zero" }, function(t) return divided(parseCount(t)) end)
end, OopsError, CountError) then
  d = { -1 }
end
temper.log("after " .. temper.list_get(d, 0))

return {
  OopsError = OopsError,
  Oops = Oops,
  hostFails = hostFails,
  specific = specific,
  hostBroken = hostBroken,
}
