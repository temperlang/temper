local temper = require("temper-core")
local tested = require("callback-walks")["$test"]
local luaunit = require("luaunit")
luaunit.FAILURE_PREFIX = temper.test_failure_prefix

---@return string[]
local function words()
  local w = temper.listbuilder_constructor()
  do
    local i = 0
    while i < 3 do
      temper.listbuilder_add(w, "w" .. i)
      i = temper.int32_add(i, 1)
    end
  end
  return w
end

---@return integer
local function reduceFromGrowing()
  local g = temper.list_tolistbuilder({ 1, 2 })
  ---@param sum integer
  ---@param n integer
  ---@return integer
  local function fn(sum, n)
    if temper.listbuilder_length(g) < 4 then
      temper.listbuilder_add(g, 9)
    end
    return temper.int32_add(temper.int32_mul(sum, 10), n)
  end
  return temper.listed_reducefrom(g, 0, fn)
end

---@return integer
local function mapShrinking()
  local w = words()
  ---@param s string
  ---@return string
  local function fn(s)
    if temper.listbuilder_length(w) > 1 then
      temper.listbuilder_removelast(w)
    end
    return s
  end
  return temper.list_length(temper.listed_map(w, fn))
end

---@return integer
local function reduceShrinking()
  local w = words()
  ---@param all string
  ---@param s string
  ---@return string
  local function fn(all, s)
    if temper.listbuilder_length(w) > 1 then
      temper.listbuilder_removelast(w)
    end
    return all
  end
  local all2 = temper.listed_reduce(w, fn)
  if all2 == "" then
    return 0
  else
    return 1
  end
end

---@return integer
local function filterGrowing()
  local g = temper.list_tolistbuilder({ 1, 2 })
  ---@param n integer
  ---@return boolean
  local function fn(n)
    if temper.listbuilder_length(g) < 4 then
      temper.listbuilder_add(g, 9)
    end
    return true
  end
  return temper.list_length(temper.listed_filter(g, fn))
end

---@return integer
local function joinGrowing()
  local g = temper.list_tolistbuilder({ 1, 2 })
  ---@param n integer
  ---@return string
  local function fn(n)
    if temper.listbuilder_length(g) < 4 then
      temper.listbuilder_add(g, 9)
    end
    return tostring(n)
  end
  local joined = temper.listed_join(g, ",", fn)
  if joined == "" then
    return 0
  else
    return 1
  end
end

---@return table<string, integer>
local function letters()
  local m = temper.mapbuilder_constructor()
  temper.mapbuilder_set(m, "a" .. 1, 1)
  temper.mapbuilder_set(m, "b" .. 2, 2)
  temper.mapbuilder_set(m, "c" .. 3, 3)
  return m
end

---@return integer
local function forEachRemoving()
  local m = letters()
  local sum = 0
  ---@param k string
  ---@param v integer
  local function fn(k, v)
    if temper.mapped_has(m, "c3") then
      if not temper.catch(function()
        temper.mapbuilder_remove(m, "c3")
      end, temper.MissingKey) then
      end
    end
    sum = temper.int32_add(sum, v)
  end
  temper.mapped_foreach(m, fn)
  return sum
end

---@return integer
local function forEachAdding()
  local m = letters()
  local count = 0
  ---@param k string
  ---@param v integer
  local function fn(k, v)
    count = temper.int32_add(count, 1)
    if temper.mapped_length(m) < 30 then
      temper.mapbuilder_set(m, "k" .. temper.mapped_length(m), 1)
    end
  end
  temper.mapped_foreach(m, fn)
  return count
end

---@return integer
local function toListWithRemoving()
  local m = letters()
  ---@param k string
  ---@param v integer
  ---@return integer
  local function fn(k, v)
    if temper.mapped_has(m, "c3") then
      if not temper.catch(function()
        temper.mapbuilder_remove(m, "c3")
      end, temper.MissingKey) then
      end
    end
    return v
  end
  return temper.list_length(temper.mapped_tolistwith(m, fn))
end

Test_ = {}

function Test_.test_walk_reduce_from_growing()
  temper.test("walk reduce from growing", function(test)
    temper.log("reduceFrom growing " .. reduceFromGrowing())
  end)
end

function Test_.test_walk_map_shrinking()
  temper.test("walk map shrinking", function(test)
    temper.log("map shrinking " .. mapShrinking())
  end)
end

function Test_.test_walk_reduce_shrinking()
  temper.test("walk reduce shrinking", function(test)
    temper.log("reduce shrinking " .. reduceShrinking())
  end)
end

function Test_.test_walk_filter_growing()
  temper.test("walk filter growing", function(test)
    temper.log("filter growing " .. filterGrowing())
  end)
end

function Test_.test_walk_join_growing()
  temper.test("walk join growing", function(test)
    temper.log("join growing " .. joinGrowing())
  end)
end

function Test_.test_walk_for_each_removing()
  temper.test("walk for each removing", function(test)
    temper.log("forEach removing " .. forEachRemoving())
  end)
end

function Test_.test_walk_for_each_adding()
  temper.test("walk for each adding", function(test)
    temper.log("forEach adding " .. forEachAdding())
  end)
end

function Test_.test_walk_to_list_with_removing()
  temper.test("walk to list with removing", function(test)
    temper.log("toListWith removing " .. toListWithRemoving())
  end)
end

luaunit.LuaUnit.run("--pattern", "^Test_%.", ...)
