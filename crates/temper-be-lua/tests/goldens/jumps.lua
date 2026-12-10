local temper = require("temper-core")

---@param n integer
---@return integer
local function search(n)
  local found = -1
  local i = 0
  while i < n do
    local jump
    local j = 0
    while true do
      if j >= n then
        break
      end
      if temper.int32_mul(i, j) == 6 then
        found = temper.int32_add(temper.int32_mul(i, 10), j)
        jump = "break"
        break
      end
      j = j + 1 > 2147483647 and j + 1 - 4294967296 or j + 1
    end
    if jump then
      break
    end
    i = i + 1 > 2147483647 and i + 1 - 4294967296 or i + 1
  end
  return found
end

---@param n integer
---@return integer
local function odds(n)
  local k = 0
  local sum = 0
  repeat
    repeat
      k = k + 1 > 2147483647 and k + 1 - 4294967296 or k + 1
      if temper.band(k, 1) == 0 then
        break
      end
      sum = sum + k < -2147483648 and sum + k + 4294967296 or (sum + k > 2147483647 and sum + k - 4294967296 or sum + k)
    until true
  until k >= n
  return sum
end

temper.log(tostring(search(5)))
temper.log(tostring(odds(9)))

return {}
