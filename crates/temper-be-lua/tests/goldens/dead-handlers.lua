local temper = require("temper-core")

---@param n integer
---@return integer
local function caught(n)
  return temper.int32_add(n, 1)
end

---@param n integer
---@return integer
local function orElse(n)
  return temper.int32_add(n, 2)
end

temper.log(tostring(caught(1)))
temper.log(tostring(orElse(1)))
temper.log("caught")
temper.log("or else")

return {}
