local temper = require("temper-core")

---@type temper.PromiseBuilder
local ready
---@type temper.PromiseBuilder
local later
local Unexpected, Labeled, Detailed

---@class declared-errors.DeclaredErrorsError
---@field message string
---@field cause any

---@class declared-errors.DeclaredErrorsError.type: temper.Type
local DeclaredErrorsError = temper.error_type("declared-errors.DeclaredErrorsError")

---@class declared-errors.NotFound: declared-errors.DeclaredErrorsError
---@field key string
---@field message string

---@class declared-errors.NotFound.type: temper.Type
---@operator call: declared-errors.NotFound
local NotFound = temper.type("declared-errors.NotFound", DeclaredErrorsError)

---@param this declared-errors.NotFound
---@param key string
function NotFound.constructor(this, key)
  this.key = key
end

---@param this declared-errors.NotFound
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
  if key == "b" then
    return 2
  end
  error(NotFound(key))
end

---@param a string
---@param b string
---@return integer
local function sum(a, b)
  local x = lookup(a)
  local y = lookup(b)
  return temper.int32_add(x, y)
end

---@param a string
---@param b string
---@return string
local function shown(a, b)
  ---@type integer
  local total
  ---@type declared-errors.NotFound|temper.Null
  local caught = temper.null
  ---@type integer|temper.Null
  local held = temper.null
  local t_1, failure = temper.catch(function()
    held = sum(a, b)
  end, NotFound)
  if not t_1 then
    caught = failure
  end
  if temper.is_null(held) then
    local e = caught --[[@as declared-errors.NotFound]]
    return "no " .. e.key
  else
    total = held --[[@as integer]]
  end
  return tostring(total)
end

---@class declared-errors.Lookups
---@field first integer
---@field second integer

---@class declared-errors.Lookups.type: temper.Type
---@operator call: declared-errors.Lookups
local Lookups = temper.type("declared-errors.Lookups")

---@param this declared-errors.Lookups
---@param key string
function Lookups.constructor(this, key)
  this.first = lookup("a")
  this.second = lookup(key)
end

---@class declared-errors.Unready
---@field value integer

---@class declared-errors.Unready.type: temper.Type
---@operator call: declared-errors.Unready
local Unready = temper.type("declared-errors.Unready")

---@param this declared-errors.Unready
function Unready.constructor(this)
  this.value = lookup("u")
end

---@param key string
---@return string
local function made(key)
  ---@type declared-errors.Lookups
  local l
  ---@type declared-errors.NotFound|temper.Null
  local caught = temper.null
  ---@type declared-errors.Lookups|temper.Null
  local held = temper.null
  local t_1, failure = temper.catch(function()
    held = Lookups(key)
  end, NotFound)
  if not t_1 then
    caught = failure
  end
  if temper.is_null(held) then
    local e = caught --[[@as declared-errors.NotFound]]
    return "no " .. e.key
  else
    l = held --[[@as declared-errors.Lookups]]
  end
  return l.first .. " " .. l.second
end

---@class declared-errors.SignError
---@field message string
---@field cause any

---@class declared-errors.SignError.type: temper.Type
local SignError = temper.error_type("declared-errors.SignError")

---@class declared-errors.EmptyText: declared-errors.SignError
---@field message string

---@class declared-errors.EmptyText.type: temper.Type
---@operator call: declared-errors.EmptyText
local EmptyText = temper.type("declared-errors.EmptyText", SignError)

---@param this declared-errors.EmptyText
function EmptyText.constructor(this)
end

---@param this declared-errors.EmptyText
---@return string
function EmptyText.get.message(this)
  return "empty text"
end

---@class declared-errors.BadSign: declared-errors.SignError
---@field text string
---@field message string

---@class declared-errors.BadSign.type: temper.Type
---@operator call: declared-errors.BadSign
local BadSign = temper.type("declared-errors.BadSign", SignError)

---@param this declared-errors.BadSign
---@param text string
function BadSign.constructor(this, text)
  this.text = text
end

---@param this declared-errors.BadSign
---@return string
function BadSign.get.message(this)
  return "bad sign (text: " .. this.text .. ")"
end

---@param text string
---@return integer
local function sign(text)
  if text == "+" then
    return 1
  elseif text == "-" then
    return -1
  else
    error(BadSign(text))
  end
end

---@param text string
---@return integer
local function parseSign(text)
  if text == "" then
    error(EmptyText())
  end
  return sign(text)
end

---@param e declared-errors.SignError
---@return string
local function describe(e)
  if temper.instance_of(e, EmptyText) then
    return "empty"
  elseif temper.instance_of(e, BadSign) then
    return "bad sign " .. (e --[[@as declared-errors.BadSign]]).text
  else
    error("panic")
  end
end

---@param p declared-errors.NotFound
---@return integer
local function rethrown(p)
  error(p)
end

---@class declared-errors.ConfigError: declared-errors.DeclaredErrorsError
---@field setting string
---@field message string

---@class declared-errors.ConfigError.type: temper.Type
---@operator call: declared-errors.ConfigError
local ConfigError = temper.type("declared-errors.ConfigError", DeclaredErrorsError)

---@param this declared-errors.ConfigError
---@param setting string
function ConfigError.constructor(this, setting)
  this.setting = setting
end

---@param this declared-errors.ConfigError
---@return string
function ConfigError.get.message(this)
  return "config error (setting: " .. this.setting .. ")"
end

---@param name string
---@return integer
local function setting(name)
  ---@type integer
  local t_1
  local t_2, e = temper.catch(function()
    t_1 = lookup(name)
  end, NotFound)
  if not t_2 then
    error(temper.with_cause(ConfigError(name .. ": missing " .. e.key), e))
  end
  return t_1
end

---@alias declared-errors.Step fun(x: integer): integer

---@alias declared-errors.Stepper fun(f: declared-errors.Step): integer

---@param key string
---@return declared-errors.Stepper
local function stepper(key)
  lookup(key)
  return function(f) return f(10) end
end

---@param f declared-errors.Step
---@return integer
local function once(f)
  return f(1)
end

---@param x integer
---@return integer
local function twice(x)
  return temper.int32_mul(x, 2)
end

---@param a string
---@param b string
---@return string
local function pair(a, b)
  ---@type string
  local t_1
  local t_2, e = temper.catch(function()
    local x = lookup(a)
    ---@type integer
    local y
    if not temper.catch(function()
      y = lookup(b)
    end, NotFound) then
      y = 0
    end
    t_1 = x .. "+" .. y
  end, NotFound)
  if not t_2 then
    t_1 = "outer " .. e.key
  end
  return t_1
end

---@param m table<string, string>
---@param key string
---@return integer
local function parsedAt(m, key)
  local text = temper.mapped_get(m, key)
  return temper.string_toint32(text)
end

---@param m table<string, string>
---@param key string
---@return string
local function parsedOr(m, key)
  ---@type string
  local t_1
  local t_2, e = temper.catch(function()
    t_1 = tostring(parsedAt(m, key))
  end, temper.CoreError)
  if not t_2 then
    t_1 = temper.instance_of(e, temper.MissingKey) and "missing" or "bad"
  end
  return t_1
end

---@class declared-errors.Retry: declared-errors.DeclaredErrorsError
---@field status integer
---@field again boolean
---@field message string

---@class declared-errors.Retry.type: temper.Type
---@operator call: declared-errors.Retry
local Retry = temper.type("declared-errors.Retry", DeclaredErrorsError)

---@param this declared-errors.Retry
---@param status integer
---@param again boolean
function Retry.constructor(this, status, again)
  this.status = status
  this.again = again
end

---@param this declared-errors.Retry
---@return string
function Retry.get.message(this)
  return "retry (status: " .. this.status .. ", again: " .. tostring(this.again) .. ")"
end

---@class declared-errors.Range: declared-errors.DeclaredErrorsError
---@field low integer
---@field high number
---@field secret string
---@field note string|temper.Null
---@field hasSecret boolean
---@field message string

---@class declared-errors.Range.type: temper.Type
---@operator call: declared-errors.Range
local Range = temper.type("declared-errors.Range", DeclaredErrorsError)

---@param this declared-errors.Range
---@param low integer
---@param high number
---@param secret string
function Range.constructor(this, low, high, secret)
  this.low = low
  this.high = high
  this.secret = secret
  this.note = temper.null
end

---@param this declared-errors.Range
---@return boolean
function Range.get.hasSecret(this)
  return this.secret ~= ""
end

---@param this declared-errors.Range
---@return string
function Range.get.message(this)
  return "range (low: " .. this.low .. ", high: " .. temper.float64_tostring(this.high) .. ", note: " .. (temper.is_null(this.note) and "null" or (this.note --[[@as string]])) .. ")"
end

---@class declared-errors.Wrapped: declared-errors.DeclaredErrorsError
---@field inner declared-errors.NotFound
---@field any declared-errors.DeclaredErrorsError
---@field maybe declared-errors.DeclaredErrorsError|temper.Null
---@field all integer[]
---@field message string

---@class declared-errors.Wrapped.type: temper.Type
---@operator call: declared-errors.Wrapped
local Wrapped = temper.type("declared-errors.Wrapped", DeclaredErrorsError)

---@param this declared-errors.Wrapped
---@param inner declared-errors.NotFound
---@param any declared-errors.DeclaredErrorsError
---@param maybe declared-errors.DeclaredErrorsError|temper.Null
---@param all integer[]
function Wrapped.constructor(this, inner, any, maybe, all)
  this.inner = inner
  this.any = any
  this.maybe = maybe
  this.all = all
end

---@param this declared-errors.Wrapped
---@return string
function Wrapped.get.message(this)
  return "wrapped (inner: NotFound, any: " .. (temper.instance_of(this.any, NotFound) and "NotFound" or (temper.instance_of(this.any, ConfigError) and "ConfigError" or (temper.instance_of(this.any, Retry) and "Retry" or (temper.instance_of(this.any, Range) and "Range" or (temper.instance_of(this.any, Wrapped) and "Wrapped" or (temper.instance_of(this.any, Unexpected) and "Unexpected" or (temper.instance_of(this.any, Labeled) and "Labeled" or (temper.instance_of(this.any, Detailed) and "Detailed" or "DeclaredErrorsError")))))))) .. ", maybe: " .. (temper.is_null(this.maybe) and "null" or (temper.instance_of(this.maybe --[[@as declared-errors.DeclaredErrorsError]], NotFound) and "NotFound" or (temper.instance_of(this.maybe --[[@as declared-errors.DeclaredErrorsError]], ConfigError) and "ConfigError" or (temper.instance_of(this.maybe --[[@as declared-errors.DeclaredErrorsError]], Retry) and "Retry" or (temper.instance_of(this.maybe --[[@as declared-errors.DeclaredErrorsError]], Range) and "Range" or (temper.instance_of(this.maybe --[[@as declared-errors.DeclaredErrorsError]], Wrapped) and "Wrapped" or (temper.instance_of(this.maybe --[[@as declared-errors.DeclaredErrorsError]], Unexpected) and "Unexpected" or (temper.instance_of(this.maybe --[[@as declared-errors.DeclaredErrorsError]], Labeled) and "Labeled" or (temper.instance_of(this.maybe --[[@as declared-errors.DeclaredErrorsError]], Detailed) and "Detailed" or "DeclaredErrorsError"))))))))) .. ", all: List)"
end

---@class declared-errors.SyntaxProblem: declared-errors.DeclaredErrorsError

---@class declared-errors.SyntaxProblem.type: temper.Type
local SyntaxProblem = temper.type("declared-errors.SyntaxProblem", DeclaredErrorsError)

---@class declared-errors.Unexpected: declared-errors.SyntaxProblem
---@field offset integer
---@field message string

---@class declared-errors.Unexpected.type: temper.Type
---@operator call: declared-errors.Unexpected
Unexpected = temper.type("declared-errors.Unexpected", SyntaxProblem)

---@param this declared-errors.Unexpected
---@param offset integer
---@param message string
function Unexpected.constructor(this, offset, message)
  this.offset = offset
  this.message = message
end

---@class declared-errors.Labeled: declared-errors.DeclaredErrorsError
---@field code integer
---@field toString fun(self: declared-errors.Labeled): string
---@field message string

---@class declared-errors.Labeled.type: temper.Type
---@operator call: declared-errors.Labeled
Labeled = temper.type("declared-errors.Labeled", DeclaredErrorsError)

---@param this declared-errors.Labeled
---@param code integer
function Labeled.constructor(this, code)
  this.code = code
end

---@param this declared-errors.Labeled
---@return string
function Labeled.methods.toString(this)
  return "labeled " .. this.code
end

---@param this declared-errors.Labeled
---@return string
function Labeled.get.message(this)
  return "labeled (code: " .. this.code .. ")"
end

---@param keys string[]
---@return string
local function joined(keys)
  ---@param i integer
  ---@return string
  local function add(i)
    if i >= temper.list_length(keys) then
      return ""
    end
    return lookup(temper.list_get(keys, i)) .. add(temper.int32_add(i, 1))
  end
  return add(0)
end

---@param n integer
---@param key string
---@return string
local function parity(n, key)
  ---@type fun(arg0: integer): integer
  local odd
  ---@param k integer
  ---@return integer
  local function even(k)
    if k == 0 then
      return lookup(key)
    else
      return odd(temper.int32_sub(k, 1))
    end
  end
  ---@param k2 integer
  ---@return integer
  function odd(k2)
    if k2 == 0 then
      return temper.int32_unm(lookup(key))
    else
      return even(temper.int32_sub(k2, 1))
    end
  end
  local both = temper.listed_map({ n, temper.int32_add(n, 1) }, even)
  return temper.list_get(both, 0) .. "," .. temper.list_get(both, 1)
end

---@class declared-errors.Keyed
---@field key string
---@field deep fun(self: declared-errors.Keyed, n: integer): integer

---@class declared-errors.Keyed.type: temper.Type
---@operator call: declared-errors.Keyed
local Keyed = temper.type("declared-errors.Keyed")

---@param this declared-errors.Keyed
---@param key string
function Keyed.constructor(this, key)
  this.key = key
end

---@param this declared-errors.Keyed
---@param n integer
---@return integer
function Keyed.methods.deep(this, n)
  ---@type fun(arg0: integer): integer
  local up
  ---@param k integer
  ---@return integer
  local function down(k)
    if k <= 0 then
      return lookup(this.key)
    else
      return temper.int32_add(up(temper.int32_sub(k, 1)), 1)
    end
  end
  ---@param k2 integer
  ---@return integer
  function up(k2)
    return down(temper.int32_sub(k2, 1))
  end
  return down(n)
end

---@param key string
---@return string
local function parityOf(key)
  ---@type string
  local t_1
  local t_2, e = temper.catch(function()
    t_1 = parity(3, key)
  end, NotFound)
  if not t_2 then
    t_1 = "no " .. e.key
  end
  return t_1
end

---@class declared-errors.Detailed: declared-errors.DeclaredErrorsError
---@field data integer
---@field source string
---@field stackTrace string
---@field helpLink string
---@field getCause fun(self: declared-errors.Detailed): string
---@field message string

---@class declared-errors.Detailed.type: temper.Type
---@operator call: declared-errors.Detailed
Detailed = temper.type("declared-errors.Detailed", DeclaredErrorsError)

---@param this declared-errors.Detailed
---@param data integer
---@param source string
---@param stackTrace string
---@param helpLink string
function Detailed.constructor(this, data, source, stackTrace, helpLink)
  this.data = data
  this.source = source
  this.stackTrace = stackTrace
  this.helpLink = helpLink
end

---@param this declared-errors.Detailed
---@return string
function Detailed.methods.getCause(this)
  return this.source .. ":" .. this.data
end

---@param this declared-errors.Detailed
---@return string
function Detailed.get.message(this)
  return "detailed (data: " .. this.data .. ", source: " .. this.source .. ", stackTrace: " .. this.stackTrace .. ", helpLink: " .. this.helpLink .. ")"
end

---@return integer
local function detailed()
  error(Detailed(4, "src", "trace", "help"))
end

---@param key string
---@return integer
local function noted(key)
  temper.log("looking up " .. key)
  return lookup(key)
end

---@type integer
local found
if not temper.catch(function()
  found = lookup("a")
end, NotFound) then
  found = -1
end
---@type integer
local missing
if not temper.catch(function()
  missing = lookup("z")
end, NotFound) then
  missing = -1
end
temper.log(found .. " " .. missing)
---@type integer
local n
local t_1, e = temper.catch(function()
  n = lookup("q")
end, NotFound)
if not t_1 then
  temper.log("not found: " .. e.key)
  n = 0
end
---@type integer
local m
if not temper.catch(function()
  m = lookup("b")
end, NotFound) then
  m = -1
end
temper.log(n .. " " .. m)
temper.log(shown("a", "b") .. " " .. shown("a", "x") .. " " .. shown("y", "z"))
---@type declared-errors.Unready|temper.Null
local subject2
local t_2, e2 = temper.catch(function()
  subject2 = Unready()
end, NotFound)
if not t_2 then
  temper.log("unready: no " .. e2.key)
  subject2 = temper.null
end
local subject = temper.is_null(subject2) and temper.null or (subject2 --[[@as declared-errors.Unready]]).value
local unready = temper.is_null(subject) and -1 or (subject --[[@as integer]])
temper.log(made("b") .. ", " .. made("x") .. ", " .. unready)
do
  local list = { "+", "-", "", "x" }
  local length = temper.list_length(list)
  local i = 0
  while i < length do
    repeat
      local t = temper.list_get(list, i)
      i = temper.int32_add(i, 1)
      ---@type integer
      local s
      ---@type declared-errors.SignError|temper.Null
      local caught = temper.null
      ---@type integer|temper.Null
      local held = temper.null
      local t_3, failure = temper.catch(function()
        held = parseSign(t)
      end, SignError)
      if not t_3 then
        caught = failure
      end
      if temper.is_null(held) then
        local e3 = caught --[[@as declared-errors.SignError]]
        temper.log(describe(e3))
        break
      else
        s = held --[[@as integer]]
      end
      temper.log(tostring(s))
    until true
  end
end
---@type integer
local code
local t_4, e4 = temper.catch(function()
  code = parseSign("?")
end, SignError)
if not t_4 then
  code = temper.instance_of(e4, EmptyText) and 0 or (temper.instance_of(e4, BadSign) and 9 or error("panic"))
end
temper.log(tostring(code))
local kept = NotFound("none")
---@type integer
local v
local t_5, e5 = temper.catch(function()
  v = lookup("k")
end, NotFound)
if not t_5 then
  kept = e5
  v = -1
end
local problems = { NotFound("x"), kept }
temper.log(v .. " " .. temper.listed_join(problems, ",", function(p) return p.key end))
---@type integer
local w
local t_6, e6 = temper.catch(function()
  w = rethrown(kept)
end, NotFound)
if not t_6 then
  temper.log("again " .. e6.key)
  w = 0
end
---@type integer
local port
local t_7, e7 = temper.catch(function()
  port = setting("port")
end, ConfigError)
if not t_7 then
  temper.log(e7.setting)
  port = -1
end
---@type integer
local first
if not temper.catch(function()
  first = setting("a")
end, ConfigError) then
  first = -1
end
temper.log(port .. " " .. first)
---@type declared-errors.Stepper
local t_8
if not temper.catch(function()
  t_8 = stepper("z")
end, NotFound) then
  t_8 = once
end
local called = t_8(function(x) return temper.int32_add(x, 1) end)
---@type declared-errors.Stepper
local t_9
if not temper.catch(function()
  t_9 = stepper("a")
end, NotFound) then
  t_9 = once
end
local calledOrElse = t_9(function(x) return temper.int32_add(x, 1) end)
---@type string
local t_10
if not temper.catch(function()
  t_10 = tostring(lookup("z"))
end, NotFound) then
  t_10 = ""
end
local empty = t_10 == ""
---@type integer
local t_11
if not temper.catch(function()
  t_11 = lookup("z")
end, NotFound) then
  t_11 = 4
end
local argued = twice(t_11)
---@type integer
local t_12
if not temper.catch(function()
  t_12 = lookup("b")
end, NotFound) then
  t_12 = 0
end
---@type integer
local t_13
if not temper.catch(function()
  t_13 = lookup("z")
end, NotFound) then
  t_13 = 5
end
local summed = temper.int32_add(t_12, t_13)
local string_ = called .. " " .. calledOrElse .. " " .. tostring(empty) .. " " .. argued .. " " .. summed .. " <"
---@type string
local t_14
local t_15, e8 = temper.catch(function()
  t_14 = tostring(lookup("z"))
end, NotFound)
if not t_15 then
  t_14 = e8.key
end
temper.log(string_ .. t_14 .. ">")
temper.log(pair("a", "z") .. " " .. pair("z", "a"))
local total = 0
do
  local list2 = { "a", "b", "c", "a" }
  local length2 = temper.list_length(list2)
  local i2 = 0
  while i2 < length2 do
    local k = temper.list_get(list2, i2)
    i2 = temper.int32_add(i2, 1)
    local int32 = total
    ---@type integer
    local t2
    ---@type integer|temper.Null
    local held2 = temper.null
    if not temper.catch(function()
      held2 = lookup(k)
    end, NotFound) then
    end
    if temper.is_null(held2) then
      break
    else
      t2 = held2 --[[@as integer]]
    end
    total = temper.int32_add(int32, t2)
  end
end
temper.log(tostring(total))
local digits = temper.map_constructor({ temper.pair_constructor("a", "12"), temper.pair_constructor("b", "x") })
temper.log(parsedOr(digits, "a") .. " " .. parsedOr(digits, "b") .. " " .. parsedOr(digits, "c"))
temper.log(temper.error_message(Retry(503, true)))
local range = Range(1, 3.0, "s")
temper.log(temper.error_message(range) .. ", secret " .. tostring(range.hasSecret))
local wrapped = Wrapped(NotFound("z"), Retry(1, false), NotFound("y"), { 1 })
temper.log(temper.error_message(wrapped) .. ", of " .. wrapped.inner.key .. " " .. temper.list_length(wrapped.all))
local unexpected = Unexpected(4, "unexpected `)`")
local problem = unexpected
local anyError = unexpected
temper.log(unexpected.message .. " at " .. unexpected.offset .. "; " .. temper.error_message(problem) .. "; " .. temper.error_message(anyError))
local labeled = Labeled(7)
local labeledError = labeled
temper.log(temper.error_message(labeled) .. "; " .. temper.error_message(labeledError) .. "; " .. labeled:toString() .. "; " .. labeled:toString())
---@type string
local t_16
if not temper.catch(function()
  t_16 = joined({ "a", "b", "a" })
end, NotFound) then
  t_16 = "?"
end
---@type string
local t_17
local t_18, e9 = temper.catch(function()
  t_17 = joined({ "a", "q" })
end, NotFound)
if not t_18 then
  t_17 = "no " .. e9.key
end
temper.log(t_16 .. " " .. t_17)
local string_2 = parityOf("b") .. " " .. parityOf("p") .. " "
---@type integer
local t_19
if not temper.catch(function()
  t_19 = Keyed("a"):deep(4)
end, NotFound) then
  t_19 = -1
end
local value = string_2 .. t_19 .. " "
---@type integer
local t_20
if not temper.catch(function()
  t_20 = Keyed("k"):deep(4)
end, NotFound) then
  t_20 = -1
end
temper.log(value .. t_20)
---@type integer
local details
local t_21, e10 = temper.catch(function()
  details = detailed()
end, Detailed)
if not t_21 then
  temper.log(e10.data .. " " .. e10.source .. " " .. e10.stackTrace .. " " .. e10.helpLink .. " " .. e10:getCause())
  details = 0
end
if not temper.catch(function()
  noted("z")
end, NotFound) then
end
local t_22, e11 = temper.catch(function()
  noted("a")
end, NotFound)
if not t_22 then
  temper.log("missing " .. e11.key)
end
local t_23, e12 = temper.catch(function()
  noted("y")
end, NotFound)
if not t_23 then
  temper.log("missing " .. e12.key)
end
ready = temper.promisebuilder_constructor()
later = temper.promisebuilder_constructor()

local function fn4()
  ---@type integer
  local before
  if not temper.catch(function()
    before = lookup("x")
  end, NotFound) then
    before = -2
  end
  if not temper.catch(function()
    noted("w")
  end, NotFound) then
  end
  ---@type integer
  local r
  if not temper.catch(function()
    r = temper.promisebuilder_promise(ready):await()
  end, temper.BrokenPromise) then
    r = -3
  end
  ---@type integer
  local m
  if not temper.catch(function()
    m = lookup("v")
  end, NotFound) then
    m = -2
  end
  ---@type integer
  local c
  local t_1, e = temper.catch(function()
    c = lookup("u")
  end, NotFound)
  if not t_1 then
    temper.log("async missing " .. e.key)
    c = -1
  end
  if not temper.catch(function()
    noted("t")
  end, NotFound) then
  end
  local t_2, e2 = temper.catch(function()
    noted("s")
  end, NotFound)
  if not t_2 then
    temper.log("async missing " .. e2.key)
  end
  temper.log("async " .. before .. " " .. r .. " " .. m .. " " .. c)
  ---@type integer
  local around
  local t_3, e3 = temper.catch(function()
    local a = temper.promisebuilder_promise(ready):await()
    around = lookup("r" .. a)
  end, temper.CoreError, DeclaredErrorsError)
  if not t_3 then
    if temper.instance_of(e3, NotFound) then
      temper.log("around missing " .. (e3 --[[@as declared-errors.NotFound]]).key)
    else
      temper.log("around other")
    end
    around = -1
  end
  ---@type integer
  local waited
  local t_5, e4 = temper.catch(function()
    waited = lookup("q")
  end, NotFound)
  if not t_5 then
    temper.log("waiting, missing " .. e4.key)
    ---@type integer
    local t_4
    if not temper.catch(function()
      t_4 = temper.promisebuilder_promise(later):await()
    end, temper.BrokenPromise) then
      t_4 = -9
    end
    waited = t_4
  end
  temper.log("async " .. around .. " " .. waited)
end

temper.async(temper.adapt_generator_fn(fn4))
temper.promisebuilder_complete(ready, 5)
temper.promisebuilder_complete(later, 7)

return {}
