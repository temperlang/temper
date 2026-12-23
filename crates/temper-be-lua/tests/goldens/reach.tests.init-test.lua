local temper = require("temper-core")
local tested = require("reach")["$test"]
local luaunit = require("luaunit")
luaunit.FAILURE_PREFIX = temper.test_failure_prefix

---@type integer
local testFactor
---@type integer
local testCount

---@class reach.TestShape
---@field area fun(self: reach.TestShape): integer

---@class reach.TestShape.type: temper.Type
local TestShape = temper.type("reach.TestShape")

---@class reach.TestSquare: reach.TestShape
---@field side integer
---@field area fun(self: reach.TestSquare): integer

---@class reach.TestSquare.type: temper.Type
---@operator call: reach.TestSquare
local TestSquare = temper.type("reach.TestSquare", TestShape)

---@param this reach.TestSquare
---@param side integer
function TestSquare.constructor(this, side)
  this.side = side
end

---@param this reach.TestSquare
---@return integer
function TestSquare.methods.area(this)
  return temper.int32_mul(this.side, this.side)
end

---@param n integer
---@return integer
local function forTests(n)
  return temper.int32_mul(n, testFactor)
end

---@param shape reach.TestShape
local function addArea(shape)
  testCount = temper.int32_add(testCount, shape:area())
end

---@class reach.TestPair
---@field n integer
---@field twice integer

---@class reach.TestPair.type: temper.Type
---@operator call: reach.TestPair
local TestPair = temper.type("reach.TestPair")

---@param this reach.TestPair
---@param n integer
---@param twice? integer|temper.Null
function TestPair.constructor(this, n, twice)
  if temper.is_null(twice) then
    twice = temper.int32_mul(n, 2)
  end
  ---@cast twice integer
  this.n = n
  this.twice = twice
end

testFactor = temper.int32_mul(tested.base, 2)
testCount = 0
local testPairs = { TestPair(1, 2), TestPair(3) }
local testPairGroups = { testPairs, { TestPair(-4, -8) } }

Test_ = {}

function Test_.test_test_parts()
  temper.test("test parts", function(test)
    local shape = TestSquare(forTests(2))
    addArea(shape)
    testCount = temper.int32_add(testCount, shape:area())
    do
      local actual = testCount
      local expected = 32
      temper.test_assert(test, actual == expected, function() return "expected testCount == (" .. expected .. ") not (" .. actual .. ")" end)
    end
    do
      local actual = tested.checked
      local expected = 3
      temper.test_assert(test, actual == expected, function() return "expected checked == (" .. expected .. ") not (" .. actual .. ")" end)
    end
    do
      local actual = tested.shownCount__get()
      local expected = 2
      temper.test_assert(test, actual == expected, function() return "expected shownCount == (" .. expected .. ") not (" .. actual .. ")" end)
    end
    tested.shownCount__set(0)
    tested.shown(0)
    do
      local actual = tested.shownCount__get()
      local expected = 1
      temper.test_assert(test, actual == expected, function() return "expected shownCount == (" .. expected .. ") not (" .. actual .. ")" end)
    end
    local pairs_ = 0
    do
      local length = temper.list_length(testPairGroups)
      local i = 0
      while i < length do
        local group = temper.list_get(testPairGroups, i)
        i = temper.int32_add(i, 1)
        do
          local length2 = temper.list_length(group)
          local i2 = 0
          while i2 < length2 do
            local pair = temper.list_get(group, i2)
            i2 = temper.int32_add(i2, 1)
            do
              local actual = pair.twice
              local expected = temper.int32_mul(pair.n, 2)
              temper.test_assert(test, actual == expected, function() return "expected pair.twice == (" .. expected .. ") not (" .. actual .. ")" end)
            end
            pairs_ = temper.int32_add(pairs_, 1)
          end
        end
      end
    end
    do
      local actual = pairs_
      local expected = 3
      temper.test_assert(test, actual == expected, function() return "expected pairs == (" .. expected .. ") not (" .. actual .. ")" end)
    end
  end)
end

luaunit.LuaUnit.run("--pattern", "^Test_%.", ...)
