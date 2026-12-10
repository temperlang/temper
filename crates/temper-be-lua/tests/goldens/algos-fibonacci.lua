local temper = require("temper-core")

---@param i integer
---@return integer
local function fib(i)
  local a = 0
  local b = 1
  while i > 0 do
    local c = a + b < -2147483648 and a + b + 4294967296 or (a + b > 2147483647 and a + b - 4294967296 or a + b)
    a = b
    b = c
    i = i - 1 < -2147483648 and i - 1 + 4294967296 or i - 1
  end
  return a
end

local zero = 0
temper.log("fib(1)=" .. fib(zero + 1 > 2147483647 and zero + 1 - 4294967296 or zero + 1))
temper.log("fib(10)=" .. fib(zero + 10 > 2147483647 and zero + 10 - 4294967296 or zero + 10))
temper.log("fib(20)=" .. fib(zero + 20 > 2147483647 and zero + 20 - 4294967296 or zero + 20))

return {}
