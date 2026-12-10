local temper = require("temper-core")

---@param values integer[]
---@return integer
local function sum(values)
  return temper.listed_reduce(values, function(a, b) return a + b < -2147483648 and a + b + 4294967296 or (a + b > 2147483647 and a + b - 4294967296 or a + b) end)
end

temper.log(tostring(sum({ 1, 2, 3 })))
temper.log("before")
temper.log(tostring(sum({})))
temper.log("not reached")

return {}
