local temper = require("temper-core")

---@return integer[]
local function foo()
  return { 21 + 21 > 2147483647 and 21 + 21 - 4294967296 or 21 + 21, 42 }
end

local a = temper.list_get(foo(), 0)
local magicNumber = a

return { magicNumber = magicNumber }
