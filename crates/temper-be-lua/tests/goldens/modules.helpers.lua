local temper = require("temper-core")
local greet = require("modules/helpers/deep").greet
local exports = {}

---@param x integer
---@return integer
local function twice(x)
  return temper.int32_mul(x, 2)
end

---@param x integer
---@return integer
local function intDoubled(x)
  return twice(x)
end

---@alias modules.helpers.Rule fun(x: integer): integer

---@param rule modules.helpers.Rule
---@param x integer
---@return integer
local function applied(rule, x)
  return rule(x)
end

---@param k integer
---@return modules.helpers.Rule
local function ruleOf(k)
  return function(x) return temper.int32_add(x, k) end
end

---@class modules.helpers.Vessel
---@field name string

---@class modules.helpers.Vessel.type: temper.Type
local Vessel = temper.type("modules.helpers.Vessel")

---@class modules.helpers.Tank: modules.helpers.Vessel
---@field size integer
---@field level integer
---@field drain fun(self: modules.helpers.Tank): integer

---@class modules.helpers.Tank.type: temper.Type
local Tank = temper.type("modules.helpers.Tank", Vessel)

---@param tank modules.helpers.Tank
---@return integer
local function filled(tank)
  tank.level = tank.size
  return temper.int32_add(tank:drain(), tank.level)
end

---@return integer
local function bump()
  exports.calls = temper.int32_add(exports.calls, 1)
  return exports.calls
end

local base = 10
exports.calls = 0
temper.log(greet("helpers"))

exports.twice = twice
exports.intDoubled = intDoubled
exports.base = base
exports.applied = applied
exports.ruleOf = ruleOf
exports.Vessel = Vessel
exports.Tank = Tank
exports.filled = filled
exports.bump = bump
return exports
