local temper = require("temper-core")
local int64_neg7 = temper.int64_constructor(-7)
local int64_5000000000 = temper.int64_constructor(1, 705032704)
local Regex = require("std/regex").Regex
local RegexNode = require("std/regex").RegexNode
local Repeat = require("std/regex").Repeat
local CodeSet = require("std/regex").CodeSet
local CodePart = require("std/regex").CodePart
local CodeRange = require("std/regex").CodeRange
local Group = require("std/regex").Group
local Match = require("std/regex").Match
local Date = require("std/temporal").Date
local parseJson = require("std/json").parseJson

---@param n integer
---@return integer|temper.Null
local function positive(n)
  if n > 0 then
    return temper.null
  end
  return n
end

---@param n integer
---@return integer
local function explode(n)
  if n > 0 then
    error("panic")
  end
  return n
end

local subject = positive(0)
local zero = temper.is_null(subject) and -1 or (subject --[[@as integer]])
local subject2 = positive(1)
local a = temper.is_null(subject2) and -1 or (subject2 --[[@as integer]])
local subject3 = temper.string_toint32("nope")
local e = temper.is_null(subject3) and -5 or (subject3 --[[@as integer]])
local subject4 = temper.string_tofloat64("x")
local f = temper.is_null(subject4) and -6.0 or (subject4 --[[@as number]])
local digits = Repeat(CodeSet({ CodeRange(48, 57) }, false), 1, temper.null, false):compiled()
local subject7 = digits:find("none")
local subject6 = temper.is_null(subject7) and temper.null or (subject7 --[[@as std.regex.Match]]).full
local subject5 = temper.is_null(subject6) and temper.null or (subject6 --[[@as std.regex.Group]]).value
local h = temper.is_null(subject5) and "no digits" or (subject5 --[[@as string]])
temper.log(zero .. " " .. a .. " " .. e .. " " .. tostring(temper.float_eq(f, -6.0)) .. " " .. h)
local subject8 = temper.string_toint64("zz")
local k = temper.is_null(subject8) and int64_neg7 or (subject8 --[[@as integer]])
local subject9 = temper.string_toint32("99999999999")
local l = temper.is_null(subject9) and -8 or (subject9 --[[@as integer]])
local subject10 = temper.float64_toint32(1e20)
local m = temper.is_null(subject10) and -9 or (subject10 --[[@as integer]])
local subject11 = temper.int64_toint32(int64_5000000000)
local n = temper.is_null(subject11) and -10 or (subject11 --[[@as integer]])
local subject13 = temper.date_fromisostring("2023-13-01")
local subject12 = temper.is_null(subject13) and temper.null or temper.date_tostring(subject13 --[[@as std.temporal.Date]])
local t = temper.is_null(subject12) and "bad date" or (subject12 --[[@as string]])
local u = temper.is_null(parseJson("[1,")) and "bad json" or "parsed"
temper.log(temper.int64_tostring(k) .. " " .. l .. " " .. m .. " " .. n .. " " .. t .. " " .. u)
temper.log("panicking")
local p = explode(1)
temper.log("after the panic " .. p)

return {}
