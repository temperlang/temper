local temper = require("temper-core")
local tested = require("host-error-tests")["$test"]
local luaunit = require("luaunit")
luaunit.FAILURE_PREFIX = temper.test_failure_prefix

Test_ = {}

function Test_.test_host_errors_are_panics()
  temper.test("host errors are panics", function(test)
    temper.test_assertpanics(test, function() tested.hostFails(1) end, "host error 1")
    temper.test_assertpanics(test, function() tested.hostFails(2) end, "host error 2")
    temper.test_assertpanics(test, function() tested.hostFails(3) end, "host error 3")
  end)
end

function Test_.test_host_test_failure_is_no_panic()
  temper.test("host test failure is no panic", function(test)
    temper.test_assertpanics(test, function() tested.hostFailsTest() end)
  end)
end

luaunit.LuaUnit.run("--pattern", "^Test_%.", ...)
