local temper = require("temper-core")

local isEven

---@param how string
local function hello(how)
  temper.log("Called " .. how .. "!")
end

---@alias as-values.StringSink fun(s: string)

---@param f as-values.StringSink
local function callIt(f)
  f("by a function")
end

---@class as-values.DelayedFunction
---@field f as-values.StringSink
---@field callIt fun(self: as-values.DelayedFunction)

---@class as-values.DelayedFunction.type: temper.Type
---@operator call: as-values.DelayedFunction
local DelayedFunction = temper.type("as-values.DelayedFunction")

---@param this as-values.DelayedFunction
---@param f as-values.StringSink
function DelayedFunction.constructor(this, f)
  this.f = f
end

---@param this as-values.DelayedFunction
function DelayedFunction.methods.callIt(this)
  this.f("from a method")
end

---@param i integer
---@return boolean
local function isOdd(i)
  if i == 0 then
    return false
  else
    return isEven(i - 1 < -2147483648 and i - 1 + 4294967296 or i - 1)
  end
end

---@param i integer
---@return boolean
function isEven(i)
  if i == 0 then
    return true
  else
    return isOdd(i - 1 < -2147483648 and i - 1 + 4294967296 or i - 1)
  end
end

hello("directly")
callIt(hello)
DelayedFunction(hello):callIt()
temper.log("Is 5 even? " .. tostring(isEven(5)))
temper.log("Is 6 even? " .. tostring(isEven(6)))

return {}
