local temper = require("temper-core")
local parseCount = require("count-errors").parseCount
local CountError = require("count-errors").CountError

local NotFound

-- `NotFound` is the library's own error type, a local of its module,
-- which this is inlined in; calling it makes one, and raising that is a
-- declared error, and a string a host error.
local _connected = {}

do
  ---@param key string
  ---@return integer
  function _connected.hostLookup(key)
    if key == "bug" then
      error("host bug")
    end
    if key == "a" then
      return 1
    end
    error(NotFound(key))
  end
end

---@class host-declared-errors-host-error-passes-several-libraries-handler.HostDeclaredErrorsError
---@field message string
---@field cause any

---@class host-declared-errors-host-error-passes-several-libraries-handler.HostDeclaredErrorsError.type: temper.Type
local HostDeclaredErrorsError = temper.error_type("host-declared-errors-host-error-passes-several-libraries-handler.HostDeclaredErrorsError")

---@class host-declared-errors-host-error-passes-several-libraries-handler.NotFound: host-declared-errors-host-error-passes-several-libraries-handler.HostDeclaredErrorsError
---@field key string
---@field message string

---@class host-declared-errors-host-error-passes-several-libraries-handler.NotFound.type: temper.Type
---@operator call: host-declared-errors-host-error-passes-several-libraries-handler.NotFound
NotFound = temper.type("host-declared-errors-host-error-passes-several-libraries-handler.NotFound", HostDeclaredErrorsError)

---@param this host-declared-errors-host-error-passes-several-libraries-handler.NotFound
---@param key string
function NotFound.constructor(this, key)
  this.key = key
end

---@param this host-declared-errors-host-error-passes-several-libraries-handler.NotFound
---@return string
function NotFound.get.message(this)
  return "not found (key: " .. this.key .. ")"
end

---@param key string
---@return integer
local function hostLookup(key)
  return _connected.hostLookup(key)
end

print("before")
---@type integer
local h
local t, e = temper.catch(function()
  h = temper.int32_add(parseCount("two"), hostLookup("bug"))
end, CountError, HostDeclaredErrorsError)
if not t then
  print("caught " .. temper.error_message(e))
  h = -1
end
print("after " .. h)

return {
  HostDeclaredErrorsError = HostDeclaredErrorsError,
  NotFound = NotFound,
  hostLookup = hostLookup,
}
