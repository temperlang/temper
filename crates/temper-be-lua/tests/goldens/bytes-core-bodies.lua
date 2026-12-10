local temper = require("temper-core")
local int64_4294967295 = temper.int64_constructor(0, 4294967295)
local int64_16909060 = temper.int64_constructor(16909060)
local int64_neg9223372036854775807 = temper.int64_constructor(-2147483648, 1)
local int64_1 = temper.int64_constructor(1)
local int64_9223372036854775807 = temper.int64_constructor(2147483647, 4294967295)
local int64_neg1 = temper.int64_constructor(-1)
local int64_72623859790382856 = temper.int64_constructor(16909060, 84281096)

---@type integer
local int32Min
---@type integer
local int64Min
---@type number
local two
---@type number
local largest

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

---@param bytesBuilder temper.BytesBuilder
---@param value number
local function bytesBuilderAppendF32Be(bytesBuilder, value)
  temper.bytesbuilder_appendi32be(bytesBuilder, float64ToFloat32Bits(value))
end

---@param bytesBuilder temper.BytesBuilder
---@param value number
local function bytesBuilderAppendF32Le(bytesBuilder, value)
  temper.bytesbuilder_appendi32le(bytesBuilder, float64ToFloat32Bits(value))
end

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

---@param bytes string
---@param offset integer
---@return number
local function bytesGetF32Be(bytes, offset)
  return float64FromFloat32Bits(temper.bytes_geti32be(bytes, offset))
end

---@param bytes string
---@param offset integer
---@return number
local function bytesGetF32Le(bytes, offset)
  return float64FromFloat32Bits(temper.bytes_geti32le(bytes, offset))
end

---@param bytes string
---@param at integer
---@return integer
local function utf8SequenceLength(bytes, at)
  local lead = at >= 0 and string.byte(bytes, at + 1) or temper.bytes_get(bytes, at)
  if lead < 128 then
    return 1
  end
  ---@type integer
  local length
  local low = 128
  local high = 191
  if 194 <= lead and lead <= 223 then
    length = 2
  elseif 224 <= lead and lead <= 239 then
    length = 3
    if lead == 224 then
      low = 160
    elseif lead == 237 then
      high = 159
    end
  elseif 240 <= lead and lead <= 244 then
    length = 4
    if lead == 240 then
      low = 144
    elseif lead == 244 then
      high = 143
    end
  else
    return -1
  end
  local available = temper.int32_sub(#bytes, at)
  if available < 2 then
    return -1
  end
  local second = temper.bytes_get(bytes, at + 1 > 2147483647 and at + 1 - 4294967296 or at + 1)
  if second < low or second > high then
    return -1
  end
  if length == 2 then
    return 2
  end
  if available < 3 then
    return -2
  end
  local third = temper.bytes_get(bytes, at + 2 > 2147483647 and at + 2 - 4294967296 or at + 2)
  if third < 128 or third > 191 then
    return -2
  end
  if length == 3 then
    return 3
  end
  if available < 4 then
    return -3
  end
  local fourth = temper.bytes_get(bytes, at + 3 > 2147483647 and at + 3 - 4294967296 or at + 3)
  if fourth < 128 or fourth > 191 then
    return -3
  end
  return 4
end

---@param bytes string
---@param begin integer
---@return integer
local function utf8ValidUntil(bytes, begin)
  local end_ = #bytes
  local at = begin
  while at < end_ do
    if (at >= 0 and string.byte(bytes, at + 1) or temper.bytes_get(bytes, at)) < 128 then
      at = at + 1 > 2147483647 and at + 1 - 4294967296 or at + 1
    else
      local length = utf8SequenceLength(bytes, at)
      if length < 0 then
        return at
      end
      at = at + length < -2147483648 and at + length + 4294967296 or (at + length > 2147483647 and at + length - 4294967296 or at + length)
    end
  end
  return end_
end

---@param bytes string
---@return string
local function stringFromUtf8(bytes)
  local end_ = #bytes
  if utf8ValidUntil(bytes, 0) < end_ then
    return temper.bubble()
  end
  return temper.fromvalidutf8(bytes, 0, end_)
end

---@param bytes string
---@return string
local function stringFromUtf8Lossy(bytes)
  local end_ = #bytes
  local bad = utf8ValidUntil(bytes, 0)
  if bad == end_ then
    return temper.fromvalidutf8(bytes, 0, end_)
  end
  local out = temper.stringbuilder_constructor()
  local at = 0
  while bad < end_ do
    temper.stringbuilder_append(out, temper.fromvalidutf8(bytes, at, bad))
    temper.stringbuilder_append(out, "�")
    at = temper.int32_sub(bad, utf8SequenceLength(bytes, bad))
    bad = utf8ValidUntil(bytes, at)
  end
  temper.stringbuilder_append(out, temper.fromvalidutf8(bytes, at, end_))
  return temper.stringbuilder_tostring(out)
end

---@param b string
---@return string
local function toHex(b)
  local out = temper.stringbuilder_constructor()
  do
    local i = 0
    while i < #b do
      local v = i >= 0 and string.byte(b, i + 1) or temper.bytes_get(b, i)
      if v < 16 then
        temper.stringbuilder_append(out, "0")
      end
      temper.stringbuilder_append(out, temper.int32_tostring(v, 16))
      i = i + 1 > 2147483647 and i + 1 - 4294967296 or i + 1
    end
  end
  return temper.stringbuilder_tostring(out)
end

---@param f fun(arg0: temper.BytesBuilder)
---@return string
local function built(f)
  local b = temper.bytesbuilder_constructor()
  f(b)
  return temper.bytesbuilder_tobytes(b)
end

---@param s string
---@return string
local function codes(s)
  local out = temper.stringbuilder_constructor()
  do
    local i = 1
    while temper.string_hasindex(s, i) do
      local c = temper.string_get(s, i)
      i = temper.string_next(s, i)
      temper.stringbuilder_append(out, " " .. temper.int32_tostring(c, 16))
    end
  end
  return temper.stringbuilder_tostring(out)
end

---@param values integer[]
---@return string
local function bad(values)
  ---@param b temper.BytesBuilder
  local function fn(b)
    do
      local length = temper.list_length(values)
      local i = 0
      while i < length do
        local v = temper.list_get(values, i)
        i = i + 1 > 2147483647 and i + 1 - 4294967296 or i + 1
        temper.bytesbuilder_appendu8(b, v)
      end
    end
  end
  return built(fn)
end

local bytes2 = "\000\255\127"
local bytes3 = "\202\254"
local bytes4 = "\000\001\002\003\004\005\006\007\008\009\010\011\012\013\014\015\016\017\018\019\020\021\022\023\024\025\026\027\028\029\030\031 !\"#$%&'()*+,-./0123456789:;<=>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\\]^_`abcdefghijklmnopqrstuvwxyz{|}~\127\128\129\130\131\132\133\134\135\136\137\138\139\140\141\142\143\144\145\146\147\148\149\150\151\152\153\154\155\156\157\158\159\160\161\162\163\164\165\166\167\168\169\170\171\172\173\174\175\176\177\178\179\180\181\182\183\184\185\186\187\188\189\190\191\192\193\194\195\196\197\198\199\200\201\202\203\204\205\206\207\208\209\210\211\212\213\214\215\216\217\218\219\220\221\222\223\224\225\226\227\228\229\230\231\232\233\234\235\236\237\238\239\240\241\242\243\244\245\246\247\248\249\250\251\252\253\254\255"

---@param b temper.BytesBuilder
local function fn(b)
  temper.bytesbuilder_appendu8(b, 97)
  temper.bytesbuilder_appendu8(b, 98)
  temper.bytesbuilder_appendu8(b, 99)
end

local abc = built(fn)
local same = built(function(b) temper.bytesbuilder_appendutf8(b, "abc") end)
local joined = temper.bytes_concat({ temper.bytes_slice(abc, 0, 1), temper.bytes_slice(abc, 1, 3) })
temper.log(#abc .. " " .. (0 >= 0 and string.byte(abc, 0 + 1) or temper.bytes_get(abc, 0)) .. " " .. (2 >= 0 and string.byte(abc, 2 + 1) or temper.bytes_get(abc, 2)) .. " " .. toHex(temper.bytes_slice(abc, 1, 9)) .. " [" .. toHex(temper.bytes_slice(abc, 2, 1)) .. "]")
temper.log(tostring(abc == same) .. " " .. tostring(abc == joined) .. " " .. tostring(abc == temper.bytes_slice(abc, 0, 2)) .. " " .. tostring(abc ~= same))
local literal = bytes2

---@param b temper.BytesBuilder
local function fn3(b)
  temper.bytesbuilder_appendu8(b, 0)
  temper.bytesbuilder_appendu8(b, 255)
  temper.bytesbuilder_appendu8(b, 127)
end

temper.log(tostring(literal == built(fn3)) .. " " .. toHex(bytes3))
local every = bytes4

---@param b temper.BytesBuilder
local function fn4(b)
  do
    local i = 0
    while i < 256 do
      temper.bytesbuilder_appendu8(b, i)
      i = i + 1 > 2147483647 and i + 1 - 4294967296 or i + 1
    end
  end
end

temper.log(#every .. " " .. (0 >= 0 and string.byte(every, 0 + 1) or temper.bytes_get(every, 0)) .. " " .. (127 >= 0 and string.byte(every, 127 + 1) or temper.bytes_get(every, 127)) .. " " .. (255 >= 0 and string.byte(every, 255 + 1) or temper.bytes_get(every, 255)) .. " " .. tostring(every == built(fn4)))
local b = temper.bytesbuilder_constructor()
temper.bytesbuilder_appendu8(b, 1)
local first = temper.bytesbuilder_tobytes(b)
temper.bytesbuilder_setu8(b, 0, 2)
temper.bytesbuilder_appendu16be(b, 0)
temper.bytesbuilder_appendutf8(b, "hi")
temper.bytesbuilder_setu16be(b, 1, temper.int32_sub(temper.bytesbuilder_length(b), 3))
temper.log(toHex(first) .. " " .. toHex(temper.bytesbuilder_tobytes(b)))

---@param b temper.BytesBuilder
local function fn5(b)
  temper.bytesbuilder_appendu8(b, 0)
  temper.bytesbuilder_appendu8(b, 255)
  temper.bytesbuilder_appendi8(b, -128)
  temper.bytesbuilder_appendi8(b, 127)
end

temper.log(toHex(built(fn5)))

---@param b temper.BytesBuilder
local function fn6(b)
  temper.bytesbuilder_appendu16be(b, 4660)
  temper.bytesbuilder_appendu16le(b, 4660)
  temper.bytesbuilder_appendu16le(b, 65535)
end

temper.log(toHex(built(fn6)))

---@param b temper.BytesBuilder
local function fn7(b)
  temper.bytesbuilder_appendi16be(b, -2)
  temper.bytesbuilder_appendi16le(b, -32768)
  temper.bytesbuilder_appendi16be(b, 32767)
end

temper.log(toHex(built(fn7)))
int32Min = -2147483647 - 1 < -2147483648 and -2147483647 - 1 + 4294967296 or -2147483647 - 1

---@param b temper.BytesBuilder
local function fn8(b)
  temper.bytesbuilder_appendi32be(b, int32Min)
  temper.bytesbuilder_appendi32le(b, int32Min)
  temper.bytesbuilder_appendi32be(b, 2147483647)
end

temper.log(toHex(built(fn8)))

---@param b temper.BytesBuilder
local function fn9(b)
  temper.bytesbuilder_appendu32be(b, int64_4294967295)
  temper.bytesbuilder_appendu32le(b, int64_16909060)
end

temper.log(toHex(built(fn9)))
int64Min = int64_neg9223372036854775807 - int64_1

---@param b temper.BytesBuilder
local function fn10(b)
  temper.bytesbuilder_appendi64be(b, int64Min)
  temper.bytesbuilder_appendi64le(b, int64_9223372036854775807)
end

temper.log(toHex(built(fn10)))

---@param b temper.BytesBuilder
local function fn11(b)
  temper.bytesbuilder_appendu64bitsbe(b, int64_neg1)
  temper.bytesbuilder_appendu64bitsle(b, int64_72623859790382856)
end

temper.log(toHex(built(fn11)))

---@param b temper.BytesBuilder
local function fn12(b)
  temper.bytesbuilder_appendu8(b, 128)
  temper.bytesbuilder_appendu16le(b, 65534)
  temper.bytesbuilder_appendu32be(b, int64_4294967295)
  temper.bytesbuilder_appendi64le(b, int64Min)
  temper.bytesbuilder_appendu64bitsbe(b, int64_neg1)
end

local w = built(fn12)
temper.log((0 >= 0 and string.byte(w, 0 + 1) or temper.bytes_get(w, 0)) .. " " .. temper.bytes_geti8(w, 0) .. " " .. temper.bytes_getu16le(w, 1) .. " " .. temper.bytes_geti16le(w, 1) .. " " .. temper.bytes_getu16be(w, 1))
temper.log(temper.int64_tostring(temper.bytes_getu32be(w, 3)) .. " " .. temper.bytes_geti32be(w, 3) .. " " .. temper.int64_tostring(temper.bytes_getu32le(w, 3)))
temper.log(temper.int64_tostring(temper.bytes_geti64le(w, 7)) .. " " .. temper.int64_tostring(temper.bytes_geti64be(w, 7)) .. " " .. temper.int64_tostring(temper.bytes_getu64bitsbe(w, 15)) .. " " .. temper.int64_tostring(temper.bytes_getu64bitsle(w, 15)))
two = 2.0
largest = (two - two ^ -23.0) * two ^ 127.0

---@param b temper.BytesBuilder
local function fn13(b)
  bytesBuilderAppendF32Be(b, 0.3333333333333333)
  bytesBuilderAppendF32Be(b, 1.0 + two ^ -24.0)
  bytesBuilderAppendF32Be(b, 1.0 + 3.0 * two ^ -24.0)
  bytesBuilderAppendF32Be(b, largest)
  bytesBuilderAppendF32Be(b, largest + two ^ 102.0)
  bytesBuilderAppendF32Be(b, largest + two ^ 103.0)
  bytesBuilderAppendF32Le(b, -1 / math.huge)
  bytesBuilderAppendF32Be(b, math.huge)
  bytesBuilderAppendF32Be(b, -math.huge)
  bytesBuilderAppendF32Be(b, 0.0 / 0.0)
end

local f32s = built(fn13)
do
  local i = 0
  while i < #f32s do
    temper.log(toHex(temper.bytes_slice(f32s, i, i + 4 > 2147483647 and i + 4 - 4294967296 or i + 4)))
    i = i + 4 > 2147483647 and i + 4 - 4294967296 or i + 4
  end
end
temper.log(temper.float64_tostring(bytesGetF32Be(f32s, 0)) .. " " .. tostring(temper.float_eq(bytesGetF32Be(f32s, 12), largest)) .. " " .. temper.float64_tostring(bytesGetF32Le(f32s, 24)) .. " " .. temper.float64_tostring(bytesGetF32Be(f32s, 36)))

---@param b temper.BytesBuilder
local function fn14(b)
  temper.bytesbuilder_appendf64be(b, 1.5)
  temper.bytesbuilder_appendf64le(b, -1 / math.huge)
  temper.bytesbuilder_appendf64be(b, 0.0 / 0.0)
end

local f64s = built(fn14)
temper.log(toHex(f64s))
temper.log(temper.float64_tostring(temper.bytes_getf64be(f64s, 0)) .. " " .. temper.float64_tostring(temper.bytes_getf64le(f64s, 8)) .. " " .. temper.float64_tostring(temper.bytes_getf64be(f64s, 16)))
local text = "Aé€😀"
local utf8_ = text
local string_ = toHex(utf8_) .. " "
---@type string
local t
if not temper.pcall(function()
  t = stringFromUtf8(utf8_)
end) then
  t = "invalid"
end
temper.log(string_ .. tostring(t == text))
do
  local list = { { 192, 175 }, { 237, 160, 128 }, { 244, 144, 128, 128 }, { 226, 130 } }
  local length = temper.list_length(list)
  local i2 = 0
  while i2 < length do
    local input = temper.list_get(list, i2)
    i2 = i2 + 1 > 2147483647 and i2 + 1 - 4294967296 or i2 + 1
    local bytes = bad(input)
    local value = toHex(bytes) .. ": "
    ---@type string
    local t_1
    if not temper.pcall(function()
      t_1 = stringFromUtf8(bytes)
    end) then
      t_1 = "invalid"
    end
    temper.log(value .. t_1 .. codes(stringFromUtf8Lossy(bytes)))
  end
end
local lossy = stringFromUtf8Lossy(bad({ 225, 128, 226, 240, 145, 146, 241, 191, 65 }))
temper.log("lossy:" .. codes(lossy))
local bothBad = temper.bytesbuilder_constructor()
temper.bytesbuilder_appendu8(bothBad, 0)
temper.bytesbuilder_setu8(bothBad, 5, 300)

return {}
