local temper = require("temper-core")
local Tank = require("modules/helpers").Tank
local twice = require("modules/helpers").twice
local base = require("modules/helpers").base
local applied = require("modules/helpers").applied
local ruleOf = require("modules/helpers").ruleOf
local filled = require("modules/helpers").filled
local Ratio = require("modules/core").Ratio
local ratioOf = require("modules/core").ratioOf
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

---@class imports-library.Barrel: modules.helpers.Tank
---@field name string
---@field size integer
---@field level integer
---@field drain fun(self: imports-library.Barrel): integer

---@class imports-library.Barrel.type: temper.Type
---@operator call: imports-library.Barrel
local Barrel = temper.type("imports-library.Barrel", Tank)

---@param this imports-library.Barrel
---@param name string
---@param size integer
---@param level integer
function Barrel.constructor(this, name, size, level)
  this.name = name
  this.size = size
  this.level = level
end

---@param this imports-library.Barrel
---@return integer
function Barrel.methods.drain(this)
  this.level = temper.int32_sub(this.level, 1)
  return this.level
end

---@class imports-library.Drum: modules.helpers.Tank
---@field held integer
---@field name string
---@field size integer
---@field level integer
---@field drain fun(self: imports-library.Drum): integer

---@class imports-library.Drum.type: temper.Type
---@operator call: imports-library.Drum
local Drum = temper.type("imports-library.Drum", Tank)

---@param this imports-library.Drum
function Drum.constructor(this)
  this.held = 0
end

---@param this imports-library.Drum
---@return string
function Drum.get.name(this)
  return "d"
end

---@param this imports-library.Drum
---@return integer
function Drum.get.size(this)
  return 5
end

---@param this imports-library.Drum
---@return integer
function Drum.get.level(this)
  return this.held
end

---@param this imports-library.Drum
---@param newLevel integer
function Drum.set.level(this, newLevel)
  this.held = newLevel
end

---@param this imports-library.Drum
---@return integer
function Drum.methods.drain(this)
  return 0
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
temper.log("filled " .. filled(Barrel("b", 8, 0)) .. " " .. filled(Drum()))
local checked = Checked(lambda(native))
temper.log("renamed " .. checked:delete() .. " " .. checked.local_ .. " " .. checked.end_)
local b = Builtins(4)
temper.log("builtins " .. b.hash .. " " .. b:get(1) .. " " .. b:set(3) .. " " .. b:map(5) .. " " .. b:format() .. " " .. b.int .. " " .. b:later())
temper.log(b:print())
local spread = Spot(3, 4)
local far = Spot(9, spread.y)
temper.log("spot far " .. far.x .. " " .. far.y)

return { both = both, viaRule = viaRule }
