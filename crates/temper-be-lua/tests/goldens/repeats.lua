local temper = require("temper-core")

---@param n integer
---@return integer
local function odds(n)
  local i = 0
  local sum = 0
  repeat
    repeat
      i = i + 1 > 2147483647 and i + 1 - 4294967296 or i + 1
      local bit_ = temper.band(i, 1)
      if bit_ == 0 then
        break
      end
      sum = sum + i < -2147483648 and sum + i + 4294967296 or (sum + i > 2147483647 and sum + i - 4294967296 or sum + i)
    until true
  until i >= n
  return sum
end

---@param n integer
---@return integer
local function pairs_(n)
  local count = 0
  local i = 0
  while i < n do
    local jump_rows
    repeat
      i = i + 1 > 2147483647 and i + 1 - 4294967296 or i + 1
      local j = 0
      while true do
        j = j + 1 > 2147483647 and j + 1 - 4294967296 or j + 1
        if j > i then
          jump_rows = "continue"
          break
        end
        count = count + 1 > 2147483647 and count + 1 - 4294967296 or count + 1
      end
      if jump_rows then
        break
      end
    until true
  end
  return count
end

---@param n integer
---@return integer
local function positive(n)
  if n < 0 then
    return temper.bubble()
  end
  return n
end

temper.log(tostring(odds(9)))
temper.log(tostring(pairs_(4)))
temper.log(tostring(positive(3)))

return {}
