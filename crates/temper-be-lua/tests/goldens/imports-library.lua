local temper = require("temper-core")
local Ratio = require("modules/core").Ratio
local ratioOf = require("modules/core").ratioOf
local twice = require("modules/helpers").twice
local base = require("modules/helpers").base
local applied = require("modules/helpers").applied
local keptText = require("modules/helpers").keptText
local ruleOf = require("modules/helpers").ruleOf
local Checked = require("renamed").Checked
local Builtins = require("renamed").Builtins
local lambda = require("renamed").lambda
local native = require("renamed").native
local sum = require("modules").sum

---@type string
local spoken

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

temper.log("both " .. both(2))
local third = Ratio(1, 3)
local string_ = "ratio " .. tostring(third:eq(Ratio(3, 9))) .. " "
local left = ratioOf(2, 6)
local left2 = ratioOf(1, 0)
temper.log(string_ .. tostring(not temper.is_null(left) and (left --[[@as modules.core.Ratio]]):eq(third)) .. " " .. tostring(not temper.is_null(left2) and (left2 --[[@as modules.core.Ratio]]):eq(third)))
local ruledBy = viaRule(function(x) return temper.int32_mul(x, 5) end)
temper.log("viaRule " .. ruledBy)
local going = true
spoken = "spoken " .. ruledBy

local function fn2()
  spoken = "z"
end

local keptThere = going and keptText(spoken, fn2) or "none"
temper.log("keptText " .. keptThere .. " " .. spoken)
local added = ruleOf(2)
local rules = { added, ruleOf(3) }
temper.log("ruleOf " .. added(1) .. " " .. applied(temper.list_get(rules, 1), 1))
local checked = Checked(lambda(native))
temper.log("renamed " .. checked:delete() .. " " .. checked.local_ .. " " .. checked.end_)
local b = Builtins(4)
temper.log("builtins " .. b.hash .. " " .. b:get(1) .. " " .. b:set(3) .. " " .. b:map(5) .. " " .. b:format() .. " " .. b.int .. " " .. b:later())
temper.log(b:print())

return { both = both, viaRule = viaRule }
