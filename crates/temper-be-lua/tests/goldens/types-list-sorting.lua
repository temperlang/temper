local temper = require("temper-core")
local int64_16807 = temper.int64_constructor(16807)
local int64_2147483647 = temper.int64_constructor(2147483647)
local int64_1172 = temper.int64_constructor(1172)

---@type string[]
local shapeNames
---@type sorting.Random
local random

---Gives a class's instances a `__tostring` that calls their `toString`.
---@param class temper.Type
local function with_tostring(class)
  local construct = class.constructor
  ---@type table?
  local meta = nil
  class.constructor = function(this, ...)
    if meta == nil then
      meta = {}
      for k, v in _G.pairs(_G.getmetatable(this)) do
        meta[k] = v
      end
      meta.__tostring = function(self)
        return self:toString()
      end
    end
    _G.setmetatable(this, meta)
    construct(this, ...)
  end
end

---@class sorting.Entry
---@field id integer
---@field group integer
---@field toString fun(self: sorting.Entry): string

---@class sorting.Entry.type: temper.Type
---@operator call: sorting.Entry
local Entry = temper.type("sorting.Entry")

---@param this sorting.Entry
---@param id integer
---@param group integer
function Entry.constructor(this, id, group)
  this.id = id
  this.group = group
end

---@param this sorting.Entry
---@return string
function Entry.methods.toString(this)
  return "{ id: " .. this.id .. ", group: " .. this.group .. " }"
end

with_tostring(Entry)

---@param ints integer[]
local function mungeInts(ints)
  local builder = temper.list_tolistbuilder(ints)
  temper.listbuilder_sort(builder, function(a, b) return temper.int32_sub(a, b) end)
  temper.log(temper.listed_join(temper.listed_sorted(ints, function(a2, b2) return temper.int32_sub(a2, b2) end), ", ", function(a3) return tostring(a3) end))
  temper.log(temper.listed_join(builder, ", ", function(a4) return tostring(a4) end))
end

---@param floats number[]
local function mungeFloats(floats)
  local builder = temper.list_tolistbuilder(floats)
  ---@param a number
  ---@param b number
  ---@return integer
  local function compareFloats(a, b)
    return temper.float64_toint32unsafe(temper.float64_sign(a - b))
  end
  temper.listbuilder_sort(builder, compareFloats)
  temper.log(temper.listed_join(temper.listed_sorted(floats, compareFloats), ", ", function(a2) return temper.float64_tostring(a2) end))
  temper.log(temper.listed_join(builder, ", ", function(a3) return temper.float64_tostring(a3) end))
end

---@class sorting.Item
---@field key integer
---@field index integer

---@class sorting.Item.type: temper.Type
---@operator call: sorting.Item
local Item = temper.type("sorting.Item")

---@param this sorting.Item
---@param key integer
---@param index integer
function Item.constructor(this, key, index)
  this.key = key
  this.index = index
end

---@class sorting.Random
---@field seed integer
---@field next fun(self: sorting.Random, limit: integer): integer
---@field state integer

---@class sorting.Random.type: temper.Type
---@operator call: sorting.Random
local Random = temper.type("sorting.Random")

---@param this sorting.Random
---@param seed integer
function Random.constructor(this, seed)
  this.seed = seed
end

---@param this sorting.Random
---@param limit integer
---@return integer
function Random.methods.next(this, limit)
  this.seed = temper.int64_mod(this.seed * int64_16807, int64_2147483647)
  ---@type integer
  local value
  if not temper.pcall(function()
    value = temper.int64_mod(this.seed, temper.int32_toint64(limit))
  end) then
    error("panic")
  end
  return temper.int64_toint32unsafe(value)
end

---@param this sorting.Random
---@return integer
function Random.get.state(this)
  return this.seed
end

---@param name string
---@param n integer
---@param i integer
---@param random sorting.Random
---@return integer
local function shapeKey(name, n, i, random)
  local key = name == "descending_big" and (i == temper.int32_sub(n, 1) and n or temper.int32_sub(temper.int32_sub(n, 1), i)) or (name == "descending_rest" and (i < temper.int32_div(temper.int32_mul(2, n), 3) and temper.int32_sub(temper.int32_sub(n, 1), i) or random:next(temper.int32_add(n, 1))) or (name == "dups" and random:next(4) or (name == "equal" and 7 or (name == "nearly" and (n > 1 and i == temper.int32_sub(n, 1) and 0 or temper.int32_add(i, 1)) or (name == "random" and random:next(temper.int32_add(n, 1)) or (name == "reversed" and temper.int32_sub(temper.int32_sub(n, 1), i) or (name == "reversed_dups" and temper.int32_div(temper.int32_sub(temper.int32_sub(n, 1), i), 3) or (name == "sawtooth" and temper.int32_mod(temper.int32_add(i, 1), 5) or (name == "sorted" and temper.int32_add(i, 1) or (name == "sorted_tail" and (i >= temper.int32_sub(n, 3) and random:next(temper.int32_add(n, 1)) or temper.int32_add(i, 1)) or (name == "swapped" and (i == temper.int32_sub(temper.int32_div(n, 2), 1) and temper.int32_add(i, 2) or (i == temper.int32_div(n, 2) and i > 0 and i or temper.int32_add(i, 1))) or error("panic"))))))))))))
  return key
end

---@param name string
---@param n integer
---@param random sorting.Random
---@return sorting.Item[]
local function shapeItems(name, n, random)
  local items = temper.listbuilder_constructor()
  do
    local i = 0
    while i < n do
      temper.listbuilder_add(items, Item(shapeKey(name, n, i, random), i))
      i = temper.int32_add(i, 1)
    end
  end
  return temper.listbuilder_tolist(items)
end

---@param items sorting.Item[]
---@return sorting.Item[]
local function reference(items)
  local most = 0
  do
    local length = temper.list_length(items)
    local i = 0
    while i < length do
      local item = temper.list_get(items, i)
      i = temper.int32_add(i, 1)
      most = math.max(most, item.key)
    end
  end
  local starts = temper.listbuilder_constructor()
  do
    local k = 0
    while k <= temper.int32_add(most, 1) do
      temper.listbuilder_add(starts, 0)
      k = temper.int32_add(k, 1)
    end
  end
  do
    local length = temper.list_length(items)
    local i = 0
    while i < length do
      local item = temper.list_get(items, i)
      i = temper.int32_add(i, 1)
      temper.listbuilder_set(starts, temper.int32_add(item.key, 1), temper.int32_add(temper.listed_get(starts, temper.int32_add(item.key, 1)), 1))
    end
  end
  do
    local k = 1
    while k <= temper.int32_add(most, 1) do
      temper.listbuilder_set(starts, k, temper.int32_add(temper.listed_get(starts, k), temper.listed_get(starts, temper.int32_sub(k, 1))))
      k = temper.int32_add(k, 1)
    end
  end
  local out = temper.list_tolistbuilder(items)
  do
    local length = temper.list_length(items)
    local i = 0
    while i < length do
      local item = temper.list_get(items, i)
      i = temper.int32_add(i, 1)
      temper.listbuilder_set(out, temper.listed_get(starts, item.key), item)
      temper.listbuilder_set(starts, item.key, temper.int32_add(temper.listed_get(starts, item.key), 1))
    end
  end
  return temper.listbuilder_tolist(out)
end

---@param got sorting.Item[]
---@param want sorting.Item[]
---@return boolean
local function sameOrder(got, want)
  if temper.listed_length(got) ~= temper.listed_length(want) then
    return false
  end
  do
    local i = 0
    while i < temper.listed_length(want) do
      if temper.listed_get(got, i).index ~= temper.listed_get(want, i).index then
        return false
      end
      i = temper.int32_add(i, 1)
    end
  end
  return true
end

---@param what string
---@param items sorting.Item[]
---@param compare fun(arg0: sorting.Item, arg1: sorting.Item): integer
---@return boolean
local function checkSorts(what, items, compare)
  local want = reference(items)
  local builder = temper.list_tolistbuilder(items)
  local ok = true
  if not sameOrder(temper.listed_sorted(items, compare), want) then
    temper.log(what .. ": List sorted differs")
    ok = false
  end
  if not sameOrder(temper.listed_sorted(builder, compare), want) then
    temper.log(what .. ": ListBuilder sorted differs")
    ok = false
  end
  if not sameOrder(builder, items) then
    temper.log(what .. ": sorted changed its input")
    ok = false
  end
  temper.listbuilder_sort(builder, compare)
  if not sameOrder(builder, want) then
    temper.log(what .. ": ListBuilder sort differs")
    ok = false
  end
  return ok
end

---@param label string
---@param compare fun(arg0: sorting.Item, arg1: sorting.Item): integer
local function bySign(label, compare)
  local ok = true
  do
    local length = temper.list_length(shapeNames)
    local i = 0
    while i < length do
      local name = temper.list_get(shapeNames, i)
      i = temper.int32_add(i, 1)
      do
        local list = { 2, 13, 100, 1000 }
        local length2 = temper.list_length(list)
        local i2 = 0
        while i2 < length2 do
          local n = temper.list_get(list, i2)
          i2 = temper.int32_add(i2, 1)
          if not checkSorts(name .. " " .. n .. " by " .. label, shapeItems(name, n, random), compare) then
            ok = false
          end
        end
      end
    end
  end
  if ok then
    temper.log("by " .. label .. " ok")
  end
end

---@param a sorting.Item
---@param b sorting.Item
---@return integer
local function millionsApart(a, b)
  return temper.int32_mul(temper.int32_sub(a.key, b.key), 1000000)
end

local entries = temper.list_tolistbuilder({ Entry(0, 0), Entry(1, 1), Entry(2, 2), Entry(3, 0), Entry(4, 1), Entry(5, 2), Entry(6, 0), Entry(7, 1), Entry(8, 2) })
local sortedEntries = temper.listed_sorted(entries, function(a, b) return temper.int32_sub(a.group, b.group) end)
temper.log(temper.listed_join(sortedEntries, "\n", function(a) return a:toString() end))
temper.log(temper.listed_get(entries, 1):toString())
temper.listbuilder_sort(entries, function(a, b) return temper.int32_sub(a.group, b.group) end)
temper.log(temper.listed_join(entries, "\n", function(a) return a:toString() end))
mungeInts({ 2, 1 })
mungeFloats({ 3.4, 1.2 })
local first = Random(int64_1172)
local firstValues = temper.listbuilder_constructor()
do
  local i = 0
  while i < 5 do
    temper.listbuilder_add(firstValues, first:next(1000))
    i = temper.int32_add(i, 1)
  end
end
temper.log("prng " .. temper.listed_join(firstValues, ", ", function(a) return tostring(a) end))
shapeNames = { "descending_big", "descending_rest", "dups", "equal", "nearly", "random", "reversed", "reversed_dups", "sawtooth", "sorted", "sorted_tail", "swapped" }
local sizes = temper.listbuilder_constructor()
do
  local n = 0
  while n <= 40 do
    temper.listbuilder_add(sizes, n)
    n = temper.int32_add(n, 1)
  end
end
temper.listbuilder_addall(sizes, { 63, 64, 65, 100, 257, 1000, 3001 })
random = Random(int64_1172)
do
  local length = temper.list_length(shapeNames)
  local i2 = 0
  while i2 < length do
    local name = temper.list_get(shapeNames, i2)
    i2 = temper.int32_add(i2, 1)
    local passed = 0
    do
      local list = temper.listbuilder_tolist(sizes)
      local length2 = temper.list_length(list)
      local i3 = 0
      while i3 < length2 do
        local n2 = temper.list_get(list, i3)
        i3 = temper.int32_add(i3, 1)
        local ok = checkSorts(name .. " " .. n2, shapeItems(name, n2, random), function(a, b) return temper.int32_sub(a.key, b.key) end)
        if ok then
          passed = temper.int32_add(passed, 1)
        end
      end
    end
    temper.log(name .. ": " .. passed .. " sizes ok")
  end
end
bySign("Int difference * 1", function(a, b) return temper.int32_sub(a.key, b.key) end)
bySign("Int difference * 1000000", millionsApart)
bySign("Float64 difference * 0.25", function(a, b) return temper.float64_toint32unsafe(temper.float64_sign((temper.int32_tofloat64(a.key) - temper.int32_tofloat64(b.key)) * 0.25)) end)
temper.log("prng ends at " .. temper.int64_tostring(random.state))

return {}
