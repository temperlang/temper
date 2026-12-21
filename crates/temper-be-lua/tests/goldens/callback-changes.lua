local temper = require("temper-core")
local Regex = require("std/regex").Regex
local RegexNode = require("std/regex").RegexNode
local CodePoints = require("std/regex").CodePoints
local Match = require("std/regex").Match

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
---@type string[]
local x
---@type string[]
local y
---@type string[]
local z
---@type string[]
local jw
---@type integer[]
local nest
---@type temper.Generator
local current
---@type string
local spoken
---@type string[]
local spokenList
---@type callback-changes.Wrapped
local wrapped
---@type callback-changes.Wrapped
local held
---@type callback-changes.Outer
local holding
---@type callback-changes.Hook
local hook
---@type string
local hooked
---@type callback-changes.Holder
local holder
---@type string
local pressed
---@type callback-changes.Wrapped
local wrappedToo
---@type table<string, string>
local mapped
---@type string
local told
---@type string
local toldStatic
---@type callback-changes.Outer
local chained
---@type integer
local count
---@type string
local listed
---@type string
local replaced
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

---@param n integer
---@return string[]
local function words(n)
  local w = temper.listbuilder_constructor()
  do
    local i = 0
    while i < n do
      temper.listbuilder_add(w, "w" .. i)
      i = temper.int32_add(i, 1)
    end
  end
  return w
end

---@param ls string[]
---@return string
local function showWords(ls)
  return temper.listed_join(ls, ",", function(s) return s end)
end

---@generic L: integer[]
---@param ls L
---@return integer
local function total(ls)
  return temper.listed_reducefrom(ls, 0, function(sum, n) return temper.int32_add(sum, n) end)
end

---@generic M: table<string, integer>
---@param m M
---@return integer
local function totalValues(m)
  return temper.listed_reducefrom(temper.mapped_tolist(m), 0, function(sum, e) return temper.int32_add(sum, e.value) end)
end

---@generic T
---@param make fun(): temper.Generator
---@return temper.Generator
local function generated(make)
  return make()
end

---@return temper.Generator
local function fresh()
  local function fn()
    do
      local i = 0
      while i < 1 do
        temper.yield(showWords(words(1)))
        i = temper.int32_add(i, 1)
      end
    end
  end
  return generated(temper.adapt_generator_fn(fn))
end

---@param g temper.Generator
---@return string
local function stepped(g)
  local got = temper.listbuilder_constructor()
  local r = { temper.generator_next(g) }
  if r[1] ~= nil then
    temper.listbuilder_add(got, (r --[[@as table]])[2])
  end
  if temper.listed_isempty(got) then
    return "done"
  else
    return temper.listed_get(got, 0)
  end
end

---@alias callback-changes.Hook fun()

---@param s string
---@param cb callback-changes.Hook
---@return string
local function keptText(s, cb)
  cb()
  return s
end

---@param ls string[]
---@param cb callback-changes.Hook
---@return integer
local function keptLength(ls, cb)
  cb()
  return temper.listed_length(ls)
end

---@class callback-changes.Wrapped
---@field s string
---@field read fun(self: callback-changes.Wrapped, cb: callback-changes.Hook): string

---@class callback-changes.Wrapped.type: temper.Type
---@operator call: callback-changes.Wrapped
local Wrapped = temper.type("callback-changes.Wrapped")

---@param this callback-changes.Wrapped
---@param s string
function Wrapped.constructor(this, s)
  this.s = s
end

---@param this callback-changes.Wrapped
---@param cb callback-changes.Hook
---@return string
function Wrapped.methods.read(this, cb)
  cb()
  return this.s
end

---@param w callback-changes.Wrapped
---@param cb callback-changes.Hook
---@return string
local function keptWrapped(w, cb)
  cb()
  return w.s
end

---@param m table<string, string>
---@param cb callback-changes.Hook
---@return string
local function keptMapped(m, cb)
  cb()
  return temper.mapped_getor(m, "a", "none")
end

---@param n integer
---@param cb callback-changes.Hook
---@return integer
local function keptCount(n, cb)
  cb()
  return n
end

---@class callback-changes.Keeps
---@field keep fun(self: callback-changes.Keeps, s: string, cb: callback-changes.Hook): string

---@class callback-changes.Keeps.type: temper.Type
local Keeps = temper.type("callback-changes.Keeps")

---@class callback-changes.Keeper: callback-changes.Keeps
---@field keep fun(self: callback-changes.Keeper, s: string, cb: callback-changes.Hook): string

---@class callback-changes.Keeper.type: temper.Type
---@operator call: callback-changes.Keeper
local Keeper = temper.type("callback-changes.Keeper", Keeps)

---@param this callback-changes.Keeper
function Keeper.constructor(this)
end

---@param this callback-changes.Keeper
---@param s string
---@param cb callback-changes.Hook
---@return string
function Keeper.methods.keep(this, s, cb)
  cb()
  return s
end

---@param s string
---@param cb callback-changes.Hook
---@return string
function Keeper.kept(s, cb)
  cb()
  return s
end

---@class callback-changes.Kept
---@field s string

---@class callback-changes.Kept.type: temper.Type
---@operator call: callback-changes.Kept
local Kept = temper.type("callback-changes.Kept")

---@param this callback-changes.Kept
---@param s string
---@param cb callback-changes.Hook
function Kept.constructor(this, s, cb)
  cb()
  this.s = s
end

---@class callback-changes.Outer
---@field inner callback-changes.Wrapped

---@class callback-changes.Outer.type: temper.Type
---@operator call: callback-changes.Outer
local Outer = temper.type("callback-changes.Outer")

---@param this callback-changes.Outer
---@param inner callback-changes.Wrapped
function Outer.constructor(this, inner)
  this.inner = inner
end

---@return string
local function fromLocal()
  local mine = showWords(words(2))
  local function fn()
    mine = "p"
  end
  local a = keptText(mine, fn)
  local function fn2()
    mine = "q"
  end
  local b = Keeper():keep(mine, fn2)
  local function fn3()
    mine = "r"
  end
  local c = Kept(mine, fn3)
  return a .. " " .. b .. " " .. c.s .. " " .. mine
end

---@return string
local function fromLocalReceiver()
  local w = Wrapped(showWords(words(2)))
  local function fn()
    w = Wrapped("y")
  end
  return w:read(fn)
end

---@param s string
---@return callback-changes.Hook
local function hookOf(s)
  local function fn()
    local function fn2()
    end
    hook = fn2
    hooked = s
  end
  return fn
end

---@class callback-changes.Holder
---@field onPress callback-changes.Hook
---@field press fun(self: callback-changes.Holder)

---@class callback-changes.Holder.type: temper.Type
---@operator call: callback-changes.Holder
local Holder = temper.type("callback-changes.Holder")

---@param this callback-changes.Holder
---@param onPress callback-changes.Hook
function Holder.constructor(this, onPress)
  this.onPress = onPress
end

---@param this callback-changes.Holder
function Holder.methods.press(this)
  this.onPress()
end

---@param s string
---@return callback-changes.Hook
local function pressOf(s)
  local function fn()
    local function fn2()
    end
    holder.onPress = fn2
    pressed = s
  end
  return fn
end

---@return string
local function fromNested()
  local mine = showWords(words(2))
  ---@return string
  local function outer()
    local function fn2()
      mine = "z"
    end
    return keptText(mine, fn2)
  end
  return outer()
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
w = words(3)

---@param s string
---@return string
local function fn4(s)
  if temper.listbuilder_length(w) > 1 then
    temper.listbuilder_removelast(w)
  end
  return s
end

local shrunk = temper.listed_map(w, fn4)
temper.log("map shrinking " .. showWords(shrunk))
v = words(3)

---@param acc string
---@param s string
---@return string
local function fn5(acc, s)
  if temper.listbuilder_length(v) > 1 then
    temper.listbuilder_removelast(v)
  end
  return acc .. s
end

local all = temper.listed_reduce(v, fn5)
temper.log("reduce shrinking " .. all)
h = temper.list_tolistbuilder({ 1, 2 })

---@param n integer
---@return boolean
local function fn6(n)
  if temper.listbuilder_length(h) < 4 then
    temper.listbuilder_add(h, 9)
  end
  return true
end

local filtered = temper.listed_filter(h, fn6)
temper.log("filter growing " .. show(filtered))
j = temper.list_tolistbuilder({ 1, 2 })

---@param n integer
---@return string
local function fn7(n)
  if temper.listbuilder_length(j) < 4 then
    temper.listbuilder_add(j, 9)
  end
  return tostring(n)
end

local joined = temper.listed_join(j, ",", fn7)
temper.log("join growing " .. joined)
k = temper.list_tolistbuilder({ 1, 2, 3 })

---@param n integer
---@return integer
local function fn8(n)
  if n == 1 then
    temper.listbuilder_set(k, 1, 7)
  end
  return n
end

local seen = temper.listed_map(k, fn8)
temper.log("map setting " .. show(seen))
r = temper.list_tolistbuilder({ 1, 2, 3, 4 })

---@param sum integer
---@param n integer
---@return integer
local function fn9(sum, n)
  temper.listbuilder_removelast(r)
  return temper.int32_add(temper.int32_mul(sum, 10), n)
end

local fromIndex = temper.listed_reducefromindex(r, 0, 1, fn9)
temper.log("reduceFromIndex shrinking " .. fromIndex)
x = words(4)

---@param s string
---@return string
local function fn10(s)
  if s == "w1" then
    temper.listbuilder_splice(x, 0, 1)
  end
  return s
end

local skipping = temper.listed_map(x, fn10)
temper.log("map removing before " .. showWords(skipping) .. " " .. showWords(x))
y = words(3)

---@param s string
---@return string
local function fn11(s)
  temper.listbuilder_clear(y)
  return s
end

local cleared = temper.listed_map(y, fn11)
temper.log("map clearing " .. showWords(cleared) .. " " .. temper.listbuilder_length(y))
z = words(3)

---@param s string
---@return boolean
local function fn12(s)
  if temper.listbuilder_length(z) > 1 then
    temper.listbuilder_removelast(z)
  end
  return true
end

local fewer = temper.listed_filter(z, fn12)
temper.log("filter shrinking " .. showWords(fewer))
jw = words(2)

---@param s string
---@return string
local function fn13(s)
  if temper.listbuilder_length(jw) < 4 then
    temper.listbuilder_add(jw, "x" .. temper.listbuilder_length(jw))
  end
  return s
end

local joinedWords = temper.listed_join(jw, ",", fn13)
temper.log("join growing words " .. joinedWords)
nest = temper.list_tolistbuilder({ 1, 2 })

---@param n integer
---@return string
local function fn14(n)
  ---@param m integer
  ---@return string
  local function fn15(m)
    if temper.listbuilder_length(nest) < 5 then
      temper.listbuilder_add(nest, temper.int32_mul(m, 10))
    end
    return tostring(m)
  end
  return temper.listed_join(nest, "", fn15)
end

local outer = temper.listed_map(nest, fn14)
temper.log("nested " .. showWords(outer) .. " " .. show(nest))
local counts = temper.map_constructor({ temper.pair_constructor("a", 1), temper.pair_constructor("b", 2) })
temper.log("type parameters " .. total({ 1, 2, 3 }) .. " " .. totalValues(counts))
current = fresh()

local function fn15()
  do
    local i = 0
    while i < 2 do
      if i == 1 then
        current = fresh()
      else
        temper.yield("first")
      end
      i = temper.int32_add(i, 1)
    end
  end
end

current = generated(temper.adapt_generator_fn(fn15))
local firstStep = stepped(current)
local lastStep = stepped(current)
temper.log("generator reassigning " .. firstStep .. " " .. lastStep .. " " .. stepped(current))
spoken = showWords(words(3))
spokenList = temper.listbuilder_tolist(words(3))
wrapped = Wrapped(showWords(words(2)))

local function fn16()
  spoken = "x"
end

local fromModule = keptText(spoken, fn16)

local function fn17()
  spokenList = {}
end

local fromModuleList = keptLength(spokenList, fn17)

local function fn18()
  wrapped = Wrapped("y")
end

local fromField = keptText(wrapped.s, fn18)
temper.log("arguments " .. fromModule .. " " .. fromModuleList .. " " .. fromField .. " " .. fromLocal() .. " " .. spoken)
held = Wrapped(showWords(words(2)))
holding = Outer(Wrapped(showWords(words(2))))

local function fn19()
  held = Wrapped("y")
end

local fromReceiver = held:read(fn19)

local function fn20()
  holding = Outer(Wrapped("y"))
end

local fromInner = holding.inner:read(fn20)

local function fn21()
end

hook = fn21
hooked = "none"
hook = hookOf(showWords(words(2)))
hook()

local function fn22()
end

holder = Holder(fn22)
pressed = "none"
holder.onPress = pressOf(showWords(words(2)))
holder:press()
temper.log("receivers " .. fromReceiver .. " " .. fromInner .. " " .. fromLocalReceiver() .. " " .. hooked .. " " .. pressed)
wrappedToo = Wrapped(showWords(words(2)))
mapped = temper.map_constructor({ temper.pair_constructor("a", showWords(words(2))) })
told = showWords(words(2))
toldStatic = showWords(words(2))
chained = Outer(Wrapped(showWords(words(2))))
count = 1
local keeps = Keeper()

local function fn23()
  wrappedToo = Wrapped("y")
end

local fromObject = keptWrapped(wrappedToo, fn23)

local function fn24()
  mapped = temper.map_constructor({})
end

local fromMap = keptMapped(mapped, fn24)

local function fn25()
  told = "z"
end

local fromInterface = keeps:keep(told, fn25)

local function fn26()
  toldStatic = "z"
end

local fromStatic = Keeper.kept(toldStatic, fn26)

local function fn27()
  chained = Outer(Wrapped("y"))
end

local fromChain = keptText(chained.inner.s, fn27)

local function fn28()
  local g = showWords(words(2))
  local function fn29()
    g = "z"
  end
  local got = keptText(g, fn29)
  do
    local i = 0
    while i < 1 do
      temper.yield(got)
      i = temper.int32_add(i, 1)
    end
  end
end

local fromGenerator = stepped(generated(temper.adapt_generator_fn(fn28)))

local function fn29()
  count = 2
end

local fromCount = keptCount(count, fn29)
local going = true
listed = showWords(words(2))
replaced = showWords(words(2))
local letterW = CodePoints("w"):compiled()

local function fn30()
  listed = "z"
end

local fromListItem = going and keptLength({ listed }, fn30) == 1

---@param m std.regex.Match
---@return string
local function fn31(m)
  replaced = "z"
  return "W"
end

local fromRegex = going and letterW:replace(replaced, fn31) or "none"
temper.log("more arguments " .. fromObject .. " " .. fromMap .. " " .. fromInterface .. " " .. fromStatic .. " " .. fromChain .. " " .. fromGenerator .. " " .. fromNested() .. " " .. fromCount .. " " .. tostring(fromListItem) .. " " .. fromRegex)
t = temper.list_tolistbuilder({ 3, 1, 2 })

---@param a integer
---@param z integer
---@return integer
local function fn32(a, z)
  temper.listbuilder_set(t, 0, 99)
  return temper.int32_sub(a, z)
end

temper.listbuilder_sort(t, fn32)
u = temper.list_tolistbuilder({ 3, 1, 2 })

---@param a integer
---@param z integer
---@return integer
local function fn33(a, z)
  local last = temper.listbuilder_removelast(u)
  temper.listbuilder_add(u, temper.int32_add(last, 10))
  return temper.int32_sub(a, z)
end

temper.listbuilder_sort(u, fn33)
temper.log("same length " .. show(t) .. " " .. show(u))
s = temper.list_tolistbuilder({ 3, 1, 2 })

---@param a integer
---@param z integer
---@return integer
local function fn34(a, z)
  if temper.listbuilder_length(s) < 40 then
    temper.listbuilder_add(s, 0)
  end
  return temper.int32_sub(a, z)
end

temper.listbuilder_sort(s, fn34)
temper.log("sorted " .. temper.listbuilder_length(s))

return {}
