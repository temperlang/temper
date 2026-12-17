local temper = require("temper-core")
local tested = require("host-error-tests")["$test"]
local luaunit = require("luaunit")
luaunit.FAILURE_PREFIX = temper.test_failure_prefix

---@param f fun(): integer
---@return integer
local function specific(f)
  ---@type integer
  local t_1
  if not temper.catch(function()
    t_1 = f()
  end, tested.Oops) then
    t_1 = -1
  end
  return t_1
end

---@param text string
---@return integer
local function parsed(text)
  local n = temper.string_toint32(text)
  ---@type integer
  local h
  local t_1, failure = temper.catch(function()
    h = tested.hostFails(1)
  end, tested.Oops)
  if not t_1 then
    error("panic\ncaused by: " .. tostring(failure))
  end
  return temper.int32_add(n, h)
end

---@param n integer
---@return integer
local function checked(n)
  if n > 1 then
    error(tested.Oops())
  end
  return n
end

---@param texts string[]
---@return string
local function counted(texts)
  ---@type integer[]
  local counts
  if not temper.catch(function()
    counts = temper.listed_map(texts, function(t) return checked(temper.string_toint32(t)) end)
  end, tested.OopsError, temper.CoreError) then
    counts = {}
  end
  return "[" .. temper.listed_join(counts, ",", function(n) return tostring(n) end) .. "]"
end

---@param make fun(): temper.Generator
---@return temper.Generator
local function generated(make)
  return make()
end

---@param host boolean
---@return temper.Generator
local function steps(host)
  local function fn()
    local t_1, caught = temper.catch(function()
      if not temper.catch(function()
        temper.yield(0)
        if host then
          tested.hostFails(1)
        end
      end, tested.Oops) then
        temper.yield(-1)
      end
      error(tested.Oops())
    end, tested.Oops)
    if not t_1 then
      error(temper.with_cause(temper.brokengenerator_constructor(), caught))
    end
  end
  return generated(temper.adapt_generator_fn(fn))
end

---@param g temper.Generator
---@return string
local function stepped(g)
  if not temper.catch(function()
    local _ = { temper.generator_next(g) }
  end, temper.BrokenGenerator) then
  end
  local failed = false
  ---@type temper.BrokenGenerator|temper.Null
  local caught = temper.null
  local t_1, failure = temper.catch(function()
    temper.generator_next(g)
  end, temper.BrokenGenerator)
  if not t_1 then
    caught = failure
    failed = true
  end
  if failed then
    do
      local e = caught --[[@as temper.BrokenGenerator]]
      local string_ = temper.error_message(e) .. ", caused by an Oops: "
      local it = temper.error_cause(e)
      return string_ .. tostring(not temper.is_null(it) and temper.instance_of(it --[[@as any]], tested.Oops))
    end
  end
  return "no error"
end

Test_ = {}

function Test_.test_host_errors_are_panics()
  temper.test("host errors are panics", function(test)
    local function fn()
      ---@type integer
      local r
      if not temper.catch(function()
        r = tested.hostFails(1)
      end, tested.Oops) then
        r = -1
      end
      temper.test_assert(test, r ~= -1, function() return "expected r != -1" end)
    end
    temper.test_assertpanics(test, fn, "host error 1")
    local function fn3()
      ---@type integer
      local r
      if not temper.catch(function()
        r = tested.hostFails(2)
      end, tested.Oops) then
        r = -1
      end
      temper.test_assert(test, r ~= -1, function() return "expected r != -1" end)
    end
    temper.test_assertpanics(test, fn3, "host error 2")
    local function fn4()
      ---@type integer
      local r
      if not temper.catch(function()
        r = tested.hostFails(3)
      end, tested.Oops) then
        r = -1
      end
      temper.test_assert(test, r ~= -1, function() return "expected r != -1" end)
    end
    temper.test_assertpanics(test, fn4, "host error 3")
  end)
end

function Test_.test_host_test_failure_is_no_panic()
  temper.test("host test failure is no panic", function(test)
    temper.test_assertpanics(test, function() tested.hostFailsTest() end)
  end)
end

function Test_.test_declared_type_handler()
  temper.test("declared type handler", function(test)
    local h = specific(function() return tested.hostFails(1) end)
    temper.test_assert(test, h ~= -1, function() return "caught" end)
  end)
end

function Test_.test_parse_error_handler()
  temper.test("parse error handler", function(test)
    ---@type integer
    local v
    if not temper.catch(function()
      v = parsed("1")
    end, temper.ParseError) then
      v = -1
    end
    temper.test_assert(test, v ~= -1, function() return "caught" end)
  end)
end

function Test_.test_several_libraries_handler()
  temper.test("several libraries handler", function(test)
    ---@type integer
    local j
    local t_1, e = temper.catch(function()
      j = temper.int32_add(temper.string_toint32("2"), tested.hostFails(1))
    end, temper.CoreError, tested.OopsError)
    if not t_1 then
      temper.log("caught " .. temper.error_message(e))
      j = -1
    end
    temper.test_assert(test, j ~= -1, function() return "caught" end)
  end)
end

function Test_.test_generic_call_handler()
  temper.test("generic call handler", function(test)
    local all = counted({ "0", "1" }) .. " " .. counted({ "0", "x" }) .. " " .. counted({ "0", "9" })
    temper.test_assert(test, all == "[0,1] [] []", function() return all end)
    ---@type integer[]
    local h
    if not temper.catch(function()
      h = temper.listed_map({ "0" }, function(t) return temper.int32_add(temper.string_toint32(t), tested.hostFails(1)) end)
    end, tested.OopsError, temper.CoreError) then
      h = { -1 }
    end
    temper.test_assert(test, temper.list_get(h, 0) ~= -1, function() return "caught" end)
  end)
end

function Test_.test_generator_step()
  temper.test("generator step", function(test)
    local ours = stepped(steps(false))
    local want = "broken generator, caused by an Oops: true"
    temper.test_assert(test, ours == want, function() return ours end)
    local theirs = stepped(steps(true))
    temper.test_assert(test, theirs == "", function() return "caught: " .. theirs end)
  end)
end

luaunit.LuaUnit.run("--pattern", "^Test_%.", ...)
