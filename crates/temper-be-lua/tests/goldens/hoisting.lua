local temper = require("temper-core")

---@type integer
local calls

---@param b boolean
---@return boolean
local function noisy(b)
  calls = temper.int32_add(calls, 1)
  return b
end

---@param n integer
---@return integer|temper.Null
local function half(n)
  if temper.int32_mod(n, 2) ~= 0 then
    return temper.null
  end
  return temper.int32_div(n, 2)
end

---@param c boolean
---@param a boolean
---@param b boolean
---@return boolean
local function pick(c, a, b)
  if noisy(c) then
    return a
  else
    return b
  end
end

---@param n integer
---@return boolean
local function isPos(n)
  return n > 0
end

---@param a boolean
---@param n integer
---@return boolean
local function both(a, n)
  if a then
    local subject = half(n)
    return isPos(temper.is_null(subject) and 0 or (subject --[[@as integer]]))
  else
    return false
  end
end

---@param a boolean
---@param n integer
---@return boolean
local function either(a, n)
  if a then
    return true
  else
    local subject = half(n)
    return isPos(temper.is_null(subject) and 0 or (subject --[[@as integer]]))
  end
end

---@param a integer
---@param b integer
---@return integer
local function sum(a, b)
  return temper.int32_add(a, b)
end

---@param x string|temper.Null
---@return string
local function label(x)
  local subject = half(3)
  return "got " .. (temper.is_null(x) and "nothing" or (x --[[@as string]])) .. " and " .. (temper.is_null(subject) and -1 or (subject --[[@as integer]]))
end

calls = 0
temper.log(tostring(pick(true, false, true)) .. " " .. tostring(pick(false, false, true)) .. " " .. calls)
temper.log(tostring(both(true, 4)) .. " " .. tostring(both(true, 3)) .. " " .. tostring(both(false, 4)))
temper.log(tostring(either(false, 4)) .. " " .. tostring(either(false, 3)) .. " " .. tostring(either(true, 3)))
local subject = half(8)
local subject2 = half(7)
temper.log(tostring(sum(temper.is_null(subject) and 0 or (subject --[[@as integer]]), temper.is_null(subject2) and 100 or (subject2 --[[@as integer]]))))
temper.log(label(temper.null))
temper.log(label("x"))

return {}
