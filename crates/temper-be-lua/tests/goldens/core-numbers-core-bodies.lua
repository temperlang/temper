local temper = require("temper-core")
local int64_9223372036854775807 = temper.int64_constructor(2147483647, 4294967295)
local int64_1 = temper.int64_constructor(1)

---@type integer[]
local digits

---@param bits integer
---@return number
local function float64FromFloat32Bits(bits)
  local exponent = temper.band(temper.shr32(bits, 23), 255)
  local fraction = temper.int32_tofloat64(temper.band(bits, 8388607))
  local magnitude = math.huge
  if exponent == 255 and not temper.float_eq(fraction, 0.0) then
    return 0.0 / 0.0
  end
  if exponent ~= 255 then
    local p1 = 2.0
    local p2 = p1 * p1
    local p4 = p2 * p2
    local p8 = p4 * p4
    local p16 = p8 * p8
    local p32 = p16 * p16
    local p64 = p32 * p32
    local p128 = p64 * p64
    local h1 = 0.5
    local h4 = h1 * h1 * h1 * h1
    local h16 = h4 * h4 * h4 * h4
    local h128 = h16 * h16 * h16 * h16 * h16 * h16 * h16 * h16
    local scale = exponent
    magnitude = fraction
    if exponent ~= 0 then
      magnitude = fraction + p16 * p4 * p2 * p1
      scale = scale - 1 < -2147483648 and scale - 1 + 4294967296 or scale - 1
    end
    magnitude = magnitude * (h128 * h16 * h4 * h1)
    if scale >= 128 then
      magnitude = magnitude * p128
      scale = scale - 128 < -2147483648 and scale - 128 + 4294967296 or scale - 128
    end
    if scale >= 64 then
      magnitude = magnitude * p64
      scale = scale - 64 < -2147483648 and scale - 64 + 4294967296 or scale - 64
    end
    if scale >= 32 then
      magnitude = magnitude * p32
      scale = scale - 32 < -2147483648 and scale - 32 + 4294967296 or scale - 32
    end
    if scale >= 16 then
      magnitude = magnitude * p16
      scale = scale - 16 < -2147483648 and scale - 16 + 4294967296 or scale - 16
    end
    if scale >= 8 then
      magnitude = magnitude * p8
      scale = scale - 8 < -2147483648 and scale - 8 + 4294967296 or scale - 8
    end
    if scale >= 4 then
      magnitude = magnitude * p4
      scale = scale - 4 < -2147483648 and scale - 4 + 4294967296 or scale - 4
    end
    if scale >= 2 then
      magnitude = magnitude * p2
      scale = scale - 2 < -2147483648 and scale - 2 + 4294967296 or scale - 2
    end
    if scale >= 1 then
      magnitude = magnitude * p1
    end
  end
  if bits < 0 then
    return -magnitude
  else
    return magnitude
  end
end

---@param float64 number
---@return integer
local function float64ToFloat32Bits(float64)
  if temper.float_eq(float64, 0.0 / 0.0) then
    return 2143289344
  end
  local sign = 0
  local a = float64
  if temper.float_cmp(a, 0.0) < 0 then
    sign = -2147483647 - 1 < -2147483648 and -2147483647 - 1 + 4294967296 or -2147483647 - 1
    a = -a
  end
  local p1 = 2.0
  local p2 = p1 * p1
  local p4 = p2 * p2
  local p8 = p4 * p4
  local p16 = p8 * p8
  local p32 = p16 * p16
  local p64 = p32 * p32
  local p128 = p64 * p64
  if temper.float_cmp(a, p128) >= 0 then
    return temper.bor(sign, 2139095040)
  end
  local whole = p32 * p16 * p4
  if temper.float_cmp(a * p128, p2) < 0 then
    local units = a * p128 * p16 * p4 * p1
    return temper.bor(sign, temper.float64_toint32unsafe(units + whole - whole))
  end
  local h1 = 0.5
  local h2 = h1 * h1
  local h4 = h2 * h2
  local h8 = h4 * h4
  local h16 = h8 * h8
  local h32 = h16 * h16
  local h64 = h32 * h32
  local h128 = h64 * h64
  local m = a * p128 * h2
  local exponent = -126.0
  if temper.float_cmp(m, p128) >= 0 then
    m = m * h128
    exponent = exponent + 128.0
  end
  if temper.float_cmp(m, p64) >= 0 then
    m = m * h64
    exponent = exponent + 64.0
  end
  if temper.float_cmp(m, p32) >= 0 then
    m = m * h32
    exponent = exponent + 32.0
  end
  if temper.float_cmp(m, p16) >= 0 then
    m = m * h16
    exponent = exponent + 16.0
  end
  if temper.float_cmp(m, p8) >= 0 then
    m = m * h8
    exponent = exponent + 8.0
  end
  if temper.float_cmp(m, p4) >= 0 then
    m = m * h4
    exponent = exponent + 4.0
  end
  if temper.float_cmp(m, p2) >= 0 then
    m = m * h2
    exponent = exponent + 2.0
  end
  if temper.float_cmp(m, p1) >= 0 then
    m = m * h1
    exponent = exponent + 1.0
  end
  local unit = p16 * p4 * p2 * p1
  local significand = m * unit + whole - whole
  return temper.bor(sign, temper.float64_toint32unsafe((exponent + 126.0) * unit + significand))
end

---@param float64 number
---@return number
local function float64RoundToFloat32(float64)
  return float64FromFloat32Bits(float64ToFloat32Bits(float64))
end

---@param index integer
---@return integer
local function from(index)
  return temper.listed_reducefromindex(digits, 100, index, function(s, n) return temper.int32_add(temper.int32_mul(s, 10), n) end)
end

---@param x number
---@return string
local function bitsHex(x)
  return temper.int64_tostring(temper.float64_tobits(x), 16)
end

---@param x number
---@return boolean
local function backFromBits(x)
  return temper.float_eq(temper.float64_frombits(temper.float64_tobits(x)), x)
end

local one = 1
local big = temper.int32_mul(2147483647, one)
local small = temper.int32_mul(-2147483648, one)
temper.log((big + 1 > 2147483647 and big + 1 - 4294967296 or big + 1) .. " " .. (small - 1 < -2147483648 and small - 1 + 4294967296 or small - 1) .. " " .. (one + 1 > 2147483647 and one + 1 - 4294967296 or one + 1) .. " " .. (one - 1 < -2147483648 and one - 1 + 4294967296 or one - 1) .. " " .. (small + 1 > 2147483647 and small + 1 - 4294967296 or small + 1) .. " " .. (big - 1 < -2147483648 and big - 1 + 4294967296 or big - 1))
local one64 = temper.int32_toint64(one)
local big64 = int64_9223372036854775807 * one64
local small64 = temper.int64_unm(big64) - one64
temper.log(temper.int64_tostring(big64 + int64_1) .. " " .. temper.int64_tostring(small64 - int64_1) .. " " .. temper.int64_tostring(one64 - int64_1))
temper.log(temper.int64_tostring(big64 * (one64 + one64)) .. " " .. temper.int64_tostring(small64 - one64) .. " " .. temper.int64_tostring(small64 * small64))
local zero = one - one < -2147483648 and one - one + 4294967296 or (one - one > 2147483647 and one - one - 4294967296 or one - one)
temper.log(temper.int32_signum(big) .. " " .. temper.int32_signum(small) .. " " .. temper.int32_signum(zero) .. " " .. temper.int32_signum(one) .. " " .. temper.int32_signum(zero - one < -2147483648 and zero - one + 4294967296 or (zero - one > 2147483647 and zero - one - 4294967296 or zero - one)) .. " " .. temper.int32_signum(small + 1 > 2147483647 and small + 1 - 4294967296 or small + 1))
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
local bitsOf = { 1.5, -1 / math.huge, 2.0 ^ -1074.0, inf }
temper.log(temper.listed_join(bitsOf, " ", function(x) return bitsHex(x) end))
temper.log(temper.listed_join(bitsOf, " ", function(x) return tostring(backFromBits(x)) end))
local read32 = float64FromFloat32Bits(1051372203)
local rounded32 = float64RoundToFloat32(0.3333333333333333)
temper.log(bitsHex(read32) .. " " .. bitsHex(rounded32))
temper.log(bitsHex(nan))
temper.log(tostring(temper.listed_reducefromindex(digits, 0, -1, function(s, n) return s + 1 > 2147483647 and s + 1 - 4294967296 or s + 1 end)))

return {}
