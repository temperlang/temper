local temper = require("temper-core")

---@param values integer[]
---@return integer
local function sum(values)
  return temper.listed_reduce(values, function(a, b) return temper.int32_add(a, b) end)
end

temper.log(tostring(sum({ 1, 2, 3 })))
temper.log("before")
temper.log(tostring(sum({})))
temper.log("not reached")

return {}
