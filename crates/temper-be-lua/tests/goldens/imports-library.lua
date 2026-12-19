local temper = require("temper-core")
local Applies = require("modules").Applies
local On = require("modules").On
local Again = require("modules").Again
local Plainly = require("modules").Plainly
local Steps = require("modules").Steps
local sum = require("modules").sum
local viaApplies = require("modules").viaApplies
local viaOn = require("modules").viaOn
local viaAgain = require("modules").viaAgain
local viaPlainly = require("modules").viaPlainly
local viaSteps = require("modules").viaSteps
local Ratio = require("modules/core").Ratio
local ratioOf = require("modules/core").ratioOf
local twice = require("modules/helpers").twice
local base = require("modules/helpers").base
local applied = require("modules/helpers").applied
local ruleOf = require("modules/helpers").ruleOf
local Checked = require("renamed").Checked
local Builtins = require("renamed").Builtins
local lambda = require("renamed").lambda
local native = require("renamed").native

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

---@class imports-library.Joined: modules.Applies, modules.On
---@field s string
---@field apply fun(self: imports-library.Joined, f: fun(arg0: string): string): string

---@class imports-library.Joined.type: temper.Type
---@operator call: imports-library.Joined
local Joined = temper.type("imports-library.Joined", Applies, On)

---@param this imports-library.Joined
---@param s string
function Joined.constructor(this, s)
  this.s = s
end

---@param this imports-library.Joined
---@param f fun(arg0: string): string
---@return string
function Joined.methods.apply(this, f)
  return f(this.s) .. "j"
end

---@class imports-library.Chained: modules.Again, modules.Applies
---@field s string
---@field apply fun(self: imports-library.Chained, f: fun(arg0: string): string): string

---@class imports-library.Chained.type: temper.Type
---@operator call: imports-library.Chained
local Chained = temper.type("imports-library.Chained", Again, Applies)

---@param this imports-library.Chained
---@param s string
function Chained.constructor(this, s)
  this.s = s
end

---@param this imports-library.Chained
---@param f fun(arg0: string): string
---@return string
function Chained.methods.apply(this, f)
  return f(this.s) .. "c"
end

---@class imports-library.Plain: modules.Plainly
---@field s string
---@field apply fun(self: imports-library.Plain, f: fun(arg0: string): string): string

---@class imports-library.Plain.type: temper.Type
---@operator call: imports-library.Plain
local Plain = temper.type("imports-library.Plain", Plainly)

---@param this imports-library.Plain
---@param s string
function Plain.constructor(this, s)
  this.s = s
end

---@param this imports-library.Plain
---@param f fun(arg0: string): string
---@return string
function Plain.methods.apply(this, f)
  return f(this.s) .. "p"
end

---@class imports-library.OnlySteps: modules.Steps
---@field s string
---@field apply fun(self: imports-library.OnlySteps, f: fun(arg0: string): string): string

---@class imports-library.OnlySteps.type: temper.Type
---@operator call: imports-library.OnlySteps
local OnlySteps = temper.type("imports-library.OnlySteps", Steps)

---@param this imports-library.OnlySteps
---@param s string
function OnlySteps.constructor(this, s)
  this.s = s
end

---@param this imports-library.OnlySteps
---@param f fun(arg0: string): string
---@return string
function OnlySteps.methods.apply(this, f)
  return f(this.s) .. "o"
end

temper.log("both " .. both(2))
local third = Ratio(1, 3)
local value = "ratio " .. tostring(third:eq(Ratio(3, 9))) .. " "
local left = ratioOf(2, 6)
local string_ = value .. tostring(not temper.is_null(left) and (left --[[@as modules.core.Ratio]]):eq(third)) .. " "
local left2 = ratioOf(1, 0)
temper.log(string_ .. tostring(not temper.is_null(left2) and (left2 --[[@as modules.core.Ratio]]):eq(third)))
local ruledBy = viaRule(function(x) return temper.int32_mul(x, 5) end)
temper.log("viaRule " .. ruledBy)
local added = ruleOf(2)
local rules = { added, ruleOf(3) }
temper.log("ruleOf " .. added(1) .. " " .. applied(temper.list_get(rules, 1), 1))
local doubled = function(x) return x .. "d" end
local joined = Joined("b")
local fived = joined:apply(function(x) return x .. "5" end)
temper.log("joined " .. viaApplies(joined) .. " " .. viaOn(joined, doubled) .. " " .. joined:apply(doubled) .. " " .. fived)
local chained = Chained("c")
temper.log("chained " .. viaAgain(chained) .. " " .. viaApplies(chained) .. " " .. viaOn(chained, doubled) .. " " .. chained:apply(doubled))
local plain = Plain("p")
temper.log("plainly " .. viaPlainly(plain) .. " " .. viaOn(plain, doubled) .. " " .. plain:apply(doubled))
local onlySteps = OnlySteps("o")
temper.log("steps " .. viaSteps(onlySteps) .. " " .. onlySteps:apply(doubled))
local checked = Checked(lambda(native))
temper.log("renamed " .. checked:delete() .. " " .. checked.local_ .. " " .. checked.end_)
local b = Builtins(4)
temper.log("builtins " .. b.hash .. " " .. b:get(1) .. " " .. b:set(3) .. " " .. b:map(5) .. " " .. b:format() .. " " .. b.int .. " " .. b:later())
temper.log(b:print())

return {
  both = both,
  viaRule = viaRule,
  Joined = Joined,
  Chained = Chained,
  Plain = Plain,
  OnlySteps = OnlySteps,
}
