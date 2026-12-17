local temper = require("temper-core")

---@param n integer
---@return integer
local function boom(n)
  if n > 0 then
    error("panic")
  end
  return n
end

temper.log("before")
boom(1)
temper.log("after")

return {}
