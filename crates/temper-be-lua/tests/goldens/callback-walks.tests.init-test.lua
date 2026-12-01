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

---@return table<string, integer>
local function letters()
  local m = temper.mapbuilder_constructor()
  temper.mapbuilder_set(m, "a" .. 1, 1)
  temper.mapbuilder_set(m, "b" .. 2, 2)
  temper.mapbuilder_set(m, "c" .. 3, 3)
  return m
end

Test_ = {}

function Test_.test_reduce_from_growing()
  temper.test("reduce from growing", function(test)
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
    local v = temper.listed_reducefrom(g, 0, fn)
    temper.test_assert(test, v == 12, function() return "saw " .. v end)
  end)
end

function Test_.test_map_shrinking()
  temper.test("map shrinking", function(test)
    local w = words()
    ---@param s string
    ---@return string
    local function fn(s)
      if temper.listbuilder_length(w) > 1 then
        temper.listbuilder_removelast(w)
      end
      return s
    end
    local v = temper.list_length(temper.listed_map(w, fn))
    temper.test_assert(test, v == 3, function() return "saw " .. v end)
  end)
end

function Test_.test_reduce_shrinking()
  temper.test("reduce shrinking", function(test)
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
    local v = all2 == "" and 0 or 1
    temper.test_assert(test, v == 1, function() return "saw " .. v end)
  end)
end

function Test_.test_filter_growing()
  temper.test("filter growing", function(test)
    local g = temper.list_tolistbuilder({ 1, 2 })
    ---@param n integer
    ---@return boolean
    local function fn(n)
      if temper.listbuilder_length(g) < 4 then
        temper.listbuilder_add(g, 9)
      end
      return true
    end
    local v = temper.list_length(temper.listed_filter(g, fn))
    temper.test_assert(test, v == 2, function() return "saw " .. v end)
  end)
end

function Test_.test_join_growing()
  temper.test("join growing", function(test)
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
    local v = joined == "" and 0 or 1
    temper.test_assert(test, v == 1, function() return "saw " .. v end)
  end)
end

function Test_.test_for_each_removing()
  temper.test("for each removing", function(test)
    local m = letters()
    local v = 0
    ---@param k string
    ---@param n integer
    local function fn(k, n)
      if temper.mapped_has(m, "c3") then
        temper.mapbuilder_remove(m, "c3")
      end
      v = temper.int32_add(v, n)
    end
    temper.mapped_foreach(m, fn)
    temper.test_assert(test, v == 6, function() return "saw " .. v end)
  end)
end

function Test_.test_for_each_adding()
  temper.test("for each adding", function(test)
    local m = letters()
    local v = 0
    ---@param k string
    ---@param n integer
    local function fn(k, n)
      v = temper.int32_add(v, 1)
      if temper.mapped_length(m) < 30 then
        temper.mapbuilder_set(m, "k" .. temper.mapped_length(m), 1)
      end
    end
    temper.mapped_foreach(m, fn)
    temper.test_assert(test, v == 3, function() return "saw " .. v end)
  end)
end

function Test_.test_to_list_with_removing()
  temper.test("to list with removing", function(test)
    local m = letters()
    ---@param k string
    ---@param n integer
    ---@return integer
    local function fn(k, n)
      if temper.mapped_has(m, "c3") then
        temper.mapbuilder_remove(m, "c3")
      end
      return n
    end
    local v = temper.list_length(temper.mapped_tolistwith(m, fn))
    temper.test_assert(test, v == 3, function() return "saw " .. v end)
  end)
end

luaunit.LuaUnit.run("--pattern", "^Test_%.", ...)
