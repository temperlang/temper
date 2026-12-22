-- Host code using the generated `errors-interop` library's declared
-- errors the standard way, for `functional.rs`'s `runs`: `pcall`
-- catches them, `temper.instance_of` tells them apart by their own
-- types, the library's root, and a sealed interface's, `tostring` and
-- `message` give their messages, and `cause` the error being handled
-- where one was thrown; a panic, a string, is none of them. It prints a
-- line per check, which the test compares with what it expects. LuaLS
-- checks it with the generated code.

local temper = require("temper-core")
-- Its top-level code logs.
local lf = require("errors-interop")

---What calling `f` with `arg` raised.
---@param f fun(arg: any): any
---@param arg any
---@return any
local function raised(f, arg)
  local ok, err = pcall(f, arg)
  assert(not ok)
  return err
end

local missing = raised(lf.lookup, "z")
assert(temper.instance_of(missing, lf.NotFound))
---@cast missing errors-interop.NotFound
print("NotFound " .. missing.key .. ": " .. missing.message)

local failure = raised(lf.lookup, "y")
assert(temper.instance_of(failure, lf.ErrorsInteropError))
print(
  "base " .. tostring(temper.instance_of(failure, lf.NotFound))
    .. ", sign " .. tostring(temper.instance_of(failure, lf.SignError))
    .. ", " .. tostring(failure)
)

for _, text in ipairs({ "x", "" }) do
  local e = raised(lf.sign, text)
  assert(temper.instance_of(e, lf.SignError))
  if temper.instance_of(e, lf.BadSign) then
    ---@cast e errors-interop.BadSign
    print("sign BadSign: " .. tostring(e))
    assert(e.text == "x")
    -- `tostring(e)` is the message; its own `toString()` is a method.
    print("BadSign message " .. e.message .. ", toString " .. e:toString())
  else
    ---@cast e errors-interop.EmptyText
    print("sign EmptyText: " .. tostring(e))
    print("EmptyText message " .. e.message .. ", toString " .. e:toString())
  end
end

local lookupFailed = raised(lf.setting, "port")
assert(temper.instance_of(lookupFailed, lf.LookupFailed))
---@cast lookupFailed errors-interop.LookupFailed
local cause = lookupFailed.cause
assert(temper.instance_of(cause, lf.NotFound))
---@cast cause errors-interop.NotFound
print(
  "LookupFailed " .. lookupFailed.name .. " " .. tostring(lookupFailed)
    .. ", caused by " .. cause.message
)
assert(cause.cause == nil)

local before = raised(lf.madeBefore, "early")
---@cast before errors-interop.LookupFailed
assert(before.cause == nil)
print("made before " .. before.message)

local again = raised(lf.thrownAgain, "first")
---@cast again errors-interop.LookupFailed
local first = again.cause
assert(temper.instance_of(first, lf.NotFound))
---@cast first errors-interop.NotFound
print("thrown again " .. again.message .. ", caused by " .. first.message)

-- Host code makes and raises errors too, as generated code does.
local made = raised(error, lf.NotFound("host"))
---@cast made errors-interop.NotFound
print("made by host " .. tostring(made) .. " " .. tostring(made.cause))

local panic = raised(lf.risky, 2)
print("panic passes, " .. tostring(temper.instance_of(panic, lf.ErrorsInteropError)) .. ", " .. type(panic))

-- A type of host code's own under a sealed one, which Temper's exhaustive
-- `when` over it doesn't know, panics there.
---@class host.Rogue: errors-interop.SignError
---@class host.Rogue.type: temper.Type
---@operator call: host.Rogue
local Rogue = temper.type("host.Rogue", lf.SignError)

---@param this host.Rogue
---@return string
function Rogue.get.message(this)
  return "rogue"
end

print("known subtype " .. lf.signName(lf.BadSign("?")))
local unknown = raised(lf.signName, Rogue())
-- Its message, after the place `error` puts first.
local said = tostring(unknown):gsub("^.*: ", "")
print("unknown subtype panics, " .. type(unknown) .. ", " .. said)
