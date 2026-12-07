local temper = require("temper-core")
local summary = require("core-shadows/mine").summary

---@param console integer
---@return integer
local function bump(console)
  return temper.int32_add(console, 1)
end

---@return integer
local function drops()
  local n = 0
  ---@return integer
  local function counted()
    n = temper.int32_add(n, 1)
    return n
  end
  counted()
  temper.int32_add(counted(), 1)
  local _ = counted() == 3
  local _ = { counted(), 4 }
  return n
end

temper.log(tostring(summary()))
local s = "core's string"
temper.log(s)
local xs = { 1, 2 }
temper.log(tostring(temper.list_length(xs)))
temper.log(tostring(bump(5)))
temper.log(tostring(drops()))

return {}
