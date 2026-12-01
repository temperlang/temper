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

---@class host-exceptions-a-failed-cast-passes-every-handler.OopsError
---@field message string
---@field cause any

---@class host-exceptions-a-failed-cast-passes-every-handler.OopsError.type: temper.Type
local OopsError = temper.error_type("host-exceptions-a-failed-cast-passes-every-handler.OopsError")

---@class host-exceptions-a-failed-cast-passes-every-handler.Oops: host-exceptions-a-failed-cast-passes-every-handler.OopsError
---@field message string

---@class host-exceptions-a-failed-cast-passes-every-handler.Oops.type: temper.Type
---@operator call: host-exceptions-a-failed-cast-passes-every-handler.Oops
local Oops = temper.type("host-exceptions-a-failed-cast-passes-every-handler.Oops", OopsError)

---@param this host-exceptions-a-failed-cast-passes-every-handler.Oops
function Oops.constructor(this)
end

---@param this host-exceptions-a-failed-cast-passes-every-handler.Oops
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

---@class host-exceptions-a-failed-cast-passes-every-handler.Shape

---@class host-exceptions-a-failed-cast-passes-every-handler.Shape.type: temper.Type
local Shape = temper.type("host-exceptions-a-failed-cast-passes-every-handler.Shape")

---@class host-exceptions-a-failed-cast-passes-every-handler.Square: host-exceptions-a-failed-cast-passes-every-handler.Shape
---@field side integer

---@class host-exceptions-a-failed-cast-passes-every-handler.Square.type: temper.Type
---@operator call: host-exceptions-a-failed-cast-passes-every-handler.Square
local Square = temper.type("host-exceptions-a-failed-cast-passes-every-handler.Square", Shape)

---@param this host-exceptions-a-failed-cast-passes-every-handler.Square
---@param side integer
function Square.constructor(this, side)
  this.side = side
end

---@class host-exceptions-a-failed-cast-passes-every-handler.Circle: host-exceptions-a-failed-cast-passes-every-handler.Shape

---@class host-exceptions-a-failed-cast-passes-every-handler.Circle.type: temper.Type
---@operator call: host-exceptions-a-failed-cast-passes-every-handler.Circle
local Circle = temper.type("host-exceptions-a-failed-cast-passes-every-handler.Circle", Shape)

---@param this host-exceptions-a-failed-cast-passes-every-handler.Circle
function Circle.constructor(this)
end

---@param n integer
---@return integer
local function checked(n)
  if n < 0 then
    error(Oops())
  end
  return n
end

temper.log("before")
local shapes = { Square(2), Circle() }
---@type integer
local total
local t, e = temper.catch(function()
  local side = temper.cast_to(temper.list_get(shapes, 1), Square).side
  total = temper.int32_add(parseCount("two"), checked(side))
end, CountError, OopsError)
if not t then
  temper.log("caught " .. temper.error_message(e))
  total = -1
end
temper.log("after " .. total)

return {
  OopsError = OopsError,
  Oops = Oops,
  hostFails = hostFails,
  specific = specific,
  hostBroken = hostBroken,
  Shape = Shape,
  Square = Square,
  Circle = Circle,
}
