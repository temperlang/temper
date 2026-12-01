local temper = require("temper-core")

---@param x integer
---@return integer
local function good(x)
  return temper.int32_add(x, 1)
end

---@param x integer
---@return integer
local function mismatched(x)
  local s = x
  return 1
end

---@return integer
local function undeclared()
  error("panic")
end

---@param x any
---@return integer
local function unknownType(x)
  return 1
end

---@param x integer
---@return integer
local function afterUnclosed(x)
  return temper.int32_mul(x, 3)
end

---@class errors.Box
---@field value integer
---@field get fun(self: errors.Box): integer
---@field bad fun(self: errors.Box): string

---@class errors.Box.type: temper.Type
---@operator call: errors.Box
local Box = temper.type("errors.Box")

---@param this errors.Box
---@param value integer
function Box.constructor(this, value)
  this.value = value
end

---@param this errors.Box
---@return integer
function Box.methods.get(this)
  return this.value
end

---@param this errors.Box
---@return string
function Box.methods.bad(this)
  return this.value
end

local box = Box(3)
temper.log(good(1) .. " " .. unknownType(1) .. " " .. afterUnclosed(2) .. " " .. box:get())
temper.log(tostring(mismatched(1)))
temper.log(tostring(undeclared()))

return { good = good }
