local temper = require("temper-core")
local tested = require("testing")["$test"]
local luaunit = require("luaunit")
luaunit.FAILURE_PREFIX = temper.test_failure_prefix

local runs = 0
local base = 10

Test_ = {}

function Test_.test_twice_works()
  temper.test("twice works", function(test)
    local x = tested.twice(2)
    runs = temper.int32_add(runs + x < -2147483648 and runs + x + 4294967296 or (runs + x > 2147483647 and runs + x - 4294967296 or runs + x), base)
  end)
end

function Test_.test_names_punctuation_quotes_and_n_code()
  temper.test("names: punctuation, 'quotes', and ünïcode", function(t)
    tested.twice(runs)
    local step = tested.twice
    runs = tested.stepped(step, runs)
  end)
end

function Test_.test_locals_a_test_assigns()
  temper.test("locals a test assigns", function(test)
    local n = 0
    do
      local i = 0
      while i < 3 do
        n = temper.int32_add(n, tested.twice(i))
        i = i + 1 > 2147483647 and i + 1 - 4294967296 or i + 1
      end
    end
    runs = n
  end)
end

luaunit.LuaUnit.run("--pattern", "^Test_%.", ...)
