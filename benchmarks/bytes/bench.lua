-- Times the generated `bytes` benchmarks against hand-written Lua doing
-- the same work, for temper-be-lua's `bytes_benchmarks` test, as
-- bench.mjs does for JavaScript: a warm-up run of each side that checks
-- both give the same value, then 9 rounds, alternating which side goes
-- first, and each side's median, in CPU milliseconds (`os.clock`). A
-- workload with no hand-written side on this Lua (LuaJIT has no
-- `string.pack` or `utf8`) times the Temper side alone.

local bench = require("bytesbench")

local ROUNDS = 9
local SIZE = 1048576
local RECORDS = math.floor(SIZE / 7)
local F32S = SIZE / 4

local function bytes_of(n, byte)
  local parts = {}
  for i = 0, n - 1 do
    parts[#parts + 1] = string.char(byte(i))
  end
  return table.concat(parts)
end

local input = bytes_of(SIZE, function(i) return (i * 31 + 7) % 256 end)
local text = string.rep("Temper \195\169\226\130\172\240\159\152\128 ", 4096)
local valid = string.rep("Temper \195\169\226\130\172\240\159\152\128 ", 61680)
-- Every fourth byte 0xFF, which no UTF-8 has, so each is one U+FFFD.
local invalid = bytes_of(SIZE, function(i)
  if i % 4 == 3 then
    return 255
  end
  return 65 + i % 26
end)

local pack, unpack = string.pack, string.unpack

local function wrap32(n)
  n = n % 4294967296
  if n >= 2147483648 then
    n = n - 4294967296
  end
  return n
end

local hand_sum_i32_le, hand_sum_u32_le, hand_build_records, hand_build_f32s
local hand_round_trips
if pack then
  hand_sum_i32_le = function(b)
    local sum = 0
    for i = 1, #b - 3, 4 do
      sum = sum + unpack("<i4", b, i)
    end
    return wrap32(sum)
  end
  hand_sum_u32_le = function(b)
    local sum = 0
    for i = 1, #b - 3, 4 do
      sum = sum + unpack("<I4", b, i)
    end
    return sum
  end
  hand_build_records = function(count)
    local parts = {}
    for i = 0, count - 1 do
      parts[#parts + 1] = pack(">BH<i4", i % 256, i % 65536, i)
    end
    return table.concat(parts)
  end
  hand_build_f32s = function(count)
    local parts = {}
    for i = 0, count - 1 do
      parts[#parts + 1] = pack("<f", i * 0.1)
    end
    return table.concat(parts)
  end
  hand_round_trips = function(s, times)
    local total = 0
    for _ = 1, times do
      assert(utf8.len(s))
      total = total + #s
    end
    return total
  end
else
  local byte = string.byte
  hand_sum_i32_le = function(b)
    local sum = 0
    for i = 1, #b - 3, 4 do
      local b0, b1, b2, b3 = byte(b, i, i + 3)
      sum = wrap32(sum + wrap32(b0 + b1 * 256 + b2 * 65536 + b3 * 16777216))
    end
    return sum
  end
  hand_sum_u32_le = function(b)
    local sum = 0
    for i = 1, #b - 3, 4 do
      local b0, b1, b2, b3 = byte(b, i, i + 3)
      sum = sum + b0 + b1 * 256 + b2 * 65536 + b3 * 16777216
    end
    return sum
  end
  hand_build_records = function(count)
    local char = string.char
    local parts = {}
    for i = 0, count - 1 do
      local u = i % 4294967296
      parts[#parts + 1] = char(
        i % 256, math.floor(i / 256) % 256, i % 256,
        u % 256, math.floor(u / 256) % 256, math.floor(u / 65536) % 256,
        math.floor(u / 16777216) % 256)
    end
    return table.concat(parts)
  end
end

local function hand_hex_round_trip(b)
  local hex = b:gsub(".", function(c) return string.format("%02x", c:byte()) end)
  local back = hex:gsub("%x%x", function(h) return string.char(tonumber(h, 16)) end)
  return #back
end

local function hand_lossy(b)
  local out = b:gsub("\255", "\239\191\189")
  return out
end

-- A whole number as its digits, as LuaJIT's doubles and the runtime's
-- Int64s show them alike.
local function shown_value(x)
  if type(x) == "number" and x == math.floor(x) then
    return string.format("%.0f", x)
  end
  return tostring(x)
end

local function same(a, b)
  return a == b or shown_value(a) == shown_value(b)
end

local function length(f)
  if f then
    return function(n) return #f(n) end
  end
end

local function at(f, x, y)
  if f then
    return function() return f(x, y) end
  end
end

local workloads = {
  { "typed reads, i32", function() return bench.sumI32Le(input) end, at(hand_sum_i32_le, input) },
  { "typed reads, u32", function() return bench.sumU32Le(input) end, at(hand_sum_u32_le, input) },
  { "typed reads, f64", function() return bench.sumF64Le(input) end, nil },
  { "typed reads, i64", function() return tostring(bench.sumI64Le(input)) end, nil },
  { "f64 appends", function() return #bench.buildF64s(SIZE / 8) end, nil },
  { "utf-8 appends", function() return bench.appendUtf8s(text, 64) end, nil },
  { "an export that only reads 1 MiB", function() return bench.lengthOf(input) end, function() return #input end },
  { "an export that stores 1 MiB", function() return bench.storeLength(input) end, function() return #input end },
  { "builder appends", function() return #bench.buildRecords(RECORDS) end, at(length(hand_build_records), RECORDS) },
  { "f32 appends", function() return #bench.buildFloats(F32S) end, at(length(hand_build_f32s), F32S) },
  { "utf-8 round trips", function() return bench.utf8RoundTrips(text, 64) end, at(hand_round_trips, text, 64) },
  { "lossy decode, 1 MiB valid", function() return bench.decodeLossy(valid) end, function() return hand_lossy(valid) end },
  { "lossy decode, 1 MiB 25% invalid", function() return bench.decodeLossy(invalid) end, function() return hand_lossy(invalid) end },
  { "hex round trip, 1 MiB", function() return bench.hexRoundTrip(input) end, function() return hand_hex_round_trip(input) end },
  { "base64 round trip, 1 MiB", function() return bench.base64RoundTrip(input) end, nil },
}

local function time(f)
  local start = os.clock()
  local value = f()
  return (os.clock() - start) * 1000, value
end

local function median(xs)
  local sorted = {}
  for i, x in ipairs(xs) do
    sorted[i] = x
  end
  table.sort(sorted)
  return sorted[math.floor(#sorted / 2) + 1]
end

local function shown(xs)
  local parts = {}
  for i, x in ipairs(xs) do
    parts[i] = string.format("%.2f", x)
  end
  return table.concat(parts, " ")
end

for _, w in ipairs(workloads) do
  local name, temper, hand = w[1], w[2], w[3]
  local _, a = time(temper)
  if hand then
    local _, b = time(hand)
    if not same(a, b) then
      error(name .. ": Temper gave " .. tostring(a):sub(1, 80) .. ", hand-written " .. tostring(b):sub(1, 80))
    end
  end
  local temper_times, hand_times = {}, {}
  for round = 0, ROUNDS - 1 do
    if round % 2 == 0 then
      temper_times[#temper_times + 1] = time(temper)
      if hand then hand_times[#hand_times + 1] = time(hand) end
    else
      if hand then hand_times[#hand_times + 1] = time(hand) end
      temper_times[#temper_times + 1] = time(temper)
    end
  end
  local t = median(temper_times)
  print(name .. ": temper ms " .. shown(temper_times))
  if hand then
    local h = median(hand_times)
    print(name .. ": hand ms " .. shown(hand_times))
    print(string.format("%s: median temper %.2f hand %.2f ratio %.2f", name, t, h, t / h))
  else
    print(string.format("%s: median temper %.2f (no hand-written side here)", name, t))
  end
end
