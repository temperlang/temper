local temper = require("temper-core")
local int64_624485 = temper.int64_constructor(624485)
local int64_150 = temper.int64_constructor(150)
local int64_neg1 = temper.int64_constructor(-1)
local int64_0 = temper.int64_constructor(0)
local int64_1 = temper.int64_constructor(1)
local int64_neg2 = temper.int64_constructor(-2)
local int64_2147483647 = temper.int64_constructor(2147483647)
local int64_neg2147483648 = temper.int64_constructor(-2147483648)
local int64_neg9 = temper.int64_constructor(-9)
local int64_4294967295 = temper.int64_constructor(0, 4294967295)
local int64_10 = temper.int64_constructor(10)
local int64_5 = temper.int64_constructor(5)
local BytesReader = require("std/binary").BytesReader
local toBase64 = require("std/binary").toBase64
local fromBase64 = require("std/binary").fromBase64
local toHex = require("std/binary").toHex
local fromHex = require("std/binary").fromHex
local fromBase64Url = require("std/binary").fromBase64Url
local toBase64Url = require("std/binary").toBase64Url
local appendUleb128 = require("std/binary").appendUleb128
local appendZigzag = require("std/binary").appendZigzag
local toUnsignedString = require("std/binary").toUnsignedString
local zigzagEncode = require("std/binary").zigzagEncode
local zigzagDecode = require("std/binary").zigzagDecode
local compareUnsigned = require("std/binary").compareUnsigned
local divUnsigned = require("std/binary").divUnsigned
local remUnsigned = require("std/binary").remUnsigned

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

do
  local n = 0
  while n <= 6 do
    local bytes = temper.bytes_slice("foobar", 0, n)
    local base64 = toBase64(bytes)
    ---@type string
    local back
    if not temper.pcall(function()
      back = fromBase64(base64)
    end) then
      back = bytesOf({ 238 })
    end
    local digits = toHex(bytes)
    ---@type string
    local again
    if not temper.pcall(function()
      again = fromHex(digits)
    end) then
      again = bytesOf({ 238 })
    end
    temper.log("[" .. base64 .. "] [" .. digits .. "] " .. tostring(back == bytes) .. " " .. tostring(again == bytes))
    n = n + 1 > 2147483647 and n + 1 - 4294967296 or n + 1
  end
end
local foobar = "foobar"
---@type string
local upper
if not temper.pcall(function()
  upper = fromHex("666F6F626172")
end) then
  upper = bytesOf({})
end
temper.log(tostring(upper == foobar))
do
  local list = { "Zm9v YmFy", "Zg=", "Zg===", "Zm9vYg==Zg==", "Zh==", "Zm8_", "Z" }
  local length = temper.list_length(list)
  local i3 = 0
  while i3 < length do
    local text = temper.list_get(list, i3)
    i3 = i3 + 1 > 2147483647 and i3 + 1 - 4294967296 or i3 + 1
    ---@type string
    local t
    if not temper.pcall(function()
      t = fromBase64(text)
    end) then
      t = bytesOf({})
    end
    temper.log(text .. ": " .. #t)
  end
end
local ff = bytesOf({ 255, 254 })
---@type string
local urlDecoded
if not temper.pcall(function()
  urlDecoded = fromBase64Url("__4")
end) then
  urlDecoded = bytesOf({})
end
---@type string
local urlPadded
if not temper.pcall(function()
  urlPadded = fromBase64Url("__4=")
end) then
  urlPadded = bytesOf({})
end
temper.log(toBase64(ff) .. " " .. toBase64Url(ff) .. " " .. toHex(urlDecoded) .. " " .. #urlPadded)
---@type string
local odd
if not temper.pcall(function()
  odd = fromHex("abc")
end) then
  odd = bytesOf({})
end
---@type string
local spaced
if not temper.pcall(function()
  spaced = fromHex("ab cd")
end) then
  spaced = bytesOf({})
end
---@type string
local mixed
if not temper.pcall(function()
  mixed = fromHex("ABcd")
end) then
  mixed = bytesOf({})
end
temper.log(#odd .. " " .. #spaced .. " " .. toHex(mixed))
local out = temper.bytesbuilder_constructor()
appendUleb128(out, int64_624485)
appendUleb128(out, int64_150)
appendUleb128(out, int64_neg1)
do
  local list2 = { int64_0, int64_neg1, int64_1, int64_neg2, int64_2147483647, int64_neg2147483648 }
  local length2 = temper.list_length(list2)
  local i4 = 0
  while i4 < length2 do
    local v = temper.list_get(list2, i4)
    i4 = i4 + 1 > 2147483647 and i4 + 1 - 4294967296 or i4 + 1
    appendZigzag(out, v)
  end
end
local varints = temper.bytesbuilder_tobytes(out)
temper.log(toHex(varints))
local reader = BytesReader(varints)
---@type integer
local t_1
if not temper.pcall(function()
  t_1 = reader:readUleb128()
end) then
  t_1 = int64_neg9
end
local value = temper.int64_tostring(t_1) .. " "
---@type integer
local t_2
if not temper.pcall(function()
  t_2 = reader:readUleb128()
end) then
  t_2 = int64_neg9
end
local string_ = value .. temper.int64_tostring(t_2) .. " "
---@type integer
local t_3
if not temper.pcall(function()
  t_3 = reader:readUleb128()
end) then
  t_3 = int64_neg9
end
temper.log(string_ .. toUnsignedString(t_3) .. " " .. reader.position)
local zigzags = temper.stringbuilder_constructor()
do
  local i = 0
  while i < 6 do
    ---@type integer
    local t_4
    if not temper.pcall(function()
      t_4 = reader:readZigzag()
    end) then
      t_4 = int64_neg9
    end
    temper.stringbuilder_append(zigzags, " " .. temper.int64_tostring(t_4))
    i = i + 1 > 2147483647 and i + 1 - 4294967296 or i + 1
  end
end
temper.log("zigzag:" .. temper.stringbuilder_tostring(zigzags) .. " " .. reader.remaining)
temper.log(temper.int64_tostring(zigzagEncode(int64_2147483647)) .. " " .. temper.int64_tostring(zigzagEncode(int64_neg2147483648)) .. " " .. temper.int64_tostring(zigzagDecode(int64_4294967295)))
local sixtyFiveBits = temper.bytesbuilder_constructor()
do
  local i2 = 0
  while i2 < 9 do
    temper.bytesbuilder_appendu8(sixtyFiveBits, 128)
    i2 = i2 + 1 > 2147483647 and i2 + 1 - 4294967296 or i2 + 1
  end
end
temper.bytesbuilder_appendu8(sixtyFiveBits, 2)
local tooLong = BytesReader(temper.bytesbuilder_tobytes(sixtyFiveBits))
local truncated = BytesReader(bytesOf({ 1, 229, 142 }), 1)
---@type integer
local t_5
if not temper.pcall(function()
  t_5 = tooLong:readUleb128()
end) then
  t_5 = int64_neg9
end
local string_2 = temper.int64_tostring(t_5) .. " " .. tooLong.position .. " "
---@type integer
local t_6
if not temper.pcall(function()
  t_6 = truncated:readUleb128()
end) then
  t_6 = int64_neg9
end
temper.log(string_2 .. temper.int64_tostring(t_6) .. " " .. truncated.position)
local r = BytesReader(bytesOf({ 1, 2, 3, 4, 5 }))
---@type integer
local t_7
if not temper.pcall(function()
  t_7 = r:readU16Be()
end) then
  t_7 = -1
end
local string_5 = t_7 .. " "
---@type integer
local t_8
if not temper.pcall(function()
  t_8 = r:readU16Le()
end) then
  t_8 = -1
end
local string_4 = string_5 .. t_8 .. " "
---@type integer
local t_9
if not temper.pcall(function()
  t_9 = r:readU16Be()
end) then
  t_9 = -1
end
local string_3 = string_4 .. t_9 .. " " .. r.position .. " " .. r.remaining .. " "
---@type string
local t_10
if not temper.pcall(function()
  t_10 = r:readBytes(1)
end) then
  t_10 = bytesOf({})
end
temper.log(string_3 .. toHex(t_10) .. " " .. r.remaining)
temper.log(toUnsignedString(int64_neg1) .. " " .. compareUnsigned(int64_neg1, int64_1) .. " " .. compareUnsigned(int64_1, int64_neg1) .. " " .. compareUnsigned(int64_neg2, int64_neg2))
---@type integer
local tenth
if not temper.pcall(function()
  tenth = divUnsigned(int64_neg1, int64_10)
end) then
  tenth = int64_0
end
---@type integer
local lastDigit
if not temper.pcall(function()
  lastDigit = remUnsigned(int64_neg1, int64_10)
end) then
  lastDigit = int64_0
end
---@type integer
local byHuge
if not temper.pcall(function()
  byHuge = divUnsigned(int64_neg1, int64_neg2)
end) then
  byHuge = int64_0
end
---@type integer
local smallByHuge
if not temper.pcall(function()
  smallByHuge = divUnsigned(int64_5, int64_neg2)
end) then
  smallByHuge = int64_0
end
temper.log(temper.int64_tostring(tenth) .. " " .. temper.int64_tostring(lastDigit) .. " " .. temper.int64_tostring(byHuge) .. " " .. temper.int64_tostring(smallByHuge))

return {}
