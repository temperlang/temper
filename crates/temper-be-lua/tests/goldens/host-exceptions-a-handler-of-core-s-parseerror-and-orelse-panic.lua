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

---@class host-exceptions-a-handler-of-core-s-parseerror-and-orelse-panic.OopsError
---@field message string
---@field cause any

---@class host-exceptions-a-handler-of-core-s-parseerror-and-orelse-panic.OopsError.type: temper.Type
local OopsError = temper.error_type("host-exceptions-a-handler-of-core-s-parseerror-and-orelse-panic.OopsError")

---@class host-exceptions-a-handler-of-core-s-parseerror-and-orelse-panic.Oops: host-exceptions-a-handler-of-core-s-parseerror-and-orelse-panic.OopsError
---@field message string

---@class host-exceptions-a-handler-of-core-s-parseerror-and-orelse-panic.Oops.type: temper.Type
---@operator call: host-exceptions-a-handler-of-core-s-parseerror-and-orelse-panic.Oops
local Oops = temper.type("host-exceptions-a-handler-of-core-s-parseerror-and-orelse-panic.Oops", OopsError)

---@param this host-exceptions-a-handler-of-core-s-parseerror-and-orelse-panic.Oops
function Oops.constructor(this)
end

---@param this host-exceptions-a-handler-of-core-s-parseerror-and-orelse-panic.Oops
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

---@param text string
---@return integer
local function parsed(text)
  local n = temper.string_toint32(text)
  ---@type integer
  local t
  local t_1, t_2 = temper.catch(function()
    t = hostFails(1)
  end, Oops)
  if not t_1 then
    error("panic\ncaused by: " .. tostring(t_2))
  end
  return temper.int32_add(n, t)
end

temper.log("before")
---@type integer
local v
if not temper.catch(function()
  v = parsed("1")
end, temper.ParseError) then
  v = -1
end
temper.log("after " .. v)

return {
  OopsError = OopsError,
  Oops = Oops,
  hostFails = hostFails,
  specific = specific,
  hostBroken = hostBroken,
}
