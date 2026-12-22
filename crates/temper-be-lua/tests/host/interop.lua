-- Host code using the generated `async-turns` library the standard way,
-- for `functional.rs`'s `runs`: it prints a line per check, which the
-- test compares with what it expects; it uses `nullable-generics` too.
-- LuaLS checks it with the generated
-- code. Lua has no standard promise, so host code awaits in a block of
-- its own, as generated code does, and can't block, so there's no
-- blocking check.

local temper = require("temper-core")
-- Its top-level code logs, and runs its `async` blocks.
local turns = require("async-turns")

-- A block of the host's own awaits a generated promise.
temper.async(temper.adapt_generator_fn(function()
  print("await " .. turns.later(1):await())
end))

-- Awaiting outside any block fails clearly.
local ok, err = pcall(function()
  return turns.later(2):await()
end)
print("settled outside " .. tostring(ok))
local pending = temper.promisebuilder_promise(temper.promisebuilder_constructor())
ok, err = pcall(function()
  return pending:await()
end)
print("outside a block: " .. tostring(not ok and tostring(err):find("await outside an async block") ~= nil))

-- `for … in` steps a generator. Its callback's type, a library's fun
-- interface, is a LuaCATS alias of its name, which LuaLS checks.
local seen = {}
---@type async-turns.Tick
local each = function(i)
  seen[#seen + 1] = i
end
for _ in turns.ticks(3, each) do
end
print("for in " .. table.concat(seen, ","))

-- A core role name is a plain `fun`, which a Lua function fits.
local passed = turns.passing({ 1, 2, 3 }, function(i)
  return i > 1
end)
print("passing " .. table.concat(passed, ","))

-- An `orelse` around a callback that may bubble also catches what the
-- host's function raises, as its own failure (RFC 667's F10
-- `host-function-types`).
print("guarded " .. turns.guarded(function(n)
  return n * 3
end, 2) .. " " .. turns.guarded(function(n)
  error("host")
end, 2))

-- A generator stepped again after a failed step is done.
local g = turns.ticks(3, function(i)
  if i == 1 then
    error("boom")
  end
end)
g()
ok = pcall(g)
print("failed step " .. tostring(not ok))
print("then done " .. tostring(g() == nil))

-- `for … in` takes a lazy generator's values, and stops early.
local fib = {}
for _, n in turns.fibonacci() do
  if #fib == 8 then
    break
  end
  fib[#fib + 1] = n
end
print("fibonacci " .. table.concat(fib, ","))
local steps = {}
for _, n in turns.collatz(7) do
  steps[#steps + 1] = n
end
print("collatz " .. table.concat(steps, ","))

-- `nullable-generics`, as every backend's host test uses it
-- (`host_nullables_expected` in the testkit): a null is `temper.null`,
-- and a function a Lua function, a `@fun` interface's a LuaCATS alias.
-- Its top-level code logs.
local ng = require("nullable-generics")

---@param ls any[]
---@return string
local function shown(ls)
  local out = {}
  for i = 0, temper.list_length(ls) - 1 do
    local x = temper.list_get(ls, i)
    out[#out + 1] = temper.is_null(x) and "null" or tostring(x)
  end
  return table.concat(out, ",")
end

-- A host's lists with nulls, and a list of them read back.
local ints = { temper.null, 2 }
print("lists " .. ng.pick(1, ints) .. " " .. ng.pick("b", { "a", temper.null }) .. " "
  .. temper.list_length(ng.compact(ints)) .. " " .. shown(ng.Box(4):all()) .. " "
  .. shown(ng.Box("s"):all()))

-- A host's builder, which `fill` adds a null to.
local built = temper.listbuilder_constructor()
temper.listbuilder_add(built, 1)
ng.fill(built)
print("builder " .. shown(built))

-- A host's map with a null, and a pair's read back.
local counts = temper.map_constructor({ temper.pair_constructor("a", temper.null), temper.pair_constructor("b", 3) })
local pair = ng.pairUp(1, "x")
print("maps " .. ng.total(counts) .. " " .. pair.key .. " " .. tostring(pair.value))

-- A generic function type's `T?` is a value or `temper.null`, given and
-- got.
---@param i integer
---@return integer|temper.Null
local function doubleSmall(i)
  if i > 2 then
    return temper.null
  end
  return i * 2
end
print("generic " .. ng.tryMap(3, doubleSmall) .. " " .. ng.tryMap(2, doubleSmall) .. " "
  .. tostring(ng.maker(7, true)(1)) .. " " .. shown({ ng.maker(7, false)(1) }))

-- A `@fun` interface's own `Int?` is the same, as a core role's is.
---@type nullable-generics.IntMaybe
local halve = function(i)
  if i % 2 == 0 then
    return math.floor(i / 2)
  end
  return temper.null
end
print("callbacks " .. ng.applyOr(4, halve) .. " " .. ng.applyOr(3, halve) .. " " .. ng.mapIntOr(6, halve) .. " "
  .. ng.mapIntOr(5, halve))

-- A nullable function value is a function or `temper.null`.
local made = ng.makeMaybe(1)
local six = temper.is_null(made) and "none" or tostring((made --[[@as nullable-generics.IntMaybe]])(6))
print("nullable functions " .. ng.callOr(temper.null, 8) .. " " .. ng.callOr(halve, 8) .. " "
  .. ng.callOr(halve, 5) .. " " .. six .. " " .. tostring(temper.is_null(ng.makeMaybe(0))))

-- Lists of callbacks, a `@fun` interface's own and a generic one's.
---@type nullable-generics.Mixed<string>[]
local mixers = {
  function(s)
    if temper.is_null(s) then
      return temper.null
    end
    return 1
  end,
}
print("callback lists " .. ng.applyAll(4, { halve, function(i) return temper.null end }) .. " "
  .. ng.applyMixed("a", mixers) .. " " .. ng.applyMixed(temper.null, mixers))

-- A host's implementation of an interface with a `T?` in a type
-- argument, a type of its own, as generated classes are.
---@class HostPile: nullable-generics.Pile
---@class HostPile.type: temper.Type
---@operator call: HostPile
local HostPile = temper.type("HostPile", ng.Pile)
---@param this HostPile
---@return (integer|temper.Null)[]
function HostPile.methods.all(this)
  return { 1, temper.null }
end
print("pile " .. ng.present(HostPile()))

-- A nullable formal's values are a value or `temper.null`, never a
-- nested option.
local either = ng.eitherOr(temper.null, "b")
local cell = ng.Cell(temper.null)
local wasHeld = cell.held
cell.held = "c"
print("nullable formals " .. tostring(either) .. " " .. tostring(ng.eitherOr("a", "b")) .. " "
  .. shown({ ng.eitherOr(temper.null, temper.null), wasHeld }) .. " " .. tostring(cell.held))

-- A host's list may hold `temper.null` where Temper says `Int`, so checks
-- of its items stay.
---@type any
local holey = { temper.null, 2 }
print("checks " .. tostring(ng.firstIsNull(holey)) .. " " .. tostring(ng.anyNull(holey)))

-- Generated code reads `nil` as null too, as no function and as a
-- callback's result, though its annotations name only `temper.null`.
---@diagnostic disable-next-line: param-type-mismatch, return-type-mismatch
print("nil " .. ng.callOr(nil, 8) .. " " .. ng.applyOr(3, function(i) return nil end))
