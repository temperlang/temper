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

---@class host-exceptions-several-libraries-handler.OopsError
---@field message string
---@field cause any

---@class host-exceptions-several-libraries-handler.OopsError.type: temper.Type
local OopsError = temper.error_type("host-exceptions-several-libraries-handler.OopsError")

---@class host-exceptions-several-libraries-handler.Oops: host-exceptions-several-libraries-handler.OopsError
---@field message string

---@class host-exceptions-several-libraries-handler.Oops.type: temper.Type
---@operator call: host-exceptions-several-libraries-handler.Oops
local Oops = temper.type("host-exceptions-several-libraries-handler.Oops", OopsError)

---@param this host-exceptions-several-libraries-handler.Oops
function Oops.constructor(this)
end

---@param this host-exceptions-several-libraries-handler.Oops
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

temper.log("before")
---@type integer
local j
local t, e = temper.catch(function()
  j = temper.int32_add(parseCount("two"), hostFails(1))
end, CountError, OopsError)
if not t then
  temper.log("caught " .. temper.error_message(e))
  j = -1
end
temper.log("after " .. j)

return {
  OopsError = OopsError,
  Oops = Oops,
  hostFails = hostFails,
  specific = specific,
  hostBroken = hostBroken,
}
