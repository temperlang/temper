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

---@class host-exceptions-division-by-zero-passes-every-handler.OopsError
---@field message string
---@field cause any

---@class host-exceptions-division-by-zero-passes-every-handler.OopsError.type: temper.Type
local OopsError = temper.error_type("host-exceptions-division-by-zero-passes-every-handler.OopsError")

---@class host-exceptions-division-by-zero-passes-every-handler.Oops: host-exceptions-division-by-zero-passes-every-handler.OopsError
---@field message string

---@class host-exceptions-division-by-zero-passes-every-handler.Oops.type: temper.Type
---@operator call: host-exceptions-division-by-zero-passes-every-handler.Oops
local Oops = temper.type("host-exceptions-division-by-zero-passes-every-handler.Oops", OopsError)

---@param this host-exceptions-division-by-zero-passes-every-handler.Oops
function Oops.constructor(this)
end

---@param this host-exceptions-division-by-zero-passes-every-handler.Oops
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

---@param n integer
---@return integer
local function divided(n)
  if n < 0 then
    error(Oops())
  end
  return temper.int32_div(10, n)
end

temper.log("before")
---@type integer
local d
if not temper.catch(function()
  d = divided(0)
end, Oops) then
  d = -1
end
temper.log("after " .. d)

return {
  OopsError = OopsError,
  Oops = Oops,
  hostFails = hostFails,
  specific = specific,
  hostBroken = hostBroken,
}
