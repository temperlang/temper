local temper = require("temper-core")
local Regex = require("std/regex").Regex
local Match = require("std/regex").Match
local Group = require("std/regex").Group
local RegexNode = require("std/regex").RegexNode
local CodeSet = require("std/regex").CodeSet
local Or = require("std/regex").Or
local CodePoints = require("std/regex").CodePoints
local CodePart = require("std/regex").CodePart
local Repeat = require("std/regex").Repeat
local RegexError = require("std/regex").RegexError
local Sequence = require("std/regex").Sequence
local oneOrMore = require("std/regex").oneOrMore
local entire = require("std/regex").entire
local Capture = require("std/regex").Capture
local CodeRange = require("std/regex").CodeRange
local Begin = require("std/regex").Begin
local End = require("std/regex").End
local Dot = require("std/regex").Dot
local WordBoundary = require("std/regex").WordBoundary
local Digit = require("std/regex").Digit
local Word = require("std/regex").Word
local Space = require("std/regex").Space
local optional = require("std/regex").optional
local RegexCaptureError = require("std/regex").RegexCaptureError

---@type string
local text
---@type string
local moreText
---@type string
local abc

---@param group std.regex.Group
local function checkGroup(group)
  local name = group.name
  local value = group.value
  local begin = group.begin
  local end_ = group.end_
  local size = tostring(temper.string_countbetween(text, begin, end_))
  local begin2 = tostring(temper.string_countbetween(text, 1, begin))
  temper.log("match group '" .. name .. "': '" .. value .. "' at " .. begin2 .. " size " .. size)
end

---@param index integer
---@return string
local function at(index)
  return tostring(temper.string_countbetween(abc, 1, index))
end

---@param regex std.regex.Regex
---@param text string
local function showSplit(regex, text)
  local parts = regex:split(text)
  temper.log("split " .. text .. ": " .. temper.list_length(parts) .. " [" .. temper.listed_join(parts, "|", function(it) return it end) .. "]")
end

---@param regex std.regex.Regex
---@param text string
local function showCaptures(regex, text)
  local subject = regex:find(text)
  local m = temper.is_null(subject) and error("panic") or (subject --[[@as std.regex.Match]])
  local line = "[" .. m.full.value .. "]"
  ---@param name string
  ---@param group std.regex.Group
  local function fn(name, group)
    local at = temper.string_countbetween(text, 1, group.begin)
    line = line .. " " .. name .. "=" .. group.value .. "@" .. at
  end
  temper.mapped_foreach(m.groups, fn)
  temper.log(line)
end

---@type std.regex.Regex
local regex
local t, failure = temper.catch(function()
  regex = Sequence({ oneOrMore(CodeSet({ CodePoints("ab") })), CodePoints("c") }):compiled()
end, RegexError)
if not t then
  error("panic\ncaused by: " .. tostring(failure))
end
---@type std.regex.Regex
local full
local t_1, failure2 = temper.catch(function()
  full = entire(regex.data):compiled()
end, RegexError)
if not t_1 then
  error("panic\ncaused by: " .. tostring(failure2))
end
local strings = { "abc", "ac", "bbabac", "ab", "dc", "acc", "cbc" }
do
  local length = temper.list_length(strings)
  local i = 0
  while i < length do
    local string_ = temper.list_get(strings, i)
    i = temper.int32_add(i, 1)
    temper.log("found " .. string_ .. ": " .. tostring(regex:found(string_)))
    temper.log("matches " .. string_ .. ": " .. tostring(full:found(string_)))
  end
end
local catcher = Regex(Sequence({ Repeat(CodePoints("a"), 1, temper.null, false), Capture("intro", Repeat(CodePoints("b"), 1, temper.null, false)), CodePoints("c"), Or({ Capture("option1", CodePoints("d")), Capture("alphaOption2", CodePoints("e")) }) }))
text = "🌍aaabbceef"
local subject = catcher:find(text)
local match = temper.is_null(subject) and error("panic") or (subject --[[@as std.regex.Match]])
checkGroup(match.full)
checkGroup(temper.mapped_get(match.groups, "intro"))
checkGroup(temper.mapped_get(match.groups, "alphaOption2"))
local thing = Regex(Repeat(CodeSet({ CodeRange(97, 122) }, false), 1, temper.null, false))
local multiText = "---abc---xyz---"
local subject2 = thing:find(multiText)
local first = temper.is_null(subject2) and error("panic") or (subject2 --[[@as std.regex.Match]])
local subject3 = thing:find(multiText, first.full.end_)
local second = temper.is_null(subject3) and error("panic") or (subject3 --[[@as std.regex.Match]])
temper.log("Found both " .. first.full.value .. " and " .. second.full.value .. ".")
moreText = "🌍aaabbcee🌎abcd🌏"

---@param match std.regex.Match
---@return string
local function fn(match)
  local groups = match.groups
  ---@type string
  local option1
  if not temper.catch(function()
    option1 = temper.mapped_get(groups, "option1").value
  end, temper.MissingKey) then
    option1 = ""
  end
  ---@type string
  local alphaOption2
  if not temper.catch(function()
    alphaOption2 = temper.mapped_get(groups, "alphaOption2").value
  end, temper.MissingKey) then
    alphaOption2 = ""
  end
  local begin = temper.string_countbetween(moreText, 1, match.full.begin)
  return "-" .. option1 .. alphaOption2 .. begin .. "-"
end

local replaced = catcher:replace(moreText, fn)
temper.log("replaced: " .. replaced)
local notReplaced = catcher:replace("nope", function(match) return "hi" end)
temper.log("not replaced: " .. notReplaced)
local subject6 = catcher:find("not here")
local subject5 = temper.is_null(subject6) and temper.null or (subject6 --[[@as std.regex.Match]]).full
local subject4 = temper.is_null(subject5) and temper.null or (subject5 --[[@as std.regex.Group]]).value
local noMatch = temper.is_null(subject4) and "sorry" or (subject4 --[[@as string]])
temper.log("No match says " .. noMatch)
local or_ = Regex(Or({ CodePoints("ab"), CodePoints("bc") })).data
local option1 = "ab"
local option2 = "bc"
local optionNone = "cb"
---@type boolean
local t
local t_1, failure3 = temper.catch(function()
  t = or_:found(option1)
end, RegexError)
if not t_1 then
  error("panic\ncaused by: " .. tostring(failure3))
end
temper.log("or option 1: " .. tostring(t))
---@type boolean
local t_2
local t_3, failure4 = temper.catch(function()
  t_2 = or_:found(option2)
end, RegexError)
if not t_3 then
  error("panic\ncaused by: " .. tostring(failure4))
end
temper.log("or option 2: " .. tostring(t_2))
---@type boolean
local t_4
local t_5, failure5 = temper.catch(function()
  t_4 = or_:found(optionNone)
end, RegexError)
if not t_5 then
  error("panic\ncaused by: " .. tostring(failure5))
end
temper.log("or option none: " .. tostring(t_4))
local begin = Regex(Sequence({ Begin, CodePoints("a") }))
local beginsWithATrue = "ab"
local beginsWithAFalse = "bab"
temper.log("begin true: " .. tostring(begin:found(beginsWithATrue)))
temper.log("begin false: " .. tostring(begin:found(beginsWithAFalse)))
---@type std.regex.Regex
local negatedBasic
local t_6, failure6 = temper.catch(function()
  negatedBasic = entire(Regex(Sequence({ CodePoints("a"), CodeSet({ CodeRange(97, 99) }, true) })).data):compiled()
end, RegexError)
if not t_6 then
  error("panic\ncaused by: " .. tostring(failure6))
end
local nbTrue = "a🌍"
local nbFalse = "ac"
temper.log("negated basic true: " .. tostring(negatedBasic:found(nbTrue)))
temper.log("negated basic false: " .. tostring(negatedBasic:found(nbFalse)))
local simplerLines = "It was the best of times.\nIt was the worst of times."
local subject9 = Regex(Repeat(CodeSet({}, true), 1, temper.null, false)):find(simplerLines)
local subject8 = temper.is_null(subject9) and temper.null or (subject9 --[[@as std.regex.Match]]).full
local subject7 = temper.is_null(subject8) and temper.null or (subject8 --[[@as std.regex.Group]]).value
temper.log(temper.is_null(subject7) and "-" or (subject7 --[[@as string]]))
local subject12 = Regex(Repeat(CodeSet({}, false), 1, temper.null, false)):find(simplerLines)
local subject11 = temper.is_null(subject12) and temper.null or (subject12 --[[@as std.regex.Match]]).full
local subject10 = temper.is_null(subject11) and temper.null or (subject11 --[[@as std.regex.Group]]).value
temper.log(temper.is_null(subject10) and "-" or (subject10 --[[@as string]]))
local anyCode = CodeSet({}, true)
---@type std.regex.Regex
local oneCode
local t_7, failure7 = temper.catch(function()
  oneCode = entire(anyCode):compiled()
end, RegexError)
if not t_7 then
  error("panic\ncaused by: " .. tostring(failure7))
end
---@type std.regex.Regex
local twoCodes
local t_8, failure8 = temper.catch(function()
  twoCodes = entire(Repeat(anyCode, 2, 2)):compiled()
end, RegexError)
if not t_8 then
  error("panic\ncaused by: " .. tostring(failure8))
end
---@type std.regex.Regex
local twoBasic
local t_9, failure9 = temper.catch(function()
  twoBasic = entire(Repeat(CodeSet({ CodeRange(0, 65535) }), 2, 2)):compiled()
end, RegexError)
if not t_9 then
  error("panic\ncaused by: " .. tostring(failure9))
end
temper.log("any: " .. tostring(Regex(Sequence({ Begin, CodeSet({}, true), End })):found("🌍")) .. " " .. tostring(oneCode:found("🌍")) .. " " .. tostring(twoCodes:found("🌍")) .. " " .. tostring(twoCodes:found("a🌍")))
temper.log("halves: " .. tostring(Regex(Sequence({ Begin, Repeat(Dot, 2, 2, false), End })):found("🌍")) .. " " .. tostring(twoBasic:found("🌍")) .. " " .. tostring(twoBasic:found("ab")))
---@type std.regex.Regex
local notLow
local t_10, failure10 = temper.catch(function()
  notLow = oneOrMore(CodeSet({ CodeRange(0, 47) }, true)):compiled()
end, RegexError)
if not t_10 then
  error("panic\ncaused by: " .. tostring(failure10))
end
local subject15 = notLow:find("-/a🌍-")
local subject14 = temper.is_null(subject15) and temper.null or (subject15 --[[@as std.regex.Match]]).full
local subject13 = temper.is_null(subject14) and temper.null or (subject14 --[[@as std.regex.Group]]).value
temper.log("not low: " .. (temper.is_null(subject13) and "-" or (subject13 --[[@as string]])))
local subject18 = Regex(Repeat(CodeSet({ CodePoints("\t"), CodePoints("\n"), CodePoints(" "), CodePoints(">") }, true), 1, temper.null, false)):find("ab>c")
local subject17 = temper.is_null(subject18) and temper.null or (subject18 --[[@as std.regex.Match]]).full
local subject16 = temper.is_null(subject17) and temper.null or (subject17 --[[@as std.regex.Group]]).value
temper.log("not space or >: " .. (temper.is_null(subject16) and "-" or (subject16 --[[@as string]])))
local idStart = Regex(CodeSet({ CodeRange(97, 122), CodeRange(65, 90), CodePoints("_") }, false)).data
local idContinue = Or({ idStart, Regex(CodeSet({ CodeRange(48, 57) }, false)).data })
---@type std.regex.Regex
local word
local t_11, failure11 = temper.catch(function()
  word = Sequence({ WordBoundary, idStart, Repeat(idContinue, 0, temper.null), WordBoundary }):compiled()
end, RegexError)
if not t_11 then
  error("panic\ncaused by: " .. tostring(failure11))
end
local expected = "def_456"
local subject21 = word:find("123_abc " .. expected .. " ghi_789")
local subject20 = temper.is_null(subject21) and temper.null or (subject21 --[[@as std.regex.Match]]).full
local subject19 = temper.is_null(subject20) and temper.null or (subject20 --[[@as std.regex.Group]]).value
local found = temper.is_null(subject19) and "-" or (subject19 --[[@as string]])
temper.log("Found id: " .. found)
local stringToEscape = "$(*^"
local regexWithInterpolatedString = Regex(Sequence({ Dot, Repeat(CodePoints(stringToEscape), 1, temper.null, false), Dot }))
local stringToEscapeAndMore = "a" .. stringToEscape .. stringToEscape .. "b"
local subject22 = regexWithInterpolatedString:find(stringToEscapeAndMore)
local escapedMatch = temper.is_null(subject22) and error("panic") or (subject22 --[[@as std.regex.Match]])
temper.log(escapedMatch.full.value)
local subject23 = Regex(Sequence({ Dot, Capture("full", Dot) })):find("ab")
local ownFullMatch = temper.is_null(subject23) and error("panic") or (subject23 --[[@as std.regex.Match]])
local ownFull = temper.mapped_get(ownFullMatch.groups, "full").value
temper.log("Own full: " .. ownFull .. " vs " .. ownFullMatch.full.value)
local comboLines = "It was the best\nof times.\r\n\rIt was the worst of times."
do
  local list = Regex(Or({ CodePoints("\n"), Sequence({ CodePoints("\r"), Repeat(CodePoints("\n"), 0, 1, false) }) })):split(comboLines)
  local length2 = temper.list_length(list)
  local i2 = 0
  while i2 < length2 do
    local line = temper.list_get(list, i2)
    i2 = temper.int32_add(i2, 1)
    temper.log(line .. ";")
  end
end
abc = "abcbc"
local afterA = temper.string_next(abc, 1)
local subject26 = Regex(Sequence({ Begin, CodePoints("b") })):find(abc, afterA)
local subject25 = temper.is_null(subject26) and temper.null or (subject26 --[[@as std.regex.Match]]).full
local subject24 = temper.is_null(subject25) and temper.null or (subject25 --[[@as std.regex.Group]]).value
local caret = temper.is_null(subject24) and "-" or (subject24 --[[@as string]])
local subject29 = Regex(Sequence({ WordBoundary, CodePoints("b") })):find(abc, afterA)
local subject28 = temper.is_null(subject29) and temper.null or (subject29 --[[@as std.regex.Match]]).full
local subject27 = temper.is_null(subject28) and temper.null or (subject28 --[[@as std.regex.Group]]).value
local edge = temper.is_null(subject27) and "-" or (subject27 --[[@as string]])
local subject30 = Regex(Sequence({ CodePoints("b"), Capture("c", CodePoints("c")) })):find(abc, temper.string_next(abc, afterA))
local later = temper.is_null(subject30) and error("panic") or (subject30 --[[@as std.regex.Match]])
local laterC = temper.mapped_get(later.groups, "c")
temper.log("from 1: ^b " .. caret .. ", \\bb " .. edge)
temper.log("from 2: full at " .. at(later.full.begin) .. ", c at " .. at(laterC.begin))
---@type std.regex.Regex
local topBasic
local t_12, failure12 = temper.catch(function()
  topBasic = CodeSet({ CodeRange(65520, 65535) }):compiled()
end, RegexError)
if not t_12 then
  error("panic\ncaused by: " .. tostring(failure12))
end
---@type boolean
local ffff
local t_13, failure13 = temper.catch(function()
  ffff = CodePoints("￿"):found("￿")
end, RegexError)
if not t_13 then
  error("panic\ncaused by: " .. tostring(failure13))
end
temper.log("U+FFFF: " .. tostring(topBasic:found("x￿")) .. " " .. tostring(ffff))
local subject31 = Regex(Sequence({ Capture("a", CodePoints("x")), Repeat(Capture("b", CodePoints("y")), 0, 1, false), Capture("c", CodePoints("z")) })):find("xz")
local named = temper.is_null(subject31) and error("panic") or (subject31 --[[@as std.regex.Match]])
temper.log("groups: " .. temper.listed_join(temper.mapped_keys(named.groups), ",", function(it) return it end))
showSplit(Regex(Capture("d", CodeSet({ CodeRange(48, 57) }, false))), "a1b2c")
showSplit(Regex(Or({ Capture("x", CodePoints("-")), CodePoints(",") })), "a-b,c")
showSplit(Regex(Repeat(CodePoints("x"), 0, temper.null, false)), "axb")
showSplit(Regex(CodePoints(",")), ",a,b,")
showSplit(Regex(CodePoints(",")), "")
showSplit(Regex(Repeat(CodePoints("x"), 0, temper.null, false)), "")
temper.log("replaced: [" .. Regex(CodePoints("a")):replace("ab", function(m) return "" end) .. "]")
local dotText = "a\rb\226\128\168c\194\133d🌍"
local dots = Regex(Repeat(Dot, 1, temper.null, false)):split(dotText)
local value = "dot: " .. temper.list_length(dots) .. " " .. tostring(Regex(Sequence({ Begin, Dot, End })):found("🌍")) .. " " .. tostring(Regex(Sequence({ Begin, Dot, End })):found("\194\133")) .. " "
local subject34 = Regex(Dot):find("🌍")
local subject33 = temper.is_null(subject34) and temper.null or (subject34 --[[@as std.regex.Match]]).full
local subject32 = temper.is_null(subject33) and temper.null or (subject33 --[[@as std.regex.Group]]).value
temper.log(value .. (temper.is_null(subject32) and "-" or (subject32 --[[@as string]])))
temper.log("end: " .. tostring(Regex(Sequence({ CodePoints("a"), End })):found("a\n")) .. " " .. tostring(Regex(Sequence({ CodePoints("a"), End })):found("a")))
temper.log("digit: " .. tostring(Regex(Digit):found("٣")) .. " " .. tostring(Regex(CodeSet({ Digit }, false)):found("٣")))
temper.log("word: " .. tostring(Regex(Word):found("é")) .. " " .. tostring(Regex(CodeSet({ Word }, true)):found("é")))
temper.log("boundary: " .. tostring(Regex(Sequence({ CodePoints("a"), WordBoundary })):found("aπ")) .. " " .. tostring(Regex(Sequence({ WordBoundary, CodePoints("π") })):found("π")))
local spaces = "\t\n\011\012\r     \226\128\168\226\128\169  　\239\187\191"
temper.log("space: " .. tostring(Regex(Sequence({ Begin, Repeat(Space, 1, temper.null, false), End })):found(spaces)) .. " " .. tostring(Regex(Sequence({ Begin, Repeat(CodeSet({ Space }, false), 1, temper.null, false), End })):found(spaces)) .. " " .. tostring(Regex(CodeSet({ Space }, true)):found(" ")))
local string_2 = "not space: " .. tostring(Regex(Space):found("\014\194\133᠎\226\128\139")) .. " "
local subject37 = Regex(Repeat(CodeSet({ Space }, true), 1, temper.null, false)):find(" x　")
local subject36 = temper.is_null(subject37) and temper.null or (subject37 --[[@as std.regex.Match]]).full
local subject35 = temper.is_null(subject36) and temper.null or (subject36 --[[@as std.regex.Group]]).value
temper.log(string_2 .. (temper.is_null(subject35) and "-" or (subject35 --[[@as string]])))
showCaptures(Regex(Repeat(Capture("a", Repeat(CodePoints("a"), 1, temper.null, false)), 0, temper.null, false)), "aab")
showCaptures(Regex(Repeat(Repeat(CodePoints("a"), 0, 1, false), 0, temper.null, false)), "aab")
showCaptures(Regex(Repeat(Capture("a", CodePoints("ab")), 1, temper.null, false)), "ababx")
showCaptures(Regex(Repeat(Sequence({ Capture("a", CodePoints("a")), Capture("b", CodePoints("b")) }), 1, temper.null, false)), "abab")
showCaptures(Regex(Repeat(Capture("a", CodePoints("a")), 0, 1, false)), "b")
showCaptures(Regex(Repeat(Capture("a", CodePoints("a")), 0, 1, false)), "a")
showCaptures(Regex(Repeat(Sequence({ Capture("key", Repeat(CodeSet({ CodeRange(97, 122) }, false), 1, temper.null, false)), CodePoints("="), Capture("value", Repeat(CodeSet({ CodeRange(48, 57) }, false), 1, temper.null, false)), CodePoints(";") }), 0, temper.null, false)), "x=1;yy=22;")
showCaptures(Regex(Repeat(Sequence({ Repeat(Capture("a", CodePoints("a")), 1, temper.null, false), CodePoints("c") }), 1, temper.null, false)), "aacac")
showCaptures(Regex(Repeat(Capture("outer", Sequence({ Repeat(Capture("inner", CodeSet({ CodeRange(48, 57) }, false)), 1, temper.null, false), CodePoints(",") })), 1, temper.null, false)), "1,23,")
showSplit(Regex(Repeat(Sequence({ CodePoints("-"), Capture("d", CodeSet({ CodeRange(48, 57) }, false)) }), 1, temper.null, false)), "a-1-2b-3c")
local a = CodePoints("a")
local b = CodePoints("b")
local rejected = { Repeat(Capture("a", optional(a)), 0, temper.null), oneOrMore(Capture("a", Or({ a, optional(b) }))), oneOrMore(Or({ Capture("a", a), b })), oneOrMore(Capture("a", Or({ a, Capture("b", b) }))), oneOrMore(Sequence({ CodePoints("x"), optional(Capture("a", a)) })) }
do
  local length3 = temper.list_length(rejected)
  local i3 = 0
  while i3 < length3 do
    local node = temper.list_get(rejected, i3)
    i3 = temper.int32_add(i3, 1)
    ---@type string
    local problem
    local t_14, e = temper.catch(function()
      node:compiled()
      problem = "compiled"
    end, RegexError)
    if not t_14 then
      problem = temper.instance_of(e, RegexCaptureError) and (e --[[@as std.regex.RegexCaptureError]]).problem or "other"
    end
    temper.log("rejected: " .. problem)
  end
end

return {}
