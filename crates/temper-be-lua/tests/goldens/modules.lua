local temper = require("temper-core")
require("modules/state")
require("modules/parts/regex")
local greet = require("modules/helpers/deep").greet
local twice = require("modules/helpers").twice
local intDoubled = require("modules/helpers").intDoubled
local base = require("modules/helpers").base
local applied = require("modules/helpers").applied
local bump = require("modules/helpers").bump
local Ratio = require("modules/core").Ratio
local share = require("modules/core").share
local ratioOf = require("modules/core").ratioOf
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

---@class modules.Applies
---@field apply fun(self: modules.Applies, f: fun(arg0: string): string): string

---@class modules.Applies.type: temper.Type
local Applies = temper.type("modules.Applies")

---@class modules.On
---@field apply fun(self: modules.On, f: any): string

---@class modules.On.type: temper.Type
local On = temper.type("modules.On")

---@class modules.Again: modules.On
---@field apply fun(self: modules.Again, f: fun(arg0: string): string): string

---@class modules.Again.type: temper.Type
local Again = temper.type("modules.Again", On)

---@class modules.Plainly: modules.On

---@class modules.Plainly.type: temper.Type
local Plainly = temper.type("modules.Plainly", On)

---@class modules.Steps
---@field apply fun(self: modules.Steps, f: fun(arg0: string): string): string

---@class modules.Steps.type: temper.Type
local Steps = temper.type("modules.Steps")

---@class modules.Both: modules.Steps, modules.On
---@field s string
---@field apply fun(self: modules.Both, f: fun(arg0: string): string): string

---@class modules.Both.type: temper.Type
---@operator call: modules.Both
local Both = temper.type("modules.Both", Steps, On)

---@param this modules.Both
---@param s string
function Both.constructor(this, s)
  this.s = s
end

---@param this modules.Both
---@param f fun(arg0: string): string
---@return string
function Both.methods.apply(this, f)
  return f(this.s)
end

---@param a modules.Applies
---@return string
local function viaApplies(a)
  return a:apply(function(x) return x .. "1" end)
end

---@param a modules.Steps
---@return string
local function viaSteps(a)
  return a:apply(function(x) return x .. "2" end)
end

---@generic T
---@param a modules.On
---@param f T
---@return string
local function viaOn(a, f)
  return a:apply(f)
end

---@param a modules.Again
---@return string
local function viaAgain(a)
  return a:apply(function(x) return x .. "3" end)
end

---@param a modules.Plainly
---@return string
local function viaPlainly(a)
  return a:apply(function(x) return x .. "4" end)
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
local value = tostring(half:eq(Ratio(2, 4))) .. " "
local left = ratioOf(3, 6)
local string_ = value .. tostring(not temper.is_null(left) and (left --[[@as modules.core.Ratio]]):eq(half)) .. " "
local left2 = half
local right = ratioOf(1, 0)
temper.log(string_ .. tostring(not (not temper.is_null(right) and left2:eq(right --[[@as modules.core.Ratio]]))))
local tripled = function(x) return x .. "t" end
local paired = Both("a")
local added = paired:apply(function(x) return x .. "5" end)
temper.log("paired " .. viaSteps(paired) .. " " .. viaOn(paired, tripled) .. " " .. paired:apply(tripled) .. " " .. added)

return {
  sum = sum,
  ruled = ruled,
  Applies = Applies,
  On = On,
  Again = Again,
  Plainly = Plainly,
  Steps = Steps,
  Both = Both,
  viaApplies = viaApplies,
  viaSteps = viaSteps,
  viaOn = viaOn,
  viaAgain = viaAgain,
  viaPlainly = viaPlainly,
}
