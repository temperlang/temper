local temper = require("temper-core")

---@type fun(arg0: integer): integer
local ofInt

---@generic T
---@param x T
---@return T
local function identity(x)
  return x
end

---@generic T
---@param x T|temper.Null
---@return boolean
local function isPresent(x)
  return not temper.is_null(x)
end

---@generic A
---@generic B
---@param a A
---@param b B
---@return { key: A, value: B }
local function pairOf(a, b)
  return temper.pair_constructor(a, b)
end

---@generic T
---@param x T
---@return T[]
local function single(x)
  return { x }
end

---@generic T
---@return T[]
local function nothing()
  return {}
end

---@alias generic-references.Same<T> fun(x: T): T

---@alias generic-references.IntOp fun(x: integer): integer

---@class generic-references.Box
---@field value any
---@field pairWith fun(self: generic-references.Box, other: any): { key: any, value: any }
---@field mapped fun(self: generic-references.Box, f: fun(arg0: any): any): generic-references.Box
---@field selfMapper fun(self: generic-references.Box): fun(arg0: any): any
---@field pairer fun(self: generic-references.Box): fun(arg0: any): { key: any, value: any }

---@class generic-references.Box.type: temper.Type
---@operator call: generic-references.Box
local Box = temper.type("generic-references.Box")

---@param this generic-references.Box
---@param value any
function Box.constructor(this, value)
  this.value = value
end

---@param this generic-references.Box
---@param other any
---@return { key: any, value: any }
function Box.methods.pairWith(this, other)
  return temper.pair_constructor(this.value, other)
end

---@param this generic-references.Box
---@param f fun(arg0: any): any
---@return generic-references.Box
function Box.methods.mapped(this, f)
  return Box(f(this.value))
end

---@param this generic-references.Box
---@return fun(arg0: any): any
function Box.methods.selfMapper(this)
  return function(item) return identity(item) end
end

---@param this generic-references.Box
---@return fun(arg0: any): { key: any, value: any }
function Box.methods.pairer(this)
  return function(item) return this:pairWith(item) end
end

---@class generic-references.Boxes

---@class generic-references.Boxes.type: temper.Type
---@operator call: generic-references.Boxes
local Boxes = temper.type("generic-references.Boxes")

---@param this generic-references.Boxes
function Boxes.constructor(this)
end

---@generic U
---@param x U
---@return generic-references.Box
function Boxes.wrap(x)
  return Box(x)
end

---@class generic-references.Holder
---@field op generic-references.IntOp
---@field same generic-references.Same<string>

---@class generic-references.Holder.type: temper.Type
---@operator call: generic-references.Holder
local Holder = temper.type("generic-references.Holder")

---@param this generic-references.Holder
---@param op generic-references.IntOp
---@param same generic-references.Same<string>
function Holder.constructor(this, op, same)
  this.op = op
  this.same = same
end

---@class generic-references.Twin
---@field f fun(arg0: any): any

---@class generic-references.Twin.type: temper.Type
---@operator call: generic-references.Twin
local Twin = temper.type("generic-references.Twin")

---@param this generic-references.Twin
---@param f fun(arg0: any): any
function Twin.constructor(this, f)
  this.f = f
end

---@param f generic-references.IntOp
---@param x integer
---@return integer
local function apply(f, x)
  return f(x)
end

---@generic T
---@param f fun(arg0: T): T
---@param x T
---@return T
local function twice(f, x)
  return f(f(x))
end

---@generic T
---@return fun(arg0: T): T
local function sameOf()
  return function(item) return identity(item) end
end

---@generic T
---@param xs T[]
---@return T[]
local function keepAll(xs)
  ---@generic T
  ---@param item T
  ---@return T
  local function f(item)
    return identity(item)
  end
  return temper.listed_map(xs, f)
end

---@param f (fun(arg0: integer): integer)|temper.Null
---@param x integer
---@return integer
local function orLess(f, x)
  if not temper.is_null(f) then
    return (f --[[@as fun(arg0: integer): integer]])(x)
  else
    return -1
  end
end

---@param n integer
---@return integer
local function incr(n)
  return n + 1 > 2147483647 and n + 1 - 4294967296 or n + 1
end

---@param f fun(arg0: integer): integer
---@param x integer
---@return integer
local function lifted(f, x)
  return f(x)
end

---@generic T
---@param keep boolean
---@return (fun(arg0: T): T)|temper.Null
local function maybeOf(keep)
  if keep then
    return function(item) return identity(item) end
  else
    return temper.null
  end
end

---@generic T
---@return (fun(arg0: T): T)[]
local function allOf()
  return { function(item) return identity(item) end, function(item2) return identity(item2) end }
end

---@class generic-references.Pack
---@field fs (fun(arg0: any): any)[]
---@field last (fun(arg0: any): any)|temper.Null

---@class generic-references.Pack.type: temper.Type
---@operator call: generic-references.Pack
local Pack = temper.type("generic-references.Pack")

---@param this generic-references.Pack
---@param fs (fun(arg0: any): any)[]
---@param last (fun(arg0: any): any)|temper.Null
function Pack.constructor(this, fs, last)
  this.fs = fs
  this.last = last
end

---@class generic-references.Cell
---@field value any

---@class generic-references.Cell.type: temper.Type
---@operator call: generic-references.Cell
local Cell = temper.type("generic-references.Cell")

---@param this generic-references.Cell
---@param value any
function Cell.constructor(this, value)
  this.value = value
end

---@alias generic-references.IntLift fun(f: fun(arg0: integer): integer): integer

local function nestedRoles()
  local plus = incr
  local ops = { plus, ofInt, incr }
  local first = temper.list_get(ops, 0)
  local byName = temper.map_constructor({ temper.pair_constructor("plus", plus), temper.pair_constructor("same", ofInt) })
  local fallback = temper.mapped_getor(byName, "none", plus)
  local fromList = allOf()
  local maybeInt = maybeOf(true)
  local noneInt = maybeOf(false)
  local mine = plus
  local pack = Pack({ plus }, temper.null)
  pack.last = plus
  local held = Box(plus)
  local cell = Cell(ofInt)
  cell.value = plus
  ---@param f fun(arg0: integer): integer
  ---@return integer
  local function lift(f)
    return f(30)
  end
  ---@param f2 fun(arg0: integer): integer
  ---@return integer
  local function liftNamed(f2)
    return f2(31)
  end
  ---@return fun(arg0: integer): integer
  local function give()
    return plus
  end
  local ones = temper.listed_map(ops, function(f3) return f3(1) end)
  local total = 0
  do
    local length = temper.list_length(ops)
    local i = 0
    while i < length do
      local f4 = temper.list_get(ops, i)
      i = i + 1 > 2147483647 and i + 1 - 4294967296 or i + 1
      total = temper.int32_add(total, f4(2))
    end
  end
  temper.log("nested " .. temper.list_get(ops, 1)(20) .. " " .. first(21) .. " " .. lifted(temper.list_get(ops, 2), 22) .. " " .. temper.mapped_getor(byName, "plus", ofInt)(23) .. " " .. fallback(24) .. " " .. temper.list_get(fromList, 0)(25))
  temper.log("nested " .. orLess(maybeInt, 26) .. " " .. orLess(noneInt, 27) .. " " .. orLess(mine, 28) .. " " .. temper.list_get(pack.fs, 0)(29) .. " " .. orLess(pack.last, 30) .. " " .. held.value(33) .. " " .. lifted(held.value, 34))
  temper.log("nested " .. lift(plus) .. " " .. liftNamed(plus) .. " " .. give()(32) .. " " .. temper.listed_join(ones, ",", function(n) return tostring(n) end) .. " " .. total .. " " .. cell.value(35) .. " " .. temper.list_get(single(plus), 0)(40))
end

local m = function(item) return identity(item) end
local op = function(x) return identity(x) end
local present = function(item) return isPresent(item) end
local pairs2 = function(key, value) return pairOf(key, value) end
local one = function(item) return single(item) end
local none = function() return nothing() end
local explicit = function(item) return identity(item) end
local maybe = function(item) return identity(item) end
temper.log("lets " .. m("a") .. " " .. op(1) .. " " .. tostring(present(2)) .. " " .. pairs2("k", 3).key .. " " .. temper.list_get(one(4), 0) .. " " .. temper.list_length(none()) .. " " .. explicit(5) .. " " .. orLess(maybe, 6))
local holder = Holder(function(x) return identity(x) end, function(x) return identity(x) end)
local ops = { function(x) return identity(x) end, op }
temper.log("places " .. apply(function(x) return identity(x) end, 7) .. " " .. holder.op(8) .. " " .. holder.same("h") .. " " .. temper.list_get(ops, 0)(9) .. " " .. sameOf()(10) .. " " .. twice(function(item) return identity(item) end, 11))
ofInt = sameOf()
local boxed = Box(4):selfMapper()
local twin = Twin(ofInt)
local fromField = twin.f
temper.log("instantiated " .. ofInt(13) .. " " .. boxed(14) .. " " .. twin.f(15) .. " " .. fromField(16) .. " " .. twice(sameOf(), 17) .. " " .. temper.float64_tostring(Box(2.5):selfMapper()(1.5)))
local ns = { 1, 2, 3 }
local same = temper.listed_map(ns, function(item) return identity(item) end)
local kept = keepAll({ "x", "y" })
local wrapped = temper.listed_map(ns, function(item) return Boxes.wrap(item) end)
temper.log("generic calls " .. temper.listed_join(same, ",", function(n) return tostring(n) end) .. " " .. temper.listed_join(kept, ",", function(s) return s end) .. " " .. temper.list_get(wrapped, 2).value)
local s = function(x) return identity(x) end
local back = s
local direct = function(arg0) return identity(arg0) end
local inferred = function(arg0) return identity(arg0) end
temper.log("converted " .. back("b") .. " " .. direct(12) .. " " .. tostring(inferred(true)))
local wrap = function(item) return Boxes.wrap(item) end
local box = Box("v")
local receiver = box
local pairs_ = function(item) return receiver:pairWith(item) end
local pairer = box:pairer()
temper.log("methods " .. wrap(13).value .. " " .. Boxes.wrap(14).value .. " " .. pairs_(15).key .. pairs_(15).value .. " " .. box:pairWith(16).value .. " " .. box:mapped(function(item) return identity(item) end).value .. " " .. box:selfMapper()("w") .. " " .. tostring(pairer(true).value))
nestedRoles()

return {
  identity = identity,
  isPresent = isPresent,
  single = single,
  nothing = nothing,
}
