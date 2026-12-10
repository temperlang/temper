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
  return function(x) return x + k < -2147483648 and x + k + 4294967296 or (x + k > 2147483647 and x + k - 4294967296 or x + k) end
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
exports.bump = bump
return exports
