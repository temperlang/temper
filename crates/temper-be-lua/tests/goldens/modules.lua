local temper = require("temper-core")
require("modules/parts/regex")
local greet = require("modules/helpers/deep").greet
local twice = require("modules/helpers").twice
local intDoubled = require("modules/helpers").intDoubled
local base = require("modules/helpers").base
local applied = require("modules/helpers").applied
local bump = require("modules/helpers").bump
local combined = require("modules/helpers").combined
local Ratio = require("modules/core").Ratio
local share = require("modules/core").share
local ratioOf = require("modules/core").ratioOf
local Spot = require("modules/state").Spot
local Tag = require("modules/state").Tag
local Both = require("modules/state").Both
local describe = require("modules/machine").describe

---@type integer
local base2

---@class modules.Engine
---@field name string

---@class modules.Engine.type: temper.Type
---@operator call: modules.Engine
local Engine = temper.type("modules.Engine")

---@param this modules.Engine
---@param name string
function Engine.constructor(this, name)
  this.name = name
end

---@param n integer
---@return integer
local function sum(n)
  return temper.int32_add(temper.int32_add(twice(n), base), base2)
end

---@param n integer
---@return integer
local function ruled(n)
  ---@param x integer
  ---@return integer
  local function rule(x)
    return temper.int32_add(x, 3)
  end
  return applied(rule, n)
end

---@param k integer
---@return string
local function joined(k)
  ---@param a string
  ---@param n integer
  ---@param b string
  ---@return string
  local function join(a, n, b)
    return a .. temper.int32_add(n, k) .. b
  end
  return join("(", 0, ")") .. " " .. combined(join, k)
end

local calls2 = require("modules/helpers").calls
base2 = 1
temper.log(greet("modules"))
temper.log("sum " .. sum(3))
temper.log("share " .. share(7, 2) .. " " .. intDoubled(21))
temper.log(Engine("own").name .. ", " .. describe())
bump()
bump()
temper.log("calls " .. calls2)
temper.log("calls now " .. bump())
temper.log("ruled " .. ruled(4))
local half = Ratio(1, 2)
local string_ = tostring(half:eq(Ratio(2, 4))) .. " "
local left = ratioOf(3, 6)
local left2 = half
local right = ratioOf(1, 0)
temper.log(string_ .. tostring(not temper.is_null(left) and (left --[[@as modules.core.Ratio]]):eq(half)) .. " " .. tostring(not (not temper.is_null(right) and left2:eq(right --[[@as modules.core.Ratio]]))))
local spread = Spot(1, 2)
local moved = Spot(spread.x, 5)
local spread2 = Tag("t")
local tag = Tag(spread2.name, 3)
local spread3 = Both(temper.null, "b")
local both = Both(spread3.first, "c")
local subject = tag.name
local subject2 = both.first
local subject3 = both.second
local names = (temper.is_null(subject) and "-" or (subject --[[@as string]])) .. " " .. (temper.is_null(subject2) and "-" or (subject2 --[[@as string]])) .. " " .. (temper.is_null(subject3) and "-" or (subject3 --[[@as string]]))
temper.log("spot " .. moved.x .. " " .. moved.y .. " " .. names .. " " .. tag:with(1))
temper.log("joined " .. joined(2))

return { sum = sum, ruled = ruled, joined = joined }
