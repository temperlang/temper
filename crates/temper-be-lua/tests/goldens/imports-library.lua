local temper = require("temper-core")
local Ratio = require("modules/core").Ratio
local ratioOf = require("modules/core").ratioOf
local twice = require("modules/helpers").twice
local base = require("modules/helpers").base
local applied = require("modules/helpers").applied
local ruleOf = require("modules/helpers").ruleOf
local combined = require("modules/helpers").combined
local Checked = require("renamed").Checked
local Builtins = require("renamed").Builtins
local lambda = require("renamed").lambda
local native = require("renamed").native
local Spot = require("modules/state").Spot
local sum = require("modules").sum

---@param n integer
---@return integer
local function both(n)
  return temper.int32_add(temper.int32_add(sum(n), twice(n)), base)
end

---@param rule modules.helpers.Rule
---@return integer
local function viaRule(rule)
  return applied(rule, 1)
end

---@param k integer
---@return string
local function wrapped(k)
  ---@param a string
  ---@param n integer
  ---@param b string
  ---@return string
  local function wrap(a, n, b)
    return a .. n .. b
  end
  return combined(wrap, k)
end

temper.log("both " .. both(2))
local third = Ratio(1, 3)
local string_ = "ratio " .. tostring(third:eq(Ratio(3, 9))) .. " "
local left = ratioOf(2, 6)
local left2 = ratioOf(1, 0)
temper.log(string_ .. tostring(not temper.is_null(left) and (left --[[@as modules.core.Ratio]]):eq(third)) .. " " .. tostring(not temper.is_null(left2) and (left2 --[[@as modules.core.Ratio]]):eq(third)))
local ruledBy = viaRule(function(x) return temper.int32_mul(x, 5) end)
temper.log("viaRule " .. ruledBy)
local added = ruleOf(2)
local rules = { added, ruleOf(3) }
temper.log("ruleOf " .. added(1) .. " " .. applied(temper.list_get(rules, 1), 1))
temper.log("wrapped " .. wrapped(1))
local checked = Checked(lambda(native))
temper.log("renamed " .. checked:delete() .. " " .. checked.local_ .. " " .. checked.end_)
local b = Builtins(4)
temper.log("builtins " .. b.hash .. " " .. b:get(1) .. " " .. b:set(3) .. " " .. b:map(5) .. " " .. b:format() .. " " .. b.int .. " " .. b:later())
temper.log(b:print())
local spread = Spot(3, 4)
local far = Spot(9, spread.y)
temper.log("spot far " .. far.x .. " " .. far.y)

return { both = both, viaRule = viaRule, wrapped = wrapped }
