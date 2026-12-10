local temper = require("temper-core")
local int64_0 = temper.int64_constructor(0)
local int64_4294967295 = temper.int64_constructor(0, 4294967295)
local int64_16909060 = temper.int64_constructor(16909060)
local int64_neg9223372036854775807 = temper.int64_constructor(-2147483648, 1)
local int64_1 = temper.int64_constructor(1)
local int64_neg1 = temper.int64_constructor(-1)
local int64_2143289345 = temper.int64_constructor(2143289345)
local int64_9218868437227405313 = temper.int64_constructor(2146435072, 1)
local int64_4294967296 = temper.int64_constructor(1, 0)
local int64_78 = temper.int64_constructor(78)

---@type string
local shapeBytes
---@type string
local wasmMagic
---@type string
local paddedBytes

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

---@param bytesBuilder temper.BytesBuilder
---@param value number
local function bytesBuilderAppendF32Le(bytesBuilder, value)
  temper.bytesbuilder_appendi32le(bytesBuilder, float64ToFloat32Bits(value))
end

---@param bytesBuilder temper.BytesBuilder
---@param value number
local function bytesBuilderAppendF32Be(bytesBuilder, value)
  temper.bytesbuilder_appendi32be(bytesBuilder, float64ToFloat32Bits(value))
end

---@param bytes string
---@param offset integer
---@return number
local function bytesGetF32Le(bytes, offset)
  return float64FromFloat32Bits(temper.bytes_geti32le(bytes, offset))
end

---@param bytes string
---@param offset integer
---@return number
local function bytesGetF32Be(bytes, offset)
  return float64FromFloat32Bits(temper.bytes_geti32be(bytes, offset))
end

---@param b string
---@return string
local function hex(b)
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

---@param values integer[]
---@return string
local function bytesOf(values)
  local b = temper.bytesbuilder_constructor()
  do
    local length = temper.list_length(values)
    local i = 0
    while i < length do
      local v = temper.list_get(values, i)
      i = i + 1 > 2147483647 and i + 1 - 4294967296 or i + 1
      temper.bytesbuilder_appendu8(b, v)
    end
  end
  return temper.bytesbuilder_tobytes(b)
end

---@class layouts.Ints
---@field a integer
---@field b integer
---@field c integer
---@field d integer
---@field e integer
---@field f integer
---@field g integer
---@field h integer
---@field encode fun(self: layouts.Ints): string

---@class layouts.Ints.type: temper.Type
---@field byteSize integer
---@operator call: layouts.Ints
local Ints = temper.type("layouts.Ints")

---@param this layouts.Ints
---@param a integer
---@param b integer
---@param c integer
---@param d integer
---@param e integer
---@param f integer
---@param g integer
---@param h integer
function Ints.constructor(this, a, b, c, d, e, f, g, h)
  if a < 0 or a > 255 then
    error("value " .. a .. " out of range for u8")
  end
  this.a = a
  if b < -128 or b > 127 then
    error("value " .. b .. " out of range for i8")
  end
  this.b = b
  if c < 0 or c > 65535 then
    error("value " .. c .. " out of range for u16")
  end
  this.c = c
  if d < -32768 or d > 32767 then
    error("value " .. d .. " out of range for i16")
  end
  this.d = d
  this.e = e
  this.f = f
  if g < int64_0 or g > int64_4294967295 then
    error("value " .. temper.int64_tostring(g) .. " out of range for u32")
  end
  this.g = g
  if h < int64_0 or h > int64_4294967295 then
    error("value " .. temper.int64_tostring(h) .. " out of range for u32")
  end
  this.h = h
end

---@param value layouts.Ints
---@param out temper.BytesBuilder
function Ints.encodeTo(value, out)
  temper.bytesbuilder_appendu8(out, value.a)
  temper.bytesbuilder_appendi8(out, value.b)
  temper.bytesbuilder_appendu16be(out, value.c)
  temper.bytesbuilder_appendi16le(out, value.d)
  temper.bytesbuilder_appendi32be(out, value.e)
  temper.bytesbuilder_appendi32le(out, value.f)
  temper.bytesbuilder_appendu32be(out, value.g)
  temper.bytesbuilder_appendu32le(out, value.h)
end

---@param bytes string
---@param offset integer
---@return layouts.Ints
function Ints.decode(bytes, offset)
  if offset < 0 then
    error("index " .. offset .. " out of bounds for length " .. #bytes)
  end
  if temper.int32_sub(#bytes, offset) < 22 then
    Ints.truncated()
  end
  local a2 = offset >= 0 and string.byte(bytes, offset + 1) or temper.bytes_get(bytes, offset)
  local b2 = temper.bytes_geti8(bytes, offset + 1 > 2147483647 and offset + 1 - 4294967296 or offset + 1)
  local c2 = temper.bytes_getu16be(bytes, offset + 2 > 2147483647 and offset + 2 - 4294967296 or offset + 2)
  local d2 = temper.bytes_geti16le(bytes, offset + 4 > 2147483647 and offset + 4 - 4294967296 or offset + 4)
  local e2 = temper.bytes_geti32be(bytes, offset + 6 > 2147483647 and offset + 6 - 4294967296 or offset + 6)
  local f2 = temper.bytes_geti32le(bytes, offset + 10 > 2147483647 and offset + 10 - 4294967296 or offset + 10)
  local g2 = temper.bytes_getu32be(bytes, offset + 14 > 2147483647 and offset + 14 - 4294967296 or offset + 14)
  local h2 = temper.bytes_getu32le(bytes, offset + 18 > 2147483647 and offset + 18 - 4294967296 or offset + 18)
  return Ints(a2, b2, c2, d2, e2, f2, g2, h2)
end

---@param bytes string
---@return layouts.Ints
function Ints.decodeExact(bytes)
  if #bytes > 22 then
    Ints.extraBytes()
  end
  return Ints.decode(bytes, 0)
end

---@param this layouts.Ints
---@return string
function Ints.methods.encode(this)
  local out = temper.bytesbuilder_constructor()
  Ints.encodeTo(this, out)
  return temper.bytesbuilder_tobytes(out)
end

function Ints.truncated()
  temper.bubble()
end

function Ints.extraBytes()
  temper.bubble()
end

---@class layouts.Wide
---@field a integer
---@field b integer
---@field c number
---@field d number
---@field e number[]
---@field encode fun(self: layouts.Wide): string

---@class layouts.Wide.type: temper.Type
---@field byteSize integer
---@operator call: layouts.Wide
local Wide = temper.type("layouts.Wide")

---@param this layouts.Wide
---@param a integer
---@param b integer
---@param c number
---@param d number
---@param e number[]
function Wide.constructor(this, a, b, c, d, e)
  this.a = a
  this.b = b
  local rounded = float64RoundToFloat32(c)
  if temper.float_cmp(rounded, 3.4028234663852886e38) > 0 and temper.float_cmp(c, rounded) < 0 then
    error("value " .. temper.float64_tostring(c) .. " out of range for f32")
  end
  if temper.float_cmp(rounded, -3.4028234663852886e38) < 0 and temper.float_cmp(c, rounded) > 0 then
    error("value " .. temper.float64_tostring(c) .. " out of range for f32")
  end
  this.c = rounded
  this.d = d
  if temper.list_length(e) ~= 2 then
    error("Wide.e needs length 2, not " .. temper.list_length(e))
  end
  do
    local length = temper.list_length(e)
    local i = 0
    while i < length do
      local e2_2 = temper.list_get(e, i)
      i = i + 1 > 2147483647 and i + 1 - 4294967296 or i + 1
      local rounded2 = float64RoundToFloat32(e2_2)
      if temper.float_cmp(rounded2, 3.4028234663852886e38) > 0 and temper.float_cmp(e2_2, rounded2) < 0 then
        error("value " .. temper.float64_tostring(e2_2) .. " out of range for f32")
      end
      if temper.float_cmp(rounded2, -3.4028234663852886e38) < 0 and temper.float_cmp(e2_2, rounded2) > 0 then
        error("value " .. temper.float64_tostring(e2_2) .. " out of range for f32")
      end
    end
  end
  this.e = temper.listed_map(e, function(e2) return float64RoundToFloat32(e2) end)
end

---@param value layouts.Wide
---@param out temper.BytesBuilder
function Wide.encodeTo(value, out)
  temper.bytesbuilder_appendi64le(out, value.a)
  temper.bytesbuilder_appendu64bitsle(out, value.b)
  bytesBuilderAppendF32Le(out, value.c)
  temper.bytesbuilder_appendf64be(out, value.d)
  do
    local list = value.e
    local length = temper.list_length(list)
    local i = 0
    while i < length do
      local e2 = temper.list_get(list, i)
      i = i + 1 > 2147483647 and i + 1 - 4294967296 or i + 1
      bytesBuilderAppendF32Be(out, e2)
    end
  end
end

---@param bytes string
---@param offset integer
---@return layouts.Wide
function Wide.decode(bytes, offset)
  if offset < 0 then
    error("index " .. offset .. " out of bounds for length " .. #bytes)
  end
  if temper.int32_sub(#bytes, offset) < 36 then
    Wide.truncated()
  end
  local a2 = temper.bytes_geti64le(bytes, offset)
  local b2 = temper.bytes_getu64bitsle(bytes, offset + 8 > 2147483647 and offset + 8 - 4294967296 or offset + 8)
  local c2 = bytesGetF32Le(bytes, offset + 16 > 2147483647 and offset + 16 - 4294967296 or offset + 16)
  local d2 = temper.bytes_getf64be(bytes, offset + 20 > 2147483647 and offset + 20 - 4294967296 or offset + 20)
  local eBuilder = temper.listbuilder_constructor()
  do
    local i2 = 0
    while i2 < 2 do
      local item = bytesGetF32Be(bytes, temper.int32_add(offset + 28 > 2147483647 and offset + 28 - 4294967296 or offset + 28, temper.int32_mul(i2, 4)))
      temper.listbuilder_add(eBuilder, item)
      i2 = i2 + 1 > 2147483647 and i2 + 1 - 4294967296 or i2 + 1
    end
  end
  local e2 = temper.listbuilder_tolist(eBuilder)
  return Wide(a2, b2, c2, d2, e2)
end

---@param bytes string
---@return layouts.Wide
function Wide.decodeExact(bytes)
  if #bytes > 36 then
    Wide.extraBytes()
  end
  return Wide.decode(bytes, 0)
end

---@param this layouts.Wide
---@return string
function Wide.methods.encode(this)
  local out = temper.bytesbuilder_constructor()
  Wide.encodeTo(this, out)
  return temper.bytesbuilder_tobytes(out)
end

function Wide.truncated()
  temper.bubble()
end

function Wide.extraBytes()
  temper.bubble()
end

---@class layouts.Point
---@field x integer
---@field y integer
---@field encode fun(self: layouts.Point): string

---@class layouts.Point.type: temper.Type
---@field byteSize integer
---@operator call: layouts.Point
local Point = temper.type("layouts.Point")

---@param this layouts.Point
---@param x integer
---@param y integer
function Point.constructor(this, x, y)
  if x < -32768 or x > 32767 then
    error("value " .. x .. " out of range for i16")
  end
  this.x = x
  if y < -32768 or y > 32767 then
    error("value " .. y .. " out of range for i16")
  end
  this.y = y
end

---@param value layouts.Point
---@param out temper.BytesBuilder
function Point.encodeTo(value, out)
  temper.bytesbuilder_appendi16le(out, value.x)
  temper.bytesbuilder_appendi16le(out, value.y)
end

---@param bytes string
---@param offset integer
---@return layouts.Point
function Point.decode(bytes, offset)
  if offset < 0 then
    error("index " .. offset .. " out of bounds for length " .. #bytes)
  end
  if temper.int32_sub(#bytes, offset) < 4 then
    Point.truncated()
  end
  local x2 = temper.bytes_geti16le(bytes, offset)
  local y2 = temper.bytes_geti16le(bytes, offset + 2 > 2147483647 and offset + 2 - 4294967296 or offset + 2)
  return Point(x2, y2)
end

---@param bytes string
---@return layouts.Point
function Point.decodeExact(bytes)
  if #bytes > 4 then
    Point.extraBytes()
  end
  return Point.decode(bytes, 0)
end

---@param this layouts.Point
---@return string
function Point.methods.encode(this)
  local out = temper.bytesbuilder_constructor()
  Point.encodeTo(this, out)
  return temper.bytesbuilder_tobytes(out)
end

function Point.truncated()
  temper.bubble()
end

function Point.extraBytes()
  temper.bubble()
end

---@class layouts.Shape
---@field closed boolean
---@field id integer
---@field origin layouts.Point
---@field corners layouts.Point[]
---@field tag string
---@field weights integer[]
---@field flags boolean[]
---@field encode fun(self: layouts.Shape): string

---@class layouts.Shape.type: temper.Type
---@field byteSize integer
---@operator call: layouts.Shape
local Shape = temper.type("layouts.Shape")

---@param this layouts.Shape
---@param closed boolean
---@param id integer
---@param origin layouts.Point
---@param corners layouts.Point[]
---@param tag string
---@param weights integer[]
---@param flags boolean[]
function Shape.constructor(this, closed, id, origin, corners, tag, weights, flags)
  this.closed = closed
  if id < 0 or id > 65535 then
    error("value " .. id .. " out of range for u16")
  end
  this.id = id
  this.origin = origin
  if temper.list_length(corners) ~= 2 then
    error("Shape.corners needs length 2, not " .. temper.list_length(corners))
  end
  this.corners = corners
  if #tag ~= 3 then
    error("Shape.tag needs length 3, not " .. #tag)
  end
  this.tag = tag
  if temper.list_length(weights) ~= 3 then
    error("Shape.weights needs length 3, not " .. temper.list_length(weights))
  end
  do
    local length = temper.list_length(weights)
    local i = 0
    while i < length do
      local e2 = temper.list_get(weights, i)
      i = i + 1 > 2147483647 and i + 1 - 4294967296 or i + 1
      if e2 < 0 or e2 > 65535 then
        error("value " .. e2 .. " out of range for u16")
      end
    end
  end
  this.weights = weights
  if temper.list_length(flags) ~= 2 then
    error("Shape.flags needs length 2, not " .. temper.list_length(flags))
  end
  this.flags = flags
end

---@param value layouts.Shape
---@param out temper.BytesBuilder
function Shape.encodeTo(value, out)
  temper.bytesbuilder_appendu8(out, value.closed and 1 or 0)
  do
    local i = 0
    while i < 2 do
      temper.bytesbuilder_appendu8(out, 0)
      i = i + 1 > 2147483647 and i + 1 - 4294967296 or i + 1
    end
  end
  temper.bytesbuilder_appendu16be(out, value.id)
  temper.bytesbuilder_appendu8(out, 0)
  Point.encodeTo(value.origin, out)
  do
    local list = value.corners
    local length = temper.list_length(list)
    local i = 0
    while i < length do
      local e = temper.list_get(list, i)
      i = i + 1 > 2147483647 and i + 1 - 4294967296 or i + 1
      Point.encodeTo(e, out)
    end
  end
  temper.bytesbuilder_append(out, value.tag)
  do
    local list = value.weights
    local length = temper.list_length(list)
    local i = 0
    while i < length do
      local e2 = temper.list_get(list, i)
      i = i + 1 > 2147483647 and i + 1 - 4294967296 or i + 1
      temper.bytesbuilder_appendu16le(out, e2)
    end
  end
  do
    local list = value.flags
    local length = temper.list_length(list)
    local i = 0
    while i < length do
      local e3 = temper.list_get(list, i)
      i = i + 1 > 2147483647 and i + 1 - 4294967296 or i + 1
      temper.bytesbuilder_appendu8(out, e3 and 1 or 0)
    end
  end
  temper.bytesbuilder_appendu8(out, 0)
end

---@param bytes string
---@param offset integer
---@return layouts.Shape
function Shape.decode(bytes, offset)
  if offset < 0 then
    error("index " .. offset .. " out of bounds for length " .. #bytes)
  end
  if temper.int32_sub(#bytes, offset) < Shape.byteSize then
    Shape.truncated()
  end
  local byte = offset >= 0 and string.byte(bytes, offset + 1) or temper.bytes_get(bytes, offset)
  if byte > 1 then
    Shape.badBoolean()
  end
  local closed2 = byte == 1
  local id2 = temper.bytes_getu16be(bytes, offset + 3 > 2147483647 and offset + 3 - 4294967296 or offset + 3)
  if temper.bytes_get(bytes, offset + 5 > 2147483647 and offset + 5 - 4294967296 or offset + 5) ~= 0 then
    Shape.badPadding()
  end
  local origin2 = Point.decode(bytes, offset + 6 > 2147483647 and offset + 6 - 4294967296 or offset + 6)
  local cornersBuilder = temper.listbuilder_constructor()
  do
    local i2 = 0
    while i2 < 2 do
      local item = Point.decode(bytes, temper.int32_add(temper.int32_add(offset + 6 > 2147483647 and offset + 6 - 4294967296 or offset + 6, Point.byteSize), temper.int32_mul(i2, Point.byteSize)))
      temper.listbuilder_add(cornersBuilder, item)
      i2 = i2 + 1 > 2147483647 and i2 + 1 - 4294967296 or i2 + 1
    end
  end
  local corners2 = temper.listbuilder_tolist(cornersBuilder)
  local tag2 = temper.bytes_slice(bytes, temper.int32_add(offset + 6 > 2147483647 and offset + 6 - 4294967296 or offset + 6, temper.int32_mul(Point.byteSize, 3)), temper.int32_add(temper.int32_add(offset + 6 > 2147483647 and offset + 6 - 4294967296 or offset + 6, temper.int32_mul(Point.byteSize, 3)), 3))
  local weightsBuilder = temper.listbuilder_constructor()
  do
    local i3 = 0
    while i3 < 3 do
      local item2 = temper.bytes_getu16le(bytes, temper.int32_add(temper.int32_add(offset + 9 > 2147483647 and offset + 9 - 4294967296 or offset + 9, temper.int32_mul(Point.byteSize, 3)), temper.int32_mul(i3, 2)))
      temper.listbuilder_add(weightsBuilder, item2)
      i3 = i3 + 1 > 2147483647 and i3 + 1 - 4294967296 or i3 + 1
    end
  end
  local weights2 = temper.listbuilder_tolist(weightsBuilder)
  local flagsBuilder = temper.listbuilder_constructor()
  do
    local i4 = 0
    while i4 < 2 do
      local byte2 = temper.bytes_get(bytes, temper.int32_add(temper.int32_add(offset + 15 > 2147483647 and offset + 15 - 4294967296 or offset + 15, temper.int32_mul(Point.byteSize, 3)), temper.int32_mul(i4, 1)))
      if byte2 > 1 then
        Shape.badBoolean()
      end
      local item3 = byte2 == 1
      temper.listbuilder_add(flagsBuilder, item3)
      i4 = i4 + 1 > 2147483647 and i4 + 1 - 4294967296 or i4 + 1
    end
  end
  local flags2 = temper.listbuilder_tolist(flagsBuilder)
  if temper.bytes_get(bytes, temper.int32_add(offset + 17 > 2147483647 and offset + 17 - 4294967296 or offset + 17, temper.int32_mul(Point.byteSize, 3))) ~= 0 then
    Shape.badPadding()
  end
  return Shape(closed2, id2, origin2, corners2, tag2, weights2, flags2)
end

---@param bytes string
---@return layouts.Shape
function Shape.decodeExact(bytes)
  if #bytes > Shape.byteSize then
    Shape.extraBytes()
  end
  return Shape.decode(bytes, 0)
end

---@param this layouts.Shape
---@return string
function Shape.methods.encode(this)
  local out = temper.bytesbuilder_constructor()
  Shape.encodeTo(this, out)
  return temper.bytesbuilder_tobytes(out)
end

function Shape.truncated()
  temper.bubble()
end

function Shape.extraBytes()
  temper.bubble()
end

function Shape.badBoolean()
  temper.bubble()
end

function Shape.badPadding()
  temper.bubble()
end

---@param b string
---@return string
local function tryShape(b)
  ---@type layouts.Shape|temper.Null
  local decoded
  if not temper.pcall(function()
    decoded = Shape.decode(b, 0)
  end) then
    decoded = temper.null
  end
  if temper.is_null(decoded) then
    return "failed"
  else
    return hex((decoded --[[@as layouts.Shape]]):encode())
  end
end

---@param at integer
---@param value integer
---@return string
local function changed(at, value)
  local b = temper.bytesbuilder_constructor()
  temper.bytesbuilder_append(b, shapeBytes)
  temper.bytesbuilder_setu8(b, at, value)
  return temper.bytesbuilder_tobytes(b)
end

---@class layouts.Marker
---@field encode fun(self: layouts.Marker): string

---@class layouts.Marker.type: temper.Type
---@field byteSize integer
---@operator call: layouts.Marker
local Marker = temper.type("layouts.Marker")

---@param this layouts.Marker
function Marker.constructor(this)
end

---@param value layouts.Marker
---@param out temper.BytesBuilder
function Marker.encodeTo(value, out)
end

---@param bytes string
---@param offset integer
---@return layouts.Marker
function Marker.decode(bytes, offset)
  if offset < 0 then
    error("index " .. offset .. " out of bounds for length " .. #bytes)
  end
  if temper.int32_sub(#bytes, offset) < 0 then
    Marker.truncated()
  end
  return Marker()
end

---@param bytes string
---@return layouts.Marker
function Marker.decodeExact(bytes)
  if #bytes > 0 then
    Marker.extraBytes()
  end
  return Marker.decode(bytes, 0)
end

---@param this layouts.Marker
---@return string
function Marker.methods.encode(this)
  local out = temper.bytesbuilder_constructor()
  Marker.encodeTo(this, out)
  return temper.bytesbuilder_tobytes(out)
end

function Marker.truncated()
  temper.bubble()
end

function Marker.extraBytes()
  temper.bubble()
end

---@class layouts.Ihdr
---@field width integer
---@field height integer
---@field bitDepth integer
---@field colorType integer
---@field compressionMethod integer
---@field filterMethod integer
---@field interlaceMethod integer
---@field encode fun(self: layouts.Ihdr): string

---@class layouts.Ihdr.type: temper.Type
---@field byteSize integer
---@operator call: layouts.Ihdr
local Ihdr = temper.type("layouts.Ihdr")

---@param this layouts.Ihdr
---@param width integer
---@param height integer
---@param bitDepth integer
---@param colorType integer
---@param compressionMethod integer
---@param filterMethod integer
---@param interlaceMethod integer
function Ihdr.constructor(this, width, height, bitDepth, colorType, compressionMethod, filterMethod, interlaceMethod)
  if width < int64_0 or width > int64_4294967295 then
    error("value " .. temper.int64_tostring(width) .. " out of range for u32")
  end
  this.width = width
  if height < int64_0 or height > int64_4294967295 then
    error("value " .. temper.int64_tostring(height) .. " out of range for u32")
  end
  this.height = height
  if bitDepth < 0 or bitDepth > 255 then
    error("value " .. bitDepth .. " out of range for u8")
  end
  this.bitDepth = bitDepth
  if colorType < 0 or colorType > 255 then
    error("value " .. colorType .. " out of range for u8")
  end
  this.colorType = colorType
  if compressionMethod < 0 or compressionMethod > 255 then
    error("value " .. compressionMethod .. " out of range for u8")
  end
  this.compressionMethod = compressionMethod
  if filterMethod < 0 or filterMethod > 255 then
    error("value " .. filterMethod .. " out of range for u8")
  end
  this.filterMethod = filterMethod
  if interlaceMethod < 0 or interlaceMethod > 255 then
    error("value " .. interlaceMethod .. " out of range for u8")
  end
  this.interlaceMethod = interlaceMethod
end

---@param value layouts.Ihdr
---@param out temper.BytesBuilder
function Ihdr.encodeTo(value, out)
  temper.bytesbuilder_appendu32be(out, value.width)
  temper.bytesbuilder_appendu32be(out, value.height)
  temper.bytesbuilder_appendu8(out, value.bitDepth)
  temper.bytesbuilder_appendu8(out, value.colorType)
  temper.bytesbuilder_appendu8(out, value.compressionMethod)
  temper.bytesbuilder_appendu8(out, value.filterMethod)
  temper.bytesbuilder_appendu8(out, value.interlaceMethod)
end

---@param bytes string
---@param offset integer
---@return layouts.Ihdr
function Ihdr.decode(bytes, offset)
  if offset < 0 then
    error("index " .. offset .. " out of bounds for length " .. #bytes)
  end
  if temper.int32_sub(#bytes, offset) < 13 then
    Ihdr.truncated()
  end
  local width2 = temper.bytes_getu32be(bytes, offset)
  local height2 = temper.bytes_getu32be(bytes, offset + 4 > 2147483647 and offset + 4 - 4294967296 or offset + 4)
  local bitDepth2 = temper.bytes_get(bytes, offset + 8 > 2147483647 and offset + 8 - 4294967296 or offset + 8)
  local colorType2 = temper.bytes_get(bytes, offset + 9 > 2147483647 and offset + 9 - 4294967296 or offset + 9)
  local compressionMethod2 = temper.bytes_get(bytes, offset + 10 > 2147483647 and offset + 10 - 4294967296 or offset + 10)
  local filterMethod2 = temper.bytes_get(bytes, offset + 11 > 2147483647 and offset + 11 - 4294967296 or offset + 11)
  local interlaceMethod2 = temper.bytes_get(bytes, offset + 12 > 2147483647 and offset + 12 - 4294967296 or offset + 12)
  return Ihdr(width2, height2, bitDepth2, colorType2, compressionMethod2, filterMethod2, interlaceMethod2)
end

---@param bytes string
---@return layouts.Ihdr
function Ihdr.decodeExact(bytes)
  if #bytes > 13 then
    Ihdr.extraBytes()
  end
  return Ihdr.decode(bytes, 0)
end

---@param this layouts.Ihdr
---@return string
function Ihdr.methods.encode(this)
  local out = temper.bytesbuilder_constructor()
  Ihdr.encodeTo(this, out)
  return temper.bytesbuilder_tobytes(out)
end

function Ihdr.truncated()
  temper.bubble()
end

function Ihdr.extraBytes()
  temper.bubble()
end

---@param h layouts.Ihdr
---@return string
local function ihdrByHand(h)
  local out = temper.bytesbuilder_constructor()
  temper.bytesbuilder_appendu32be(out, h.width)
  temper.bytesbuilder_appendu32be(out, h.height)
  temper.bytesbuilder_appendu8(out, h.bitDepth)
  temper.bytesbuilder_appendu8(out, h.colorType)
  temper.bytesbuilder_appendu8(out, h.compressionMethod)
  temper.bytesbuilder_appendu8(out, h.filterMethod)
  temper.bytesbuilder_appendu8(out, h.interlaceMethod)
  return temper.bytesbuilder_tobytes(out)
end

---@class layouts.WasmPreamble
---@field magic string
---@field version integer
---@field encode fun(self: layouts.WasmPreamble): string

---@class layouts.WasmPreamble.type: temper.Type
---@field byteSize integer
---@operator call: layouts.WasmPreamble
local WasmPreamble = temper.type("layouts.WasmPreamble")

---@param this layouts.WasmPreamble
---@param magic string
---@param version integer
function WasmPreamble.constructor(this, magic, version)
  if #magic ~= 4 then
    error("WasmPreamble.magic needs length 4, not " .. #magic)
  end
  this.magic = magic
  if version < int64_0 or version > int64_4294967295 then
    error("value " .. temper.int64_tostring(version) .. " out of range for u32")
  end
  this.version = version
end

---@param value layouts.WasmPreamble
---@param out temper.BytesBuilder
function WasmPreamble.encodeTo(value, out)
  temper.bytesbuilder_append(out, value.magic)
  temper.bytesbuilder_appendu32le(out, value.version)
end

---@param bytes string
---@param offset integer
---@return layouts.WasmPreamble
function WasmPreamble.decode(bytes, offset)
  if offset < 0 then
    error("index " .. offset .. " out of bounds for length " .. #bytes)
  end
  if temper.int32_sub(#bytes, offset) < 8 then
    WasmPreamble.truncated()
  end
  local magic2 = temper.bytes_slice(bytes, offset, offset + 4 > 2147483647 and offset + 4 - 4294967296 or offset + 4)
  local version2 = temper.bytes_getu32le(bytes, offset + 4 > 2147483647 and offset + 4 - 4294967296 or offset + 4)
  return WasmPreamble(magic2, version2)
end

---@param bytes string
---@return layouts.WasmPreamble
function WasmPreamble.decodeExact(bytes)
  if #bytes > 8 then
    WasmPreamble.extraBytes()
  end
  return WasmPreamble.decode(bytes, 0)
end

---@param this layouts.WasmPreamble
---@return string
function WasmPreamble.methods.encode(this)
  local out = temper.bytesbuilder_constructor()
  WasmPreamble.encodeTo(this, out)
  return temper.bytesbuilder_tobytes(out)
end

function WasmPreamble.truncated()
  temper.bubble()
end

function WasmPreamble.extraBytes()
  temper.bubble()
end

---@param b string
---@return boolean
local function isWasm(b)
  if #b >= WasmPreamble.byteSize then
    ---@type layouts.WasmPreamble
    local t
    if not temper.pcall(function()
      t = WasmPreamble.decode(b, 0)
    end) then
      error("panic")
    end
    return t.magic == wasmMagic
  else
    return false
  end
end

---@class layouts.After
---@field n integer
---@field encode fun(self: layouts.After): string

---@class layouts.After.type: temper.Type
---@field byteSize integer
---@operator call: layouts.After
local After = temper.type("layouts.After")

---@param this layouts.After
---@param n integer
function After.constructor(this, n)
  if n < 0 or n > 65535 then
    error("value " .. n .. " out of range for u16")
  end
  this.n = n
end

---@param value layouts.After
---@param out temper.BytesBuilder
function After.encodeTo(value, out)
  temper.bytesbuilder_appendu16be(out, value.n)
end

---@param bytes string
---@param offset integer
---@return layouts.After
function After.decode(bytes, offset)
  if offset < 0 then
    error("index " .. offset .. " out of bounds for length " .. #bytes)
  end
  if temper.int32_sub(#bytes, offset) < 2 then
    After.truncated()
  end
  local n2 = temper.bytes_getu16be(bytes, offset)
  return After(n2)
end

---@param bytes string
---@return layouts.After
function After.decodeExact(bytes)
  if #bytes > 2 then
    After.extraBytes()
  end
  return After.decode(bytes, 0)
end

---@param this layouts.After
---@return string
function After.methods.encode(this)
  local out = temper.bytesbuilder_constructor()
  After.encodeTo(this, out)
  return temper.bytesbuilder_tobytes(out)
end

function After.truncated()
  temper.bubble()
end

function After.extraBytes()
  temper.bubble()
end

---@class layouts.Before
---@field tag integer
---@field after layouts.After
---@field encode fun(self: layouts.Before): string

---@class layouts.Before.type: temper.Type
---@field byteSize integer
---@operator call: layouts.Before
local Before = temper.type("layouts.Before")

---@param this layouts.Before
---@param tag integer
---@param after layouts.After
function Before.constructor(this, tag, after)
  if tag < 0 or tag > 255 then
    error("value " .. tag .. " out of range for u8")
  end
  this.tag = tag
  this.after = after
end

---@param value layouts.Before
---@param out temper.BytesBuilder
function Before.encodeTo(value, out)
  temper.bytesbuilder_appendu8(out, value.tag)
  After.encodeTo(value.after, out)
end

---@param bytes string
---@param offset integer
---@return layouts.Before
function Before.decode(bytes, offset)
  if offset < 0 then
    error("index " .. offset .. " out of bounds for length " .. #bytes)
  end
  if temper.int32_sub(#bytes, offset) < Before.byteSize then
    Before.truncated()
  end
  local tag2 = offset >= 0 and string.byte(bytes, offset + 1) or temper.bytes_get(bytes, offset)
  local after2 = After.decode(bytes, offset + 1 > 2147483647 and offset + 1 - 4294967296 or offset + 1)
  return Before(tag2, after2)
end

---@param bytes string
---@return layouts.Before
function Before.decodeExact(bytes)
  if #bytes > Before.byteSize then
    Before.extraBytes()
  end
  return Before.decode(bytes, 0)
end

---@param this layouts.Before
---@return string
function Before.methods.encode(this)
  local out = temper.bytesbuilder_constructor()
  Before.encodeTo(this, out)
  return temper.bytesbuilder_tobytes(out)
end

function Before.truncated()
  temper.bubble()
end

function Before.extraBytes()
  temper.bubble()
end

---@class layouts.Padded
---@field flags boolean[]
---@field encode fun(self: layouts.Padded): string

---@class layouts.Padded.type: temper.Type
---@field byteSize integer
---@operator call: layouts.Padded
local Padded = temper.type("layouts.Padded")

---@param this layouts.Padded
---@param flags boolean[]
function Padded.constructor(this, flags)
  if temper.list_length(flags) ~= 2 then
    error("Padded.flags needs length 2, not " .. temper.list_length(flags))
  end
  this.flags = flags
end

---@param value layouts.Padded
---@param out temper.BytesBuilder
function Padded.encodeTo(value, out)
  do
    local i = 0
    while i < 3 do
      temper.bytesbuilder_appendu8(out, 0)
      i = i + 1 > 2147483647 and i + 1 - 4294967296 or i + 1
    end
  end
  do
    local list = value.flags
    local length = temper.list_length(list)
    local i = 0
    while i < length do
      local e = temper.list_get(list, i)
      i = i + 1 > 2147483647 and i + 1 - 4294967296 or i + 1
      temper.bytesbuilder_appendu8(out, e and 1 or 0)
    end
  end
  do
    local i = 0
    while i < 2 do
      temper.bytesbuilder_appendu8(out, 0)
      i = i + 1 > 2147483647 and i + 1 - 4294967296 or i + 1
    end
  end
end

---@param bytes string
---@param offset integer
---@return layouts.Padded
function Padded.decode(bytes, offset)
  if offset < 0 then
    error("index " .. offset .. " out of bounds for length " .. #bytes)
  end
  if temper.int32_sub(#bytes, offset) < 7 then
    Padded.truncated()
  end
  do
    local i2 = 0
    while i2 < 3 do
      if temper.bytes_get(bytes, offset + i2 < -2147483648 and offset + i2 + 4294967296 or (offset + i2 > 2147483647 and offset + i2 - 4294967296 or offset + i2)) ~= 0 then
        Padded.badPadding()
      end
      i2 = i2 + 1 > 2147483647 and i2 + 1 - 4294967296 or i2 + 1
    end
  end
  local flagsBuilder = temper.listbuilder_constructor()
  do
    local i3 = 0
    while i3 < 2 do
      local byte = temper.bytes_get(bytes, temper.int32_add(offset + 3 > 2147483647 and offset + 3 - 4294967296 or offset + 3, temper.int32_mul(i3, 1)))
      if byte > 1 then
        Padded.badBoolean()
      end
      local item = byte == 1
      temper.listbuilder_add(flagsBuilder, item)
      i3 = i3 + 1 > 2147483647 and i3 + 1 - 4294967296 or i3 + 1
    end
  end
  local flags2 = temper.listbuilder_tolist(flagsBuilder)
  return Padded(flags2)
end

---@param bytes string
---@return layouts.Padded
function Padded.decodeExact(bytes)
  if #bytes > 7 then
    Padded.extraBytes()
  end
  return Padded.decode(bytes, 0)
end

---@param this layouts.Padded
---@return string
function Padded.methods.encode(this)
  local out = temper.bytesbuilder_constructor()
  Padded.encodeTo(this, out)
  return temper.bytesbuilder_tobytes(out)
end

function Padded.truncated()
  temper.bubble()
end

function Padded.extraBytes()
  temper.bubble()
end

function Padded.badBoolean()
  temper.bubble()
end

function Padded.badPadding()
  temper.bubble()
end

---@param at integer
---@return string
local function paddedChanged(at)
  local b = temper.bytesbuilder_constructor()
  temper.bytesbuilder_append(b, paddedBytes)
  temper.bytesbuilder_setu8(b, at, 9)
  ---@type layouts.Padded|temper.Null
  local decoded
  if not temper.pcall(function()
    decoded = Padded.decode(temper.bytesbuilder_tobytes(b), 0)
  end) then
    decoded = temper.null
  end
  if temper.is_null(decoded) then
    return "failed"
  else
    return hex((decoded --[[@as layouts.Padded]]):encode())
  end
end

Ints.byteSize = 22
local ints = Ints(255, -128, 65535, -2, -1, 258, int64_4294967295, int64_16909060)
local intBytes = ints:encode()
temper.log("Ints " .. Ints.byteSize .. ": " .. hex(intBytes))
---@type layouts.Ints
local intsBack
if not temper.pcall(function()
  intsBack = Ints.decodeExact(intBytes)
end) then
  error("panic")
end
temper.log(intsBack.a .. " " .. intsBack.b .. " " .. intsBack.c .. " " .. intsBack.d .. " " .. intsBack.e .. " " .. intsBack.f .. " " .. temper.int64_tostring(intsBack.g) .. " " .. temper.int64_tostring(intsBack.h))
Wide.byteSize = 36
local two = 2.0
local largest = (two - two ^ -23.0) * two ^ 127.0
local int64Min = int64_neg9223372036854775807 - int64_1
local wide = Wide(int64Min, int64_neg1, 0.3333333333333333, 1.5, { largest + two ^ 102.0, -1 / math.huge })
local wideBytes = wide:encode()
temper.log("Wide " .. Wide.byteSize .. ": " .. hex(wideBytes))
local top = temper.list_get(wide.e, 0)
temper.log(temper.int64_tostring(wide.a) .. " " .. temper.int64_tostring(wide.b) .. " " .. temper.float64_tostring(wide.c) .. " " .. tostring(temper.float_eq(wide.c, 0.3333333333333333)) .. " " .. tostring(temper.float_eq(top, largest)))
---@type layouts.Wide
local wideBack
if not temper.pcall(function()
  wideBack = Wide.decodeExact(wideBytes)
end) then
  error("panic")
end
temper.log(tostring(wideBack.a == wide.a) .. " " .. temper.int64_tostring(wideBack.b) .. " " .. tostring(temper.float_eq(wideBack.c, wide.c)) .. " " .. temper.float64_tostring(wideBack.d) .. " " .. tostring(temper.float_eq(temper.list_get(wideBack.e, 0), temper.list_get(wide.e, 0))) .. " " .. temper.float64_tostring(temper.list_get(wideBack.e, 1)))
local nans = temper.bytesbuilder_constructor()
temper.bytesbuilder_appendi64le(nans, int64_0)
temper.bytesbuilder_appendu64bitsle(nans, int64_0)
temper.bytesbuilder_appendu32le(nans, int64_2143289345)
temper.bytesbuilder_appendu64bitsbe(nans, int64_9218868437227405313)
temper.bytesbuilder_appendu32be(nans, int64_2143289345)
temper.bytesbuilder_appendu32be(nans, int64_0)
local nanBytes = temper.bytesbuilder_tobytes(nans)
---@type layouts.Wide
local nanWide
if not temper.pcall(function()
  nanWide = Wide.decodeExact(nanBytes)
end) then
  error("panic")
end
temper.log(temper.float64_tostring(nanWide.c) .. " " .. temper.float64_tostring(nanWide.d) .. " " .. temper.float64_tostring(temper.list_get(nanWide.e, 0)))
temper.log(hex(nanBytes))
temper.log(hex(nanWide:encode()))
temper.log(hex(Wide(int64_0, int64_0, 0.0 / 0.0, 0.0 / 0.0, { 0.0 / 0.0, 0.0 }):encode()))
Point.byteSize = 4
Shape.byteSize = temper.int32_add(18, temper.int32_mul(Point.byteSize, 3))
local shape = Shape(true, 258, Point(-1, 2), { Point(1, 0), Point(0, -2) }, bytesOf({ 65, 66, 67 }), { 1, 256, 65535 }, { false, true })
shapeBytes = shape:encode()
temper.log("Shape " .. Shape.byteSize .. ": " .. hex(shapeBytes))
---@type layouts.Shape
local shapeBack
if not temper.pcall(function()
  shapeBack = Shape.decode(shapeBytes, 0)
end) then
  error("panic")
end
temper.log(tostring(shapeBack.closed) .. " " .. shapeBack.id .. " " .. shapeBack.origin.x .. "," .. shapeBack.origin.y .. " " .. temper.list_get(shapeBack.corners, 1).y .. " " .. hex(shapeBack.tag) .. " " .. temper.list_get(shapeBack.weights, 2) .. " " .. tostring(temper.list_get(shapeBack.flags, 1)))
temper.log("again: " .. tostring(shapeBack:encode() == shapeBytes))
---@type layouts.Point
local point
if not temper.pcall(function()
  point = Point.decode(bytesOf({ 9, 9, 1, 0, 2, 0 }), 2)
end) then
  error("panic")
end
temper.log("point at 2: " .. point.x .. "," .. point.y)
temper.log("short: " .. tryShape(temper.bytes_slice(shapeBytes, 0, 29)))
---@type string
local t
if not temper.pcall(function()
  Point.decode(intBytes, #intBytes)
  t = "decoded"
end) then
  t = "failed"
end
temper.log("at the end: " .. t)
temper.log("bad Boolean: " .. tryShape(changed(0, 2)))
temper.log("checked padding: " .. tryShape(changed(5, 1)))
temper.log("checked trailing padding: " .. tryShape(changed(29, 1)))
temper.log("unchecked padding: " .. tryShape(changed(1, 7)))
local longer = bytesOf({ 1, 2, 3, 4, 5 })
---@type string
local t_1
if not temper.pcall(function()
  Point.decodeExact(longer)
  t_1 = "decoded"
end) then
  t_1 = "failed"
end
temper.log("exact, extra byte: " .. t_1)
---@type layouts.Point
local t_2
if not temper.pcall(function()
  t_2 = Point.decode(longer, 0)
end) then
  error("panic")
end
temper.log("prefix of longer: " .. t_2.y)
Marker.byteSize = 0
local string_ = "no bytes, at the end: " .. Marker.byteSize .. " "
---@type string
local t_3
if not temper.pcall(function()
  Marker.decode(intBytes, #intBytes)
  t_3 = "decoded"
end) then
  t_3 = "failed"
end
temper.log(string_ .. t_3)
Ihdr.byteSize = 13
local chunk = bytesOf({ 0, 0, 0, 64, 0, 0, 0, 78, 8, 6, 0, 0, 0 })
---@type layouts.Ihdr
local ihdr
if not temper.pcall(function()
  ihdr = Ihdr.decodeExact(chunk)
end) then
  error("panic")
end
temper.log("IHDR " .. Ihdr.byteSize .. ": " .. temper.int64_tostring(ihdr.width) .. " x " .. temper.int64_tostring(ihdr.height) .. ", depth " .. ihdr.bitDepth .. ", color type " .. ihdr.colorType .. ", interlace " .. ihdr.interlaceMethod)
temper.log(hex(ihdr:encode()) .. " " .. tostring(ihdr:encode() == ihdrByHand(ihdr)) .. " " .. tostring(ihdr:encode() == chunk))
WasmPreamble.byteSize = 8
wasmMagic = bytesOf({ 0, 97, 115, 109 })
local module_ = bytesOf({ 0, 97, 115, 109, 1, 0, 0, 0, 1, 4 })
---@type layouts.WasmPreamble
local preamble
if not temper.pcall(function()
  preamble = WasmPreamble.decode(module_, 0)
end) then
  error("panic")
end
temper.log("wasm " .. tostring(isWasm(module_)) .. " " .. tostring(isWasm(chunk)) .. " version " .. temper.int64_tostring(preamble.version))
temper.log(hex(WasmPreamble(preamble.magic, int64_1):encode()))
After.byteSize = 2
Before.byteSize = temper.int32_add(1, After.byteSize)
local before = Before(1, After(2))
---@type layouts.Before
local beforeBack
if not temper.pcall(function()
  beforeBack = Before.decodeExact(before:encode())
end) then
  error("panic")
end
temper.log("Before " .. Before.byteSize .. ": " .. hex(before:encode()) .. " " .. beforeBack.after.n)
Padded.byteSize = 7
local padded = Padded({ true, false })
paddedBytes = padded:encode()
temper.log("Padded " .. Padded.byteSize .. ": " .. hex(paddedBytes))
temper.log("wide checked padding: " .. paddedChanged(2))
temper.log("bad Boolean in a list: " .. paddedChanged(4))
temper.log("unchecked trailing padding: " .. paddedChanged(6))
local tooWide = Ihdr(int64_4294967296, int64_78, 8, 6, 0, 0, 0)
temper.log("made " .. temper.int64_tostring(tooWide.width))

return {}
