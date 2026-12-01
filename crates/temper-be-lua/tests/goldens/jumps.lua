local temper = require("temper-core")

---@param n integer
---@return integer
local function search(n)
  local found = -1
  local i = 0
  while i < n do
    local j = 0
    while true do
      if j >= n then
        break
      end
      if temper.int32_mul(i, j) == 6 then
        found = temper.int32_add(temper.int32_mul(i, 10), j)
        goto break_outer
      end
      j = temper.int32_add(j, 1)
    end
    i = temper.int32_add(i, 1)
  end
  ::break_outer::
  return found
end

---@param n integer
---@return integer
local function odds(n)
  local k = 0
  local sum = 0
  repeat
    k = temper.int32_add(k, 1)
    if temper.band(k, 1) == 0 then
      goto continue
    end
    sum = temper.int32_add(sum, k)
    ::continue::
  until k >= n
  return sum
end

---@return integer
local function tally()
  local total = 0
  local i = 0
  while true do
    i = temper.int32_add(i, 1)
    if i == 1 or i == 2 then
      goto continue
    elseif i == 6 then
      break
    else
      local step = temper.int32_add(i, 100)
      total = temper.int32_add(total, step)
    end
    ::continue::
  end
  return total
end

print(tostring(search(5)))
print(tostring(odds(9)))
print(tostring(tally()))

return {}
