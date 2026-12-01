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

---@class host-exceptions-a-generic-call-s-handler-of-several-libraries.OopsError
---@field message string
---@field cause any

---@class host-exceptions-a-generic-call-s-handler-of-several-libraries.OopsError.type: temper.Type
local OopsError = temper.error_type("host-exceptions-a-generic-call-s-handler-of-several-libraries.OopsError")

---@class host-exceptions-a-generic-call-s-handler-of-several-libraries.Oops: host-exceptions-a-generic-call-s-handler-of-several-libraries.OopsError
---@field message string

---@class host-exceptions-a-generic-call-s-handler-of-several-libraries.Oops.type: temper.Type
---@operator call: host-exceptions-a-generic-call-s-handler-of-several-libraries.Oops
local Oops = temper.type("host-exceptions-a-generic-call-s-handler-of-several-libraries.Oops", OopsError)

---@param this host-exceptions-a-generic-call-s-handler-of-several-libraries.Oops
function Oops.constructor(this)
end

---@param this host-exceptions-a-generic-call-s-handler-of-several-libraries.Oops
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
local function checked(n)
  if n > 1 then
    error(Oops())
  end
  return n
end

---@param texts string[]
---@return string
local function counted(texts)
  ---@type integer[]
  local counts
  local t_1, e = temper.catch(function()
    counts = temper.listed_map(texts, function(t) return checked(parseCount(t)) end)
  end, OopsError, CountError)
  if not t_1 then
    temper.log("caught " .. temper.error_message(e))
    counts = {}
  end
  return "[" .. temper.listed_join(counts, ",", function(n) return tostring(n) end) .. "]"
end

temper.log("before")
temper.log("counted " .. counted({ "zero", "zero" }))
temper.log("counted " .. counted({ "zero", "nine" }))
temper.log("counted " .. counted({ "two" }))
---@type integer[]
local h
if not temper.catch(function()
  h = temper.listed_map({ "zero" }, function(t) return temper.int32_add(parseCount(t), hostFails(1)) end)
end, OopsError, CountError) then
  h = { -1 }
end
temper.log("after " .. temper.list_get(h, 0))

return {
  OopsError = OopsError,
  Oops = Oops,
  hostFails = hostFails,
  specific = specific,
  hostBroken = hostBroken,
}
