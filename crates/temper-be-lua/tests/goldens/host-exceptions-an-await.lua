local temper = require("temper-core")

local _connected = {}

do
  ---@param n integer
  ---@return integer
  function _connected.hostFails(n)
    error("host io failed", 0)
  end

  -- A promise broken as Temper breaks one, as Lua's promises keep no
  -- reason.
  ---@return temper.Promise
  function _connected.hostBroken()
    local broken = temper.promisebuilder_constructor()
    temper.promisebuilder_breakpromise(broken)
    return temper.promisebuilder_promise(broken)
  end
end

---@class host-exceptions-an-await.OopsError
---@field message string
---@field cause any

---@class host-exceptions-an-await.OopsError.type: temper.Type
local OopsError = temper.error_type("host-exceptions-an-await.OopsError")

---@class host-exceptions-an-await.Oops: host-exceptions-an-await.OopsError
---@field message string

---@class host-exceptions-an-await.Oops.type: temper.Type
---@operator call: host-exceptions-an-await.Oops
local Oops = temper.type("host-exceptions-an-await.Oops", OopsError)

---@param this host-exceptions-an-await.Oops
function Oops.constructor(this)
end

---@param this host-exceptions-an-await.Oops
---@return string
function Oops.get.message(this)
  return "oops"
end

---@param n integer
---@return integer
local function hostFails(n)
  return _connected.hostFails(n)
end

---@param f fun(): integer
---@return integer
local function specific(f)
  ---@type integer
  local t
  if not temper.catch(function()
    t = f()
  end, Oops) then
    t = -1
  end
  return t
end

---@return temper.Promise
local function hostBroken()
  return _connected.hostBroken()
end

---@param e any
---@return string
local function caused(e)
  do
    local subject2 = temper.error_cause(e)
    local subject = temper.is_null(subject2) and temper.null or temper.error_message(subject2 --[[@as any]])
    if temper.is_null(subject) then
      return "nothing"
    else
      return subject --[[@as string]]
    end
  end
end

temper.log("before")

local function fn()
  local p = hostBroken()
  ---@type integer
  local first
  local t, e = temper.catch(function()
    first = p:await()
  end, temper.BrokenPromise)
  if not t then
    temper.log("first caused by " .. caused(e))
    first = -1
  end
  ---@type integer
  local again
  local t_1, e2 = temper.catch(function()
    again = p:await()
  end, temper.BrokenPromise)
  if not t_1 then
    temper.log("again caused by " .. caused(e2))
    again = -2
  end
  temper.log("after " .. first .. " " .. again)
  local ours = temper.promisebuilder_constructor()
  temper.promisebuilder_breakpromise(ours)
  ---@type integer
  local o
  local t_2, e3 = temper.catch(function()
    o = temper.promisebuilder_promise(ours):await()
  end, temper.BrokenPromise)
  if not t_2 then
    temper.log("ours caused by " .. caused(e3))
    o = -3
  end
  temper.log("after " .. o)
  ---@type integer
  local m
  if not temper.catch(function()
    m = hostFails(1)
  end, Oops) then
    m = -4
  end
  temper.log("after " .. m)
end

temper.async(temper.adapt_generator_fn(fn))

return {
  OopsError = OopsError,
  Oops = Oops,
  hostFails = hostFails,
  specific = specific,
  hostBroken = hostBroken,
}
