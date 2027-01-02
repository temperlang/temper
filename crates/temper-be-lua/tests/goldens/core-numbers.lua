local temper = require("temper-core")
local int64_9223372036854775807 = temper.int64_constructor(2147483647, 4294967295)
local int64_1 = temper.int64_constructor(1)
local int64_4294967295 = temper.int64_constructor(0, 4294967295)

---@type integer[]
local digits

---@param index integer
---@return integer
local function from(index)
  return temper.listed_reducefromindex(digits, 100, index, function(s, n) return temper.int32_add(temper.int32_mul(s, 10), n) end)
end

local one = 1
local big = temper.int32_mul(2147483647, one)
local small = temper.int32_mul(-2147483648, one)
temper.log(temper.int32_add(big, 1) .. " " .. temper.int32_sub(small, 1) .. " " .. temper.int32_add(one, 1) .. " " .. temper.int32_sub(one, 1) .. " " .. temper.int32_add(small, 1) .. " " .. temper.int32_sub(big, 1))
local one64 = temper.int32_toint64(one)
local big64 = int64_9223372036854775807 * one64
local small64 = temper.int64_unm(big64) - one64
temper.log(temper.int64_tostring(big64 + int64_1) .. " " .. temper.int64_tostring(small64 - int64_1) .. " " .. temper.int64_tostring(one64 - int64_1))
local zero = temper.int32_sub(one, one)
temper.log(temper.int32_signum(big) .. " " .. temper.int32_signum(small) .. " " .. temper.int32_signum(zero) .. " " .. temper.int32_signum(one) .. " " .. temper.int32_signum(temper.int32_sub(zero, one)) .. " " .. temper.int32_signum(temper.int32_add(small, 1)))
digits = { 1, 2, 3 }
temper.log(from(0) .. " " .. from(1) .. " " .. from(3) .. " " .. from(7))
local inf = 1e308 * 10.0
local nan = inf - inf
local ninf = 0.0 - inf
temper.log(tostring(temper.float64_near(nan, nan)) .. " " .. tostring(temper.float64_near(inf, inf)) .. " " .. tostring(temper.float64_near(ninf, ninf)) .. " " .. tostring(temper.float64_near(nan, 1.0)) .. " " .. tostring(temper.float64_near(1.0, nan)))
temper.log(tostring(temper.float64_near(inf, 1.0)) .. " " .. tostring(temper.float64_near(inf, ninf)) .. " " .. tostring(temper.float64_near(inf, 1.0, 0.0, 0.0)) .. " " .. tostring(temper.float64_near(inf, inf, 0.0, 0.0)) .. " " .. tostring(temper.float64_near(inf, 1.0, 1.0, inf)) .. " " .. tostring(temper.float64_near(1.0, ninf, 1.0, inf)))
temper.log(tostring(temper.float64_near(1.0, 1.5, nan, 1.0)) .. " " .. tostring(temper.float64_near(1.0, 1.5, 1.0, nan)) .. " " .. tostring(temper.float64_near(1.0, 1.0, nan, nan)) .. " " .. tostring(temper.float64_near(-1 / math.huge, 0.0, 0.0, 0.0)))
temper.log(tostring(temper.float64_near(1.0, 1.0 + 1e-10)) .. " " .. tostring(temper.float64_near(1.0, 1.1)) .. " " .. tostring(temper.float64_near(1.0, 1.1, 0.2)) .. " " .. tostring(temper.float64_near(0.0, 1e-300, 1e-9, 1e-12)))
temper.log(tostring(temper.float_eq(temper.float64_max(nan, 1.0), nan)) .. " " .. tostring(temper.float_eq(temper.float64_max(1.0, nan), nan)) .. " " .. tostring(temper.float_eq(temper.float64_min(nan, 1.0), nan)) .. " " .. tostring(temper.float_eq(temper.float64_min(1.0, nan), nan)))
temper.log(tostring(temper.float_eq(temper.int64_tofloat64unsafe(int64_4294967295), 4294967295.0)) .. " " .. temper.int64_toint32unsafe(int64_4294967295))
temper.log(tostring(temper.listed_reducefromindex(digits, 0, -1, function(s, n) return temper.int32_add(s, 1) end)))

return {}
