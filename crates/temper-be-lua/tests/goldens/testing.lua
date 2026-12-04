local temper = require("temper-core")

---@param n integer
---@return integer
local function twice(n)
  return temper.int32_mul(n, 2)
end

---@alias testing.Step fun(n: integer): integer

---@param f testing.Step
---@param n integer
---@return integer
local function stepped(f, n)
  return f(n)
end

temper.log("init " .. stepped(twice, 1))

return { twice = twice, ["$test"] = { twice = twice, stepped = stepped } }
