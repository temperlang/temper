local temper = require("temper-core")

---@type integer[]
local f
---@type integer
local peeks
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
t = temper.list_tolistbuilder({ 3, 1, 2 })

---@param a integer
---@param z integer
---@return integer
local function fn3(a, z)
  temper.listbuilder_set(t, 0, 99)
  return temper.int32_sub(a, z)
end

temper.listbuilder_sort(t, fn3)
u = temper.list_tolistbuilder({ 3, 1, 2 })

---@param a integer
---@param z integer
---@return integer
local function fn4(a, z)
  local last = temper.listbuilder_removelast(u)
  temper.listbuilder_add(u, temper.int32_add(last, 10))
  return temper.int32_sub(a, z)
end

temper.listbuilder_sort(u, fn4)
temper.log("same length " .. show(t) .. " " .. show(u))
s = temper.list_tolistbuilder({ 3, 1, 2 })

---@param a integer
---@param z integer
---@return integer
local function fn5(a, z)
  if temper.listbuilder_length(s) < 40 then
    temper.listbuilder_add(s, 0)
  end
  return temper.int32_sub(a, z)
end

temper.listbuilder_sort(s, fn5)
temper.log("sorted " .. temper.listbuilder_length(s))

return {}
