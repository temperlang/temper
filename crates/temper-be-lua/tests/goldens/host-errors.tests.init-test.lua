local temper = require("temper-core")
local tested = require("host-errors")["$test"]
local Queue = require("std/collections").Queue
local Match = require("std/regex").Match
local RegexNode = require("std/regex").RegexNode
local CodePoints = require("std/regex").CodePoints
local luaunit = require("luaunit")
luaunit.FAILURE_PREFIX = temper.test_failure_prefix

---@param i integer
---@return integer
local function at(i)
  return i
end

---@return integer[]
local function built()
  local lb = temper.listbuilder_constructor()
  temper.listbuilder_add(lb, 1)
  return lb
end

---@param ls integer[]
---@param i integer
---@return integer
local function read(ls, i)
  return temper.listed_get(ls, at(i))
end

---@param lb integer[]
---@param i integer
---@return integer
local function write(lb, i)
  temper.listbuilder_set(lb, at(i), 3)
  return temper.listbuilder_length(lb)
end

---@param lb integer[]
---@param i integer
---@return integer
local function insert(lb, i)
  temper.listbuilder_add(lb, 2, at(i))
  return temper.listbuilder_length(lb)
end

---@param lb integer[]
---@param i integer
---@return integer
local function removeLast(lb, i)
  at(i)
  return temper.listbuilder_removelast(lb)
end

---@param d temper.Queue
---@param i integer
---@return integer
local function removeFirst(d, i)
  at(i)
  return temper.queue_removefirst(d)
end

---@param ls integer[]
---@param i integer
---@return integer
local function sum(ls, i)
  at(i)
  return temper.listed_reduce(ls, function(a, b) return temper.int32_add(a, b) end)
end

---@param s string
---@param i integer
---@return integer
local function codeAt(s, i)
  at(i)
  return temper.string_get(s, temper.string_end(s))
end

---@param i integer
---@return string
local function replaced(i)
  at(i)
  return CodePoints("b"):compiled():replace("abc", function(match) return temper.list_get({ "x" }, i) end)
end

Test_ = {}

function Test_.test_list_read()
  temper.test("list read", function(test)
    local r = read({ 1, 2 }, 5)
    temper.test_assert(test, r ~= -1, function() return "caught" end)
  end)
end

function Test_.test_list_read_at_the_end()
  temper.test("list read at the end", function(test)
    local ls = { 1, 2 }
    local r = read(ls, temper.list_length(ls))
    temper.test_assert(test, r ~= -1, function() return "caught" end)
  end)
end

function Test_.test_negative_index()
  temper.test("negative index", function(test)
    local r = read(built(), -1)
    temper.test_assert(test, r ~= -1, function() return "caught" end)
  end)
end

function Test_.test_set()
  temper.test("set", function(test)
    local r = write(built(), 5)
    temper.test_assert(test, r ~= -1, function() return "caught" end)
  end)
end

function Test_.test_set_at_the_end()
  temper.test("set at the end", function(test)
    local lb = built()
    local r = write(lb, temper.listbuilder_length(lb))
    temper.test_assert(test, r ~= -1, function() return "caught" end)
  end)
end

function Test_.test_insert()
  temper.test("insert", function(test)
    local r = insert(built(), 5)
    temper.test_assert(test, r ~= -1, function() return "caught" end)
  end)
end

function Test_.test_insert_past_the_end()
  temper.test("insert past the end", function(test)
    local lb = built()
    local r = insert(lb, temper.int32_add(temper.listbuilder_length(lb), 1))
    temper.test_assert(test, r ~= -1, function() return "caught" end)
  end)
end

function Test_.test_insert_at_the_end_appends()
  temper.test("insert at the end appends", function(test)
    local lb = built()
    local n = insert(lb, temper.listbuilder_length(lb))
    temper.test_assert(test, n == 2 and temper.listed_get(lb, 1) == 2, function() return "didn't append" end)
  end)
end

function Test_.test_remove_last()
  temper.test("remove last", function(test)
    local r = removeLast(temper.listbuilder_constructor(), 0)
    temper.test_assert(test, r ~= -1, function() return "caught" end)
  end)
end

function Test_.test_remove_first()
  temper.test("remove first", function(test)
    local r = removeFirst(temper.queue_constructor(), 0)
    temper.test_assert(test, r ~= -1, function() return "caught" end)
  end)
end

function Test_.test_reduce()
  temper.test("reduce", function(test)
    local r = sum({}, 0)
    temper.test_assert(test, r ~= -1, function() return "caught" end)
  end)
end

function Test_.test_string_read()
  temper.test("string read", function(test)
    local r = codeAt("ab", 0)
    temper.test_assert(test, r ~= -1, function() return "caught" end)
  end)
end

function Test_.test_replace_callback()
  temper.test("replace callback", function(test)
    local r = replaced(3)
    temper.test_assert(test, r ~= "", function() return "caught" end)
  end)
end

luaunit.LuaUnit.run("--pattern", "^Test_%.", ...)
