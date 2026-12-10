local temper = require("temper-core")

---@type string
local kept
---@type string[]
local keptList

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

---@param data string
local function keep(data)
  kept = data
end

---@param data string|temper.Null
local function keepMaybe(data)
  if not temper.is_null(data) then
    kept = data --[[@as string]]
  end
end

---@return string
local function held()
  return kept
end

---@param present boolean
---@return string|temper.Null
local function heldIf(present)
  if present then
    return kept
  else
    return temper.null
  end
end

---@return string
local function heldHex()
  return toHex(kept)
end

---@class bytes-host.Box
---@field stored string
---@field bytes string
---@field hex fun(self: bytes-host.Box): string

---@class bytes-host.Box.type: temper.Type
---@operator call: bytes-host.Box
local Box = temper.type("bytes-host.Box")

---@param this bytes-host.Box
---@param data string
function Box.constructor(this, data)
  this.stored = data
end

---@param this bytes-host.Box
---@return string
function Box.get.bytes(this)
  return this.stored
end

---@param this bytes-host.Box
---@return string
function Box.methods.hex(this)
  return toHex(this.stored)
end

---@param data string
---@return string
local function same(data)
  return data
end

---@param data string
---@return string
local function decoded(data)
  ---@type string
  local strict
  if not temper.pcall(function()
    strict = stringFromUtf8(data)
  end) then
    strict = "invalid"
  end
  return strict .. " " .. stringFromUtf8Lossy(data)
end

---@param parts string[]
local function keepAll(parts)
  keptList = parts
end

---@return string
local function keptAllHex()
  return temper.listed_join(keptList, ",", function(b) return toHex(b) end)
end

---@class bytes-host.Packet
---@field payload string

---@class bytes-host.Packet.type: temper.Type
---@operator call: bytes-host.Packet
local Packet = temper.type("bytes-host.Packet")

---@param this bytes-host.Packet
---@param payload string
function Packet.constructor(this, payload)
  this.payload = payload
end

---@class bytes-host.Sink
---@field take fun(self: bytes-host.Sink, data: string)

---@class bytes-host.Sink.type: temper.Type
local Sink = temper.type("bytes-host.Sink")

---@param sink bytes-host.Sink
local function feed(sink)
  sink:take(kept)
end

---@param one integer
---@return integer
local function counted(one)
  local n = 0
  ---@return integer
  local function next_()
    n = n + 1 > 2147483647 and n + 1 - 4294967296 or n + 1
    return n
  end
  local int32 = n
  ---@type integer
  local t
  if not temper.pcall(function()
    t = temper.int32_div(next_(), one)
  end) then
    t = 0
  end
  return int32 + t < -2147483648 and int32 + t + 4294967296 or (int32 + t > 2147483647 and int32 + t - 4294967296 or int32 + t)
end

---@return integer
local function thrown()
  local n = 0
  ---@return integer
  local function next_()
    n = n + 1 > 2147483647 and n + 1 - 4294967296 or n + 1
    return n
  end
  local int32 = n
  ---@type integer
  local t
  if not temper.pcall(function()
    t = next_()
  end) then
    t = 0
  end
  return int32 + t < -2147483648 and int32 + t + 4294967296 or (int32 + t > 2147483647 and int32 + t - 4294967296 or int32 + t)
end

local bytes = "\001\002"
kept = temper.bytesbuilder_tobytes(temper.bytesbuilder_constructor())
keptList = {}
keep(bytes)
local box = Box(held())
local string_ = heldHex() .. " " .. box:hex() .. " "
local subject = heldIf(true)
temper.log(string_ .. #(temper.is_null(subject) and box.bytes or (subject --[[@as string]])))
temper.log(tostring(counted(1)))
temper.log(tostring(thrown()))

return {
  keep = keep,
  keepMaybe = keepMaybe,
  held = held,
  heldIf = heldIf,
  heldHex = heldHex,
  Box = Box,
  same = same,
  decoded = decoded,
  keepAll = keepAll,
  keptAllHex = keptAllHex,
  Packet = Packet,
  Sink = Sink,
  feed = feed,
}
