local temper = require("temper-core")
local int64_neg9223372036854775807 = temper.int64_constructor(-2147483648, 1)
local int64_1 = temper.int64_constructor(1)
local int64_0 = temper.int64_constructor(0)
local int64_305419896 = temper.int64_constructor(305419896)
local int64_2147483648 = temper.int64_constructor(0, 2147483648)
local int64_4294967295 = temper.int64_constructor(0, 4294967295)
local int64_neg1 = temper.int64_constructor(-1)
local int64_81985529216486895 = temper.int64_constructor(19088743, 2309737967)
local int64_9223372036854775807 = temper.int64_constructor(2147483647, 4294967295)

---@type integer[]
local u8s
---@type integer[]
local i8s
---@type integer[]
local u16s
---@type integer[]
local i16s
---@type integer[]
local i32s
---@type integer[]
local u32s
---@type integer[]
local i64s
---@type number[]
local f32s
---@type number[]
local f64s
---@type string
local text
---@type string
local g6
---@type string
local g7
---@type number[]
local edges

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

---@param float64 number
---@return number
local function float64RoundToFloat32(float64)
  return float64FromFloat32Bits(float64ToFloat32Bits(float64))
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
local function written(f)
  local b = temper.bytesbuilder_constructor()
  f(b)
  return temper.bytesbuilder_tobytes(b)
end

local bytes = "\000\001\127\128\255\128\255\000\001\127"
local bytes2 = "\000\000\000\000\000\001\001\000\01844\018\127\255\255\127\128\000\000\128\255\255\255\255"
local bytes3 = "\128\000\000\128\255\255\255\255\000\000\000\000\000\001\001\000\127\255\255\127"
local bytes4 = "\128\000\000\000\000\000\000\128\255\255\255\255\255\255\255\255\000\000\000\000\000\000\000\000\000\000\000\001\001\000\000\000\0184VxxV4\018\127\255\255\255\255\255\255\127"
local bytes5 = "\000\000\000\000\000\000\000\000\000\000\000\001\001\000\000\000\0184VxxV4\018\128\000\000\000\000\000\000\128\255\255\255\255\255\255\255\255"
local bytes6 = "\128\000\000\000\000\000\000\000\000\000\000\000\000\000\000\128\128\000\000\000\000\000\000\000\000\000\000\000\000\000\000\128\255\255\255\255\255\255\255\255\255\255\255\255\255\255\255\255\255\255\255\255\255\255\255\255\255\255\255\255\255\255\255\255\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\001\001\000\000\000\000\000\000\000\000\000\000\000\000\000\000\001\001\000\000\000\000\000\000\000\001#Eg\137\171\205\239\239\205\171\137gE#\001\001#Eg\137\171\205\239\239\205\171\137gE#\001\127\255\255\255\255\255\255\255\255\255\255\255\255\255\255\127\127\255\255\255\255\255\255\255\255\255\255\255\255\255\255\127"
local bytes7 = "\000\000\000\000\000\000\000\000\128\000\000\000\000\000\000\128?\128\000\000\000\000\128?\191\192\000\000\000\000\192\191>\170\170\171\171\170\170>\127\127\255\255\255\255\127\127\000\128\000\000\000\000\128\000\000\000\000\001\001\000\000\000\127\128\000\000\000\000\128\127\255\128\000\000\000\000\128\255\127\192\000\000\000\000\192\127"
local bytes8 = "\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\128\000\000\000\000\000\000\000\000\000\000\000\000\000\000\128?\240\000\000\000\000\000\000\000\000\000\000\000\000\240?\191\248\000\000\000\000\000\000\000\000\000\000\000\000\248\191?\213UUUUUUUUUUUU\213?\127\239\255\255\255\255\255\255\255\255\255\255\255\255\239\127\000\016\000\000\000\000\000\000\000\000\000\000\000\000\016\000\000\000\000\000\000\000\000\001\001\000\000\000\000\000\000\000\127\240\000\000\000\000\000\000\000\000\000\000\000\000\240\127\255\240\000\000\000\000\000\000\000\000\000\000\000\000\240\255\127\248\000\000\000\000\000\000\000\000\000\000\000\000\248\127"
local bytes9 = "A\000\127\194\128\223\191\224\160\128\237\159\191\238\128\128\239\191\189\239\191\191\240\144\128\128\244\143\191\191"
local int32Min = -2147483647 - 1 < -2147483648 and -2147483647 - 1 + 4294967296 or -2147483647 - 1
local int64Min = int64_neg9223372036854775807 - int64_1
local two = 2.0
u8s = { 0, 1, 127, 128, 255 }
i8s = { -128, -1, 0, 1, 127 }
u16s = { 0, 1, 4660, 32767, 32768, 65535 }
i16s = { -32768, -1, 0, 1, 32767 }
i32s = { int32Min, -1, 0, 1, 305419896, 2147483647 }
u32s = { int64_0, int64_1, int64_305419896, int64_2147483648, int64_4294967295 }
i64s = { int64Min, int64_neg1, int64_0, int64_1, int64_81985529216486895, int64_9223372036854775807 }
f32s = { 0.0, -1 / math.huge, 1.0, -1.5, 0.3333333333333333, (two - two ^ -23.0) * two ^ 127.0, two ^ -126.0, two ^ -149.0, math.huge, -math.huge, 0.0 / 0.0 }
f64s = { 0.0, -1 / math.huge, 1.0, -1.5, 0.3333333333333333, (two - two ^ -52.0) * two ^ 1023.0, two ^ -1022.0, two ^ -1074.0, math.huge, -math.huge, 0.0 / 0.0 }
text = "A\000\127\194\128߿ࠀ퟿�￿𐀀􏿿"

---@param b temper.BytesBuilder
local function fn(b)
  do
    local length = temper.list_length(u8s)
    local i = 0
    while i < length do
      local v = temper.list_get(u8s, i)
      i = i + 1 > 2147483647 and i + 1 - 4294967296 or i + 1
      temper.bytesbuilder_appendu8(b, v)
    end
  end
  do
    local length = temper.list_length(i8s)
    local i = 0
    while i < length do
      local v = temper.list_get(i8s, i)
      i = i + 1 > 2147483647 and i + 1 - 4294967296 or i + 1
      temper.bytesbuilder_appendi8(b, v)
    end
  end
end

---@param b temper.BytesBuilder
local function fn2(b)
  do
    local length = temper.list_length(u16s)
    local i = 0
    while i < length do
      local v = temper.list_get(u16s, i)
      i = i + 1 > 2147483647 and i + 1 - 4294967296 or i + 1
      temper.bytesbuilder_appendu16be(b, v)
      temper.bytesbuilder_appendu16le(b, v)
    end
  end
end

---@param b temper.BytesBuilder
local function fn3(b)
  do
    local length = temper.list_length(i16s)
    local i = 0
    while i < length do
      local v = temper.list_get(i16s, i)
      i = i + 1 > 2147483647 and i + 1 - 4294967296 or i + 1
      temper.bytesbuilder_appendi16be(b, v)
      temper.bytesbuilder_appendi16le(b, v)
    end
  end
end

---@param b temper.BytesBuilder
local function fn4(b)
  do
    local length = temper.list_length(i32s)
    local i = 0
    while i < length do
      local v = temper.list_get(i32s, i)
      i = i + 1 > 2147483647 and i + 1 - 4294967296 or i + 1
      temper.bytesbuilder_appendi32be(b, v)
      temper.bytesbuilder_appendi32le(b, v)
    end
  end
end

---@param b temper.BytesBuilder
local function fn5(b)
  do
    local length = temper.list_length(u32s)
    local i = 0
    while i < length do
      local v = temper.list_get(u32s, i)
      i = i + 1 > 2147483647 and i + 1 - 4294967296 or i + 1
      temper.bytesbuilder_appendu32be(b, v)
      temper.bytesbuilder_appendu32le(b, v)
    end
  end
end

---@param b temper.BytesBuilder
local function fn6(b)
  do
    local length = temper.list_length(i64s)
    local i = 0
    while i < length do
      local v = temper.list_get(i64s, i)
      i = i + 1 > 2147483647 and i + 1 - 4294967296 or i + 1
      temper.bytesbuilder_appendi64be(b, v)
      temper.bytesbuilder_appendi64le(b, v)
      temper.bytesbuilder_appendu64bitsbe(b, v)
      temper.bytesbuilder_appendu64bitsle(b, v)
    end
  end
end

---@param b temper.BytesBuilder
local function fn7(b)
  do
    local length = temper.list_length(f32s)
    local i = 0
    while i < length do
      local v = temper.list_get(f32s, i)
      i = i + 1 > 2147483647 and i + 1 - 4294967296 or i + 1
      bytesBuilderAppendF32Be(b, v)
      bytesBuilderAppendF32Le(b, v)
    end
  end
end

---@param b temper.BytesBuilder
local function fn8(b)
  do
    local length = temper.list_length(f64s)
    local i = 0
    while i < length do
      local v = temper.list_get(f64s, i)
      i = i + 1 > 2147483647 and i + 1 - 4294967296 or i + 1
      temper.bytesbuilder_appendf64be(b, v)
      temper.bytesbuilder_appendf64le(b, v)
    end
  end
end

local groups = { written(fn), written(fn2), written(fn3), written(fn4), written(fn5), written(fn6), written(fn7), written(fn8), written(function(b) temper.bytesbuilder_appendutf8(b, text) end) }
do
  local length = temper.list_length(groups)
  local i2 = 0
  while i2 < length do
    local g = temper.list_get(groups, i2)
    i2 = i2 + 1 > 2147483647 and i2 + 1 - 4294967296 or i2 + 1
    temper.log(toHex(g))
  end
end
local goldens = { bytes, bytes2, bytes3, bytes4, bytes5, bytes6, bytes7, bytes8, bytes9 }
local same = true
do
  local i = 0
  while i < temper.list_length(groups) do
    same = same and temper.list_get(groups, i) == temper.list_get(goldens, i)
    i = i + 1 > 2147483647 and i + 1 - 4294967296 or i + 1
  end
end
temper.log("same " .. tostring(same))
local line = temper.stringbuilder_constructor()
local g0 = temper.list_get(goldens, 0)
do
  local at = 0
  while at < 5 do
    temper.stringbuilder_append(line, " " .. (at >= 0 and string.byte(g0, at + 1) or temper.bytes_get(g0, at)))
    at = at + 1 > 2147483647 and at + 1 - 4294967296 or at + 1
  end
end
do
  local at2 = 5
  while at2 < 10 do
    temper.stringbuilder_append(line, " " .. temper.bytes_geti8(g0, at2))
    at2 = at2 + 1 > 2147483647 and at2 + 1 - 4294967296 or at2 + 1
  end
end
temper.log("u8 i8:" .. temper.stringbuilder_tostring(line))
local g1 = temper.list_get(goldens, 1)
local u16Line = temper.stringbuilder_constructor()
do
  local at3 = 0
  while at3 < #g1 do
    temper.stringbuilder_append(u16Line, " " .. temper.bytes_getu16be(g1, at3) .. "/" .. temper.bytes_getu16le(g1, at3 + 2 > 2147483647 and at3 + 2 - 4294967296 or at3 + 2))
    at3 = at3 + 4 > 2147483647 and at3 + 4 - 4294967296 or at3 + 4
  end
end
temper.log("u16:" .. temper.stringbuilder_tostring(u16Line))
local g2 = temper.list_get(goldens, 2)
local i16Line = temper.stringbuilder_constructor()
do
  local at4 = 0
  while at4 < #g2 do
    temper.stringbuilder_append(i16Line, " " .. temper.bytes_geti16be(g2, at4) .. "/" .. temper.bytes_geti16le(g2, at4 + 2 > 2147483647 and at4 + 2 - 4294967296 or at4 + 2))
    at4 = at4 + 4 > 2147483647 and at4 + 4 - 4294967296 or at4 + 4
  end
end
temper.log("i16:" .. temper.stringbuilder_tostring(i16Line))
local g3 = temper.list_get(goldens, 3)
local i32Line = temper.stringbuilder_constructor()
do
  local at5 = 0
  while at5 < #g3 do
    temper.stringbuilder_append(i32Line, " " .. temper.bytes_geti32be(g3, at5) .. "/" .. temper.bytes_geti32le(g3, at5 + 4 > 2147483647 and at5 + 4 - 4294967296 or at5 + 4))
    at5 = at5 + 8 > 2147483647 and at5 + 8 - 4294967296 or at5 + 8
  end
end
temper.log("i32:" .. temper.stringbuilder_tostring(i32Line))
local g4 = temper.list_get(goldens, 4)
local u32Line = temper.stringbuilder_constructor()
do
  local at6 = 0
  while at6 < #g4 do
    temper.stringbuilder_append(u32Line, " " .. temper.int64_tostring(temper.bytes_getu32be(g4, at6)) .. "/" .. temper.int64_tostring(temper.bytes_getu32le(g4, at6 + 4 > 2147483647 and at6 + 4 - 4294967296 or at6 + 4)))
    at6 = at6 + 8 > 2147483647 and at6 + 8 - 4294967296 or at6 + 8
  end
end
temper.log("u32:" .. temper.stringbuilder_tostring(u32Line))
local g5 = temper.list_get(goldens, 5)
local i64Line = temper.stringbuilder_constructor()
do
  local at7 = 0
  while at7 < #g5 do
    temper.stringbuilder_append(i64Line, " " .. temper.int64_tostring(temper.bytes_geti64be(g5, at7)) .. "/" .. temper.int64_tostring(temper.bytes_geti64le(g5, at7 + 8 > 2147483647 and at7 + 8 - 4294967296 or at7 + 8)) .. "/" .. temper.int64_tostring(temper.bytes_getu64bitsbe(g5, at7 + 16 > 2147483647 and at7 + 16 - 4294967296 or at7 + 16)) .. "/" .. temper.int64_tostring(temper.bytes_getu64bitsle(g5, at7 + 24 > 2147483647 and at7 + 24 - 4294967296 or at7 + 24)))
    at7 = at7 + 32 > 2147483647 and at7 + 32 - 4294967296 or at7 + 32
  end
end
temper.log("i64 u64:" .. temper.stringbuilder_tostring(i64Line))
g6 = temper.list_get(goldens, 6)

---@param b temper.BytesBuilder
local function fn10(b)
  do
    local at = 0
    while at < #g6 do
      bytesBuilderAppendF32Be(b, bytesGetF32Be(g6, at))
      bytesBuilderAppendF32Le(b, bytesGetF32Le(g6, at + 4 > 2147483647 and at + 4 - 4294967296 or at + 4))
      at = at + 8 > 2147483647 and at + 8 - 4294967296 or at + 8
    end
  end
end

local f32Back = written(fn10)
g7 = temper.list_get(goldens, 7)

---@param b temper.BytesBuilder
local function fn11(b)
  do
    local at = 0
    while at < #g7 do
      temper.bytesbuilder_appendf64be(b, temper.bytes_getf64be(g7, at))
      temper.bytesbuilder_appendf64le(b, temper.bytes_getf64le(g7, at + 8 > 2147483647 and at + 8 - 4294967296 or at + 8))
      at = at + 16 > 2147483647 and at + 16 - 4294967296 or at + 16
    end
  end
end

local f64Back = written(fn11)
temper.log("f32 " .. tostring(f32Back == g6) .. " " .. temper.float64_tostring(bytesGetF32Be(g6, 16)) .. " " .. temper.float64_tostring(bytesGetF32Le(g6, 28)) .. " f64 " .. tostring(f64Back == g7) .. " " .. temper.float64_tostring(temper.bytes_getf64be(g7, 48)))
---@type string
local decoded
if not temper.pcall(function()
  decoded = stringFromUtf8(temper.list_get(goldens, 8))
end) then
  decoded = "invalid"
end
local codes = temper.stringbuilder_constructor()
do
  local i3 = 1
  while temper.string_hasindex(decoded, i3) do
    local c = temper.string_get(decoded, i3)
    i3 = temper.string_next(decoded, i3)
    temper.stringbuilder_append(codes, " " .. temper.int32_tostring(c, 16))
  end
end
temper.log("utf-8 " .. tostring(decoded == text) .. ":" .. temper.stringbuilder_tostring(codes))
local largest32 = (two - two ^ -23.0) * two ^ 127.0
edges = { 0.3333333333333333, 1.0 + two ^ -24.0, 1.0 + 3.0 * two ^ -24.0, largest32 + two ^ 102.0, largest32 + two ^ 103.0, -1 / math.huge, math.huge, -math.huge, 0.0 / 0.0 }

---@param b temper.BytesBuilder
local function fn12(b)
  do
    local length = temper.list_length(edges)
    local i = 0
    while i < length do
      local x = temper.list_get(edges, i)
      i = i + 1 > 2147483647 and i + 1 - 4294967296 or i + 1
      temper.bytesbuilder_appendi32be(b, float64ToFloat32Bits(x))
    end
  end
end

temper.log(toHex(written(fn12)))

---@param b temper.BytesBuilder
local function fn13(b)
  do
    local length = temper.list_length(edges)
    local i = 0
    while i < length do
      local x = temper.list_get(edges, i)
      i = i + 1 > 2147483647 and i + 1 - 4294967296 or i + 1
      temper.bytesbuilder_appendf64be(b, float64RoundToFloat32(x))
    end
  end
end

temper.log(toHex(written(fn13)))

return {}
