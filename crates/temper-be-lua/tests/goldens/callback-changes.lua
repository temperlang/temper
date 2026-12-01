local temper = require("temper-core")

---@type integer[]
local f
---@type integer
local peeks
---@type integer[]
local g
---@type string[]
local w
---@type string[]
local v
---@type integer[]
local h
---@type integer[]
local j
---@type integer[]
local k
---@type integer[]
local r
---@type integer[]
local t
---@type integer[]
local u
---@type integer[]
local s

---@param ls integer[]
---@return string
local function show(ls)
  return temper.listed_join(ls, ",", function(n) return tostring(n) end)
end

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

local b = temper.list_tolistbuilder({ 1, 2 })
temper.listbuilder_addall(b, b)
local c = temper.list_tolistbuilder({ 1, 2 })
temper.listbuilder_addall(c, c, 1)
local d = temper.list_tolistbuilder({ 1, 2, 3 })
local removed = temper.listbuilder_splice(d, 1, 1, d)
temper.log("self " .. show(b) .. " " .. show(c) .. " " .. show(d) .. " " .. show(removed))
local e = temper.list_tolistbuilder({ 1, 2 })
local kept = temper.listed_filter(e, function(n) return n > 0 end)
temper.listbuilder_add(e, 3)
temper.log("filter " .. show(kept) .. " " .. show(e))
f = temper.list_tolistbuilder({ 3, 1, 2 })
peeks = 0

---@param a integer
---@param z integer
---@return integer
local function fn2(a, z)
  peeks = temper.int32_add(peeks, temper.listbuilder_length(f))
  return temper.int32_sub(a, z)
end

temper.listbuilder_sort(f, fn2)
temper.log("peeking " .. show(f))
g = temper.list_tolistbuilder({ 1, 2 })

---@param sum integer
---@param n integer
---@return integer
local function fn3(sum, n)
  if temper.listbuilder_length(g) < 4 then
    temper.listbuilder_add(g, 9)
  end
  return temper.int32_add(temper.int32_mul(sum, 10), n)
end

local grown = temper.listed_reducefrom(g, 0, fn3)
temper.log("reduceFrom growing " .. grown)
w = words()

---@param s string
---@return string
local function fn4(s)
  if temper.listbuilder_length(w) > 1 then
    temper.listbuilder_removelast(w)
  end
  return s
end

local shrunk = temper.listed_map(w, fn4)
temper.log("map shrinking " .. temper.listed_join(shrunk, ",", function(s) return s end))
v = words()

---@param acc string
---@param s string
---@return string
local function fn6(acc, s)
  if temper.listbuilder_length(v) > 1 then
    temper.listbuilder_removelast(v)
  end
  return acc .. s
end

local all = temper.listed_reduce(v, fn6)
temper.log("reduce shrinking " .. all)
h = temper.list_tolistbuilder({ 1, 2 })

---@param n integer
---@return boolean
local function fn7(n)
  if temper.listbuilder_length(h) < 4 then
    temper.listbuilder_add(h, 9)
  end
  return true
end

local filtered = temper.listed_filter(h, fn7)
temper.log("filter growing " .. show(filtered))
j = temper.list_tolistbuilder({ 1, 2 })

---@param n integer
---@return string
local function fn8(n)
  if temper.listbuilder_length(j) < 4 then
    temper.listbuilder_add(j, 9)
  end
  return tostring(n)
end

local joined = temper.listed_join(j, ",", fn8)
temper.log("join growing " .. joined)
k = temper.list_tolistbuilder({ 1, 2, 3 })

---@param n integer
---@return integer
local function fn9(n)
  if n == 1 then
    temper.listbuilder_set(k, 1, 7)
  end
  return n
end

local seen = temper.listed_map(k, fn9)
temper.log("map setting " .. show(seen))
r = temper.list_tolistbuilder({ 1, 2, 3, 4 })

---@param sum integer
---@param n integer
---@return integer
local function fn10(sum, n)
  temper.listbuilder_removelast(r)
  return temper.int32_add(temper.int32_mul(sum, 10), n)
end

local fromIndex = temper.listed_reducefromindex(r, 0, 1, fn10)
temper.log("reduceFromIndex shrinking " .. fromIndex)
t = temper.list_tolistbuilder({ 3, 1, 2 })

---@param a integer
---@param z integer
---@return integer
local function fn11(a, z)
  temper.listbuilder_set(t, 0, 99)
  return temper.int32_sub(a, z)
end

temper.listbuilder_sort(t, fn11)
u = temper.list_tolistbuilder({ 3, 1, 2 })

---@param a integer
---@param z integer
---@return integer
local function fn12(a, z)
  local last = temper.listbuilder_removelast(u)
  temper.listbuilder_add(u, temper.int32_add(last, 10))
  return temper.int32_sub(a, z)
end

temper.listbuilder_sort(u, fn12)
temper.log("same length " .. show(t) .. " " .. show(u))
s = temper.list_tolistbuilder({ 3, 1, 2 })

---@param a integer
---@param z integer
---@return integer
local function fn13(a, z)
  if temper.listbuilder_length(s) < 40 then
    temper.listbuilder_add(s, 0)
  end
  return temper.int32_sub(a, z)
end

temper.listbuilder_sort(s, fn13)
temper.log("sorted " .. temper.listbuilder_length(s))

return {}
