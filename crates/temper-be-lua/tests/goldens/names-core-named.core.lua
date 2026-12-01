local temper = require("temper-core")

---@param who string
---@return string
local function greet(who)
  return "hello from " .. who
end

---@param n integer
---@param d integer
---@return integer
local function share(n, d)
  if d == 0 then
    return 0
  else
    return temper.int32_div(n, d)
  end
end

return { greet = greet, share = share }
