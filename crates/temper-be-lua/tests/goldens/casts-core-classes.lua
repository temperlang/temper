local temper = require("temper-core")
local BitVector = require("std/collections").BitVector
local Queue = require("std/collections").Queue

---@class core-classes.Thing

---@class core-classes.Thing.type: temper.Type
---@operator call: core-classes.Thing
local Thing = temper.type("core-classes.Thing")

---@param this core-classes.Thing
function Thing.constructor(this)
end

---@param x any
---@return string
local function describe(x)
  if temper.instance_of(x, Thing) then
    return "thing"
  end
  ---@type string
  local t
  if not temper.pcall(function()
    temper.cast_to(x, Thing)
    t = "thing, as"
  end) then
    t = "other"
  end
  return t
end

---@param x any
---@return boolean
local function isThing(x)
  return temper.instance_of(x, Thing)
end

local bits = temper.bitvector_constructor(8)
local ints = { 1, 2 }
temper.log(describe(Thing()))
temper.log(describe(temper.pair_constructor("a", 1)))
temper.log(describe(bits))
temper.log(describe("s"))
temper.log(describe(1))
temper.log(describe(ints))
temper.log(describe(temper.map_constructor({ temper.pair_constructor("m", 2) })))
temper.log(describe(temper.listbuilder_constructor()))
temper.log(describe(temper.queue_constructor()))
temper.log(tostring(isThing(Thing())))
temper.log(tostring(isThing(bits)))

return {}
