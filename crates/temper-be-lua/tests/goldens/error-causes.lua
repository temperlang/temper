local temper = require("temper-core")

---@type error-causes.First
local kept
---@type error-causes.First
local fresh

---@class error-causes.ErrorCausesError
---@field message string
---@field cause any

---@class error-causes.ErrorCausesError.type: temper.Type
local ErrorCausesError = temper.error_type("error-causes.ErrorCausesError")

---@class error-causes.NotFound: error-causes.ErrorCausesError
---@field key string
---@field message string

---@class error-causes.NotFound.type: temper.Type
---@operator call: error-causes.NotFound
local NotFound = temper.type("error-causes.NotFound", ErrorCausesError)

---@param this error-causes.NotFound
---@param key string
function NotFound.constructor(this, key)
  this.key = key
end

---@param this error-causes.NotFound
---@return string
function NotFound.get.message(this)
  return "not found (key: " .. this.key .. ")"
end

---@param key string
---@return integer
local function lookup(key)
  if key == "a" then
    return 1
  end
  error(NotFound(key))
end

---@class error-causes.Wrapped: error-causes.ErrorCausesError
---@field label string
---@field first error-causes.Wrapped|temper.Null
---@field message string

---@class error-causes.Wrapped.type: temper.Type
---@operator call: error-causes.Wrapped
local Wrapped = temper.type("error-causes.Wrapped", ErrorCausesError)

---@param this error-causes.Wrapped
---@param label string
---@param first error-causes.Wrapped|temper.Null
function Wrapped.constructor(this, label, first)
  this.label = label
  this.first = first
end

---@param this error-causes.Wrapped
---@return string
function Wrapped.get.message(this)
  return "wrapped (label: " .. this.label .. ", first: " .. (temper.is_null(this.first) and "null" or "Wrapped") .. ")"
end

---@param name string
---@return integer
local function wrapLookup(name)
  ---@type integer
  local t
  local t_1, failure = temper.catch(function()
    t = lookup(name)
  end, NotFound)
  if not t_1 then
    error(temper.with_cause(Wrapped("outer", Wrapped("inner", temper.null)), failure))
  end
  return t
end

---@class error-causes.Retry: error-causes.ErrorCausesError
---@field reason string
---@field tries integer
---@field message string

---@class error-causes.Retry.type: temper.Type
---@operator call: error-causes.Retry
local Retry = temper.type("error-causes.Retry", ErrorCausesError)

---@param this error-causes.Retry
---@param cause string
---@param tries? integer|temper.Null
function Retry.constructor(this, cause, tries)
  if temper.is_null(tries) then
    tries = 1
  end
  ---@cast tries integer
  this.reason = "retry " .. cause
  this.tries = tries
end

---@param this error-causes.Retry
---@return string
function Retry.get.message(this)
  return "retry (reason: " .. this.reason .. ", tries: " .. this.tries .. ")"
end

---@param name string
---@param n integer
---@return integer
local function retried(name, n)
  ---@type integer
  local t
  local t_1, failure = temper.catch(function()
    t = lookup(name)
  end, NotFound)
  if not t_1 then
    if n > 1 then
      error(temper.with_cause(Retry(name, n), failure))
    end
    error(temper.with_cause(Retry(name), failure))
  end
  return t
end

---@param name string
---@return string
local function firstCause(name)
  ---@type string
  local t
  local t_1, e = temper.catch(function()
    t = tostring(wrapLookup(name))
  end, Wrapped)
  if not t_1 then
    local first = e.first
    local inner = not temper.is_null(first) and temper.is_null(temper.error_cause(first --[[@as error-causes.Wrapped]])) and "none" or "some"
    local value = e.label .. " "
    local subject2 = temper.error_cause(e)
    local subject = temper.is_null(subject2) and temper.null or temper.error_message(subject2 --[[@as any]])
    local string_ = value .. (temper.is_null(subject) and "none" or (subject --[[@as string]])) .. ", "
    local subject3 = temper.is_null(first) and temper.null or (first --[[@as error-causes.Wrapped]]).label
    t = string_ .. (temper.is_null(subject3) and "-" or (subject3 --[[@as string]])) .. " " .. inner
  end
  return t
end

---@param name string
---@param n integer
---@return string
local function retryCause(name, n)
  ---@type string
  local t
  local t_1, e = temper.catch(function()
    t = tostring(retried(name, n))
  end, Retry)
  if not t_1 then
    local string_ = e.reason .. " " .. e.tries .. " "
    local subject2 = temper.error_cause(e)
    local subject = temper.is_null(subject2) and temper.null or temper.error_message(subject2 --[[@as any]])
    t = string_ .. (temper.is_null(subject) and "none" or (subject --[[@as string]]))
  end
  return t
end

---@class error-causes.First: error-causes.ErrorCausesError
---@field n integer
---@field message string

---@class error-causes.First.type: temper.Type
---@operator call: error-causes.First
local First = temper.type("error-causes.First", ErrorCausesError)

---@param this error-causes.First
---@param n integer
function First.constructor(this, n)
  this.n = n
end

---@param this error-causes.First
---@return string
function First.get.message(this)
  return "first (n: " .. this.n .. ")"
end

---@class error-causes.Second: error-causes.ErrorCausesError
---@field message string

---@class error-causes.Second.type: temper.Type
---@operator call: error-causes.Second
local Second = temper.type("error-causes.Second", ErrorCausesError)

---@param this error-causes.Second
function Second.constructor(this)
end

---@param this error-causes.Second
---@return string
function Second.get.message(this)
  return "second"
end

---@param n integer
---@return integer
local function first(n)
  error(First(n))
end

---@return integer
local function second()
  error(Second())
end

---@return integer
local function again()
  ---@type integer
  local t
  local t_1, e = temper.catch(function()
    t = first(1)
  end, First)
  if not t_1 then
    error(e)
  end
  return t
end

---@return integer
local function wrapped()
  ---@type integer
  local t
  local t_1, e = temper.catch(function()
    t = first(2)
  end, First)
  if not t_1 then
    error(temper.with_cause(Second(), e))
  end
  return t
end

---@return integer
local function called()
  ---@type integer
  local t
  if not temper.catch(function()
    t = first(3)
  end, First) then
    t = second()
  end
  return t
end

---@return integer
local function twice()
  ---@type integer
  local t
  local t_1, e = temper.catch(function()
    t = wrapped()
  end, ErrorCausesError)
  if not t_1 then
    error(e)
  end
  return t
end

---@return integer
local function rewrapped()
  ---@type integer
  local t
  local t_1, e = temper.catch(function()
    t = wrapped()
  end, ErrorCausesError)
  if not t_1 then
    error(temper.with_cause(First(4), e))
  end
  return t
end

---@return integer
local function thrownBefore()
  ---@type integer
  local t
  if not temper.catch(function()
    t = first(6)
  end, First) then
    error(kept)
  end
  return t
end

---@param n integer
---@return integer
local function madeBefore(n)
  ---@type integer
  local t
  if not temper.catch(function()
    t = first(n)
  end, First) then
    error(fresh)
  end
  return t
end

---@param e any
---@return string
local function chain(e)
  local c = temper.error_cause(e)
  if temper.is_null(c) then
    return temper.error_message(e)
  else
    return temper.error_message(e) .. " <- " .. chain(c --[[@as any]])
  end
end

---@param name string
---@param e any
---@return integer
local function report(name, e)
  temper.log(name .. ": " .. chain(e))
  return 0
end

---@param ns integer[]
---@return integer
local function looped(ns)
  ---@type integer
  local t
  local t_1, e = temper.catch(function()
    t = first(10)
  end, First)
  if not t_1 then
    do
      local length = temper.list_length(ns)
      local i = 0
      while i < length do
        local n = temper.list_get(ns, i)
        i = temper.int32_add(i, 1)
        if n > 12 then
          error(temper.with_cause(First(n), e))
        end
      end
    end
    t = 0
  end
  return t
end

---@return integer
local function nested()
  ---@type integer
  local t
  if not temper.catch(function()
    t = first(11)
  end, First) then
    ---@type integer
    local t_1
    local t_2, f = temper.catch(function()
      t_1 = second()
    end, Second)
    if not t_2 then
      error(temper.with_cause(First(12), f))
    end
    t = t_1
  end
  return t
end

---@return integer
local function after()
  ---@type integer
  local t
  local t_1, e = temper.catch(function()
    t = first(13)
  end, First)
  if not t_1 then
    if not temper.catch(function()
      second()
    end, Second) then
    end
    error(temper.with_cause(Second(), e))
  end
  return t
end

---@param f fun(): integer
---@return integer
local function calling(f)
  return f()
end

---@return integer
local function literal()
  ---@type integer
  local t
  if not temper.catch(function()
    t = first(14)
  end, First) then
    ---@return integer
    local function fn()
      error(Second())
    end
    t = calling(fn)
  end
  return t
end

---@param make fun(): temper.Generator
---@return temper.Generator
local function made(make)
  return make()
end

temper.log(firstCause("x"))
temper.log(retryCause("y", 1) .. "; " .. retryCause("z", 3))
kept = First(0)
local t, e = temper.catch(function()
  first(5)
end, First)
if not t then
  kept = e
end
fresh = First(7)
local t_1, e2 = temper.catch(function()
  again()
end, First)
if not t_1 then
  report("again", e2)
end
local t_2, e3 = temper.catch(function()
  wrapped()
end, ErrorCausesError)
if not t_2 then
  report("wrapped", e3)
end
local t_3, e4 = temper.catch(function()
  called()
end, Second)
if not t_3 then
  report("called", e4)
end
local t_4, e5 = temper.catch(function()
  twice()
end, ErrorCausesError)
if not t_4 then
  report("twice", e5)
end
local t_5, e6 = temper.catch(function()
  rewrapped()
end, ErrorCausesError)
if not t_5 then
  report("rewrapped", e6)
end
local t_6, e7 = temper.catch(function()
  thrownBefore()
end, First)
if not t_6 then
  report("thrown before", e7)
end
local t_7, e8 = temper.catch(function()
  madeBefore(8)
end, First)
if not t_7 then
  report("made before", e8)
end
local t_8, e9 = temper.catch(function()
  madeBefore(9)
end, First)
if not t_8 then
  report("made before", e9)
end
local t_9, e10 = temper.catch(function()
  looped({ 15 })
end, ErrorCausesError)
if not t_9 then
  report("looped", e10)
end
local t_10, e11 = temper.catch(function()
  nested()
end, ErrorCausesError)
if not t_10 then
  report("nested", e11)
end
local t_11, e12 = temper.catch(function()
  after()
end, ErrorCausesError)
if not t_11 then
  report("after", e12)
end
local t_12, e13 = temper.catch(function()
  literal()
end, ErrorCausesError)
if not t_12 then
  report("literal", e13)
end

local function fn()
  local t_1, e2 = temper.catch(function()
    local t, e = temper.catch(function()
      first(17)
    end, First)
    if not t then
      temper.yield(1)
      error(temper.with_cause(Second(), e))
    end
  end, Second)
  if not t_1 then
    report("yielded", e2)
  end
end

local g = made(temper.adapt_generator_fn(fn))
temper.generator_next(g)
temper.generator_next(g)

return {
  ErrorCausesError = ErrorCausesError,
  NotFound = NotFound,
  lookup = lookup,
  Wrapped = Wrapped,
  wrapLookup = wrapLookup,
  Retry = Retry,
  retried = retried,
}
