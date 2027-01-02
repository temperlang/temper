local temper = require("temper-core")
local RegexNode = require("std/regex").RegexNode
local oneOrMore = require("std/regex").oneOrMore
local Dot = require("std/regex").Dot

---@return integer
local function wheels()
  return 4
end

---@class modules.parts.regex.Wheel
---@field spokes fun(self: modules.parts.regex.Wheel): integer

---@class modules.parts.regex.Wheel.type: temper.Type
---@operator call: modules.parts.regex.Wheel
local Wheel = temper.type("modules.parts.regex.Wheel")

---@param this modules.parts.regex.Wheel
function Wheel.constructor(this)
end

---@param this modules.parts.regex.Wheel
---@return integer
function Wheel.methods.spokes(this)
  return temper.int32_add(wheels(), oneOrMore(Dot).min)
end

return { wheels = wheels, Wheel = Wheel }
