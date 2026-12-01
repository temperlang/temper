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

---@class host-exceptions-specific-handler.OopsError
---@field message string
---@field cause any

---@class host-exceptions-specific-handler.OopsError.type: temper.Type
local OopsError = temper.error_type("host-exceptions-specific-handler.OopsError")

---@class host-exceptions-specific-handler.Oops: host-exceptions-specific-handler.OopsError
---@field message string

---@class host-exceptions-specific-handler.Oops.type: temper.Type
---@operator call: host-exceptions-specific-handler.Oops
local Oops = temper.type("host-exceptions-specific-handler.Oops", OopsError)

---@param this host-exceptions-specific-handler.Oops
function Oops.constructor(this)
end

---@param this host-exceptions-specific-handler.Oops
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
local h = specific(function() return hostFails(1) end)
temper.log("after " .. h)

return {
  OopsError = OopsError,
  Oops = Oops,
  hostFails = hostFails,
  specific = specific,
  hostBroken = hostBroken,
}
