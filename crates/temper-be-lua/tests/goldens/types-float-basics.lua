local temper = require("temper-core")
local int64_2147483647 = temper.int64_constructor(2147483647)
local int64_neg2147483648 = temper.int64_constructor(-2147483648)
local int64_9007199254740992 = temper.int64_constructor(2097152, 0)
local int64_0 = temper.int64_constructor(0)
local int64_1 = temper.int64_constructor(1)

---@param a number
---@param b number
---@return boolean
local function gt(a, b)
  return temper.float_cmp(a, b) > 0
end

---@param a number
---@param b number
---@return boolean
local function lt(a, b)
  return temper.float_cmp(a, b) < 0
end

---@param a number
---@param b number
---@return boolean
local function eq(a, b)
  return temper.float_eq(a, b)
end

---@param a number
---@param b number
---@return boolean
local function neq(a, b)
  return not temper.float_eq(a, b)
end

---@param a number
---@param b number
---@return number
local function add(a, b)
  return a + b
end

---@param string_ string
local function checkParse(string_)
  local subject2 = temper.string_tofloat64(string_)
  local subject = temper.is_null(subject2) and temper.null or temper.float64_tostring(subject2 --[[@as number]])
  local converted = temper.is_null(subject) and "failed" or (subject --[[@as string]])
  temper.log("Parse " .. string_ .. " -> " .. converted)
end

---@param string_ string
local function checkTiny(string_)
  local parsed = temper.string_tofloat64(string_)
  local positive = temper.is_null(parsed) and "failed" or tostring(temper.float_cmp(parsed --[[@as number]], 0.0) > 0)
  temper.log("Parse " .. string_ .. " > 0 -> " .. positive)
end

local negativeZero = -1 / math.huge
local zero = 0.0
local one = 1.0
local two = 2.0
local three = 3.0
if gt(one, zero) then
  temper.log("greater than")
end
if lt(zero, one) then
  temper.log("less than")
end
if eq(zero, one) then
  temper.log("equality is wrong")
end
if neq(zero, one) then
  temper.log("inequality")
end
temper.log(temper.float64_tostring(zero))
if neq(negativeZero, zero) then
  temper.log("zeroes not equal")
end
if lt(negativeZero, zero) then
  temper.log("negZero < zero")
end
if temper.float_eq(zero - zero, zero) then
  temper.log("zero subtraction")
end
if temper.float_eq(zero + zero, zero) then
  temper.log("zero addition")
end
if temper.float_eq(negativeZero - zero, negativeZero) then
  temper.log("negative zero minus zero is negative")
end
if temper.float_eq(negativeZero + zero, zero) then
  temper.log("negative zero plus zero is positive")
end
if temper.float_eq(zero - negativeZero, zero) then
  temper.log("zero minus negative zero is zero")
end
if temper.float_eq(zero + negativeZero, zero) then
  temper.log("zero plus negative zero is zero")
end
if temper.float_eq(negativeZero - negativeZero, zero) then
  temper.log("negative zero minus negative zero is zero")
end
if temper.float_eq(negativeZero + negativeZero, negativeZero) then
  temper.log("negative zero plus negative zero is negative zero")
end
temper.log(temper.float64_tostring(negativeZero))
local third = one / three
local half = one / two
local twoThirds = two / three
if gt(third, half) then
  temper.log("oops third > half")
end
if gt(half, twoThirds) then
  temper.log("oops half > twoThirds")
end
if neq(third * two, twoThirds) then
  temper.log("misaligned multiplication")
end
if neq(add(third, twoThirds), one) then
  temper.log("doesn't add back up")
end
temper.log(temper.float64_tostring(half))
temper.log(temper.float64_tostring(4.0 ^ -half))
temper.log(temper.float64_tostring(third))
temper.log(temper.float64_tostring(twoThirds))
temper.log(temper.float64_tostring(one))
local almostBig = 1e25 * one
temper.log(temper.float64_tostring(almostBig))
local big = 99999999999999.0 * 999999999999.0
temper.log(temper.float64_tostring(big))
local bigger = big * big * big * big * big * big * big * big
temper.log(temper.float64_tostring(bigger))
local middling = -1500.0 * one
temper.log(temper.float64_tostring(middling) .. " " .. temper.float64_tostring(1000000.0 * one) .. " " .. temper.float64_tostring(9999999.0 * one) .. " " .. temper.float64_tostring(0.001 * one))
temper.log(temper.float64_tostring(1e21 * one) .. " " .. temper.float64_tostring(1.5e-10 * one) .. " " .. temper.float64_tostring(2e23 * one))
local biggest = bigger * bigger * bigger * bigger * bigger * bigger
temper.log("biggest " .. temper.float64_tostring(biggest))
local tiniest = one / biggest
temper.log("tiniest " .. temper.float64_tostring(tiniest))
local negativeInfinity = biggest * -1.0
temper.log("negative infinity " .. temper.float64_tostring(negativeInfinity))
local infinity = math.huge
temper.log(temper.float64_tostring(infinity))
temper.log("processed an infinity")
local nan = 0.0 / 0.0
temper.log(temper.float64_tostring(nan))
if temper.float_cmp(nan, infinity) > 0 then
  temper.log("NaN is biggest")
else
  temper.log("Infinity is biggest")
end
temper.log("NaN == NaN? " .. tostring(temper.float_eq(nan, 0.0 / 0.0)))
temper.log("Int to float: " .. temper.float64_tostring(temper.int32_tofloat64(temper.float64_toint32unsafe(two))))
temper.log("Positive to int: " .. temper.float64_toint32unsafe(4.9 * one))
temper.log("Negative to int: " .. temper.float64_toint32unsafe(-4.9 * one))
local subject2 = temper.float64_toint32(infinity)
local subject = temper.is_null(subject2) and temper.null or tostring(subject2 --[[@as integer]])
temper.log("Infinity to int: " .. (temper.is_null(subject) and "no" or (subject --[[@as string]])))
local subject4 = temper.float64_toint32(0.0 / 0.0)
local subject3 = temper.is_null(subject4) and temper.null or tostring(subject4 --[[@as integer]])
temper.log("NaN to int: " .. (temper.is_null(subject3) and "no" or (subject3 --[[@as string]])))
local oneInt64 = temper.float64_toint64unsafe(one)
local notSoBig = int64_2147483647 * oneInt64
local notSoSmall = int64_neg2147483648 * oneInt64
local slightlyBigger = temper.float64_toint64unsafe(temper.int64_tofloat64unsafe(notSoBig) + 1.5)
local slightlySmaller = temper.float64_toint64unsafe(temper.int64_tofloat64unsafe(notSoSmall) - 1.5)
local subject5 = temper.float64_toint64(one)
local tooBigForFloat64 = int64_9007199254740992 * (temper.is_null(subject5) and int64_0 or (subject5 --[[@as integer]]))
local okToConvert64 = temper.int64_tofloat64unsafe(tooBigForFloat64 - int64_1)
local sneakyBig = okToConvert64 + 1.0
temper.log("Bigger to Int64: " .. temper.int64_tostring(slightlyBigger))
temper.log("Smaller to Int64: " .. temper.int64_tostring(slightlySmaller))
temper.log("Barely ok to Int64: " .. temper.int64_tostring(temper.float64_toint64unsafe(okToConvert64)))
local subject7 = temper.float64_toint64(sneakyBig)
local subject6 = temper.is_null(subject7) and temper.null or temper.int64_tostring(subject7 --[[@as integer]])
temper.log("Sneaky big to Int64: " .. (temper.is_null(subject6) and "no" or (subject6 --[[@as string]])))
local subject9 = temper.int64_tofloat64(tooBigForFloat64)
local subject8 = temper.is_null(subject9) and temper.null or temper.float64_tostring(subject9 --[[@as number]])
temper.log("Too big Int64 to Float64: " .. (temper.is_null(subject8) and "no" or (subject8 --[[@as string]])))
local subject11 = temper.float64_toint64(infinity)
local subject10 = temper.is_null(subject11) and temper.null or temper.int64_tostring(subject11 --[[@as integer]])
temper.log("Infinity to Int64: " .. (temper.is_null(subject10) and "no" or (subject10 --[[@as string]])))
local subject13 = temper.float64_toint64(0.0 / 0.0)
local subject12 = temper.is_null(subject13) and temper.null or temper.int64_tostring(subject13 --[[@as integer]])
temper.log("NaN to Int64: " .. (temper.is_null(subject12) and "no" or (subject12 --[[@as string]])))
checkParse("-1.5")
checkParse("-0")
checkParse("2.0")
checkParse("2")
checkParse(" 2 ")
checkParse("5e-1")
checkParse("NaN")
checkParse("-Infinity")
checkTiny("2.225e-308")
checkTiny("5e-324")
checkParse("1e-400")
checkParse("-1e-400")
checkParse("2.")
checkParse(".2")
checkParse("2.0.0")
checkParse("-inf")
checkParse("totally")

return {}
