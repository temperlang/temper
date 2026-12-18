local temper = require("temper-core")
local Regex = require("std/regex").Regex
local Match = require("std/regex").Match
local Group = require("std/regex").Group
local RegexNode = require("std/regex").RegexNode
local Or = require("std/regex").Or
local Sequence = require("std/regex").Sequence
local Repeat = require("std/regex").Repeat
local oneOrMore = require("std/regex").oneOrMore
local CodeSet = require("std/regex").CodeSet
local CodePart = require("std/regex").CodePart
local CodePoints = require("std/regex").CodePoints
local entire = require("std/regex").entire
local Capture = require("std/regex").Capture
local CodeRange = require("std/regex").CodeRange
local Begin = require("std/regex").Begin
local WordBoundary = require("std/regex").WordBoundary
local Dot = require("std/regex").Dot
local End = require("std/regex").End
local Digit = require("std/regex").Digit
local Word = require("std/regex").Word
local Space = require("std/regex").Space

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

local regex = Sequence({ oneOrMore(CodeSet({ CodePoints("ab") })), CodePoints("c") }):compiled()
local full = entire(regex.data):compiled()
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
local catcher = Sequence({ Repeat(CodePoints("a"), 1, temper.null, false), Capture("intro", Repeat(CodePoints("b"), 1, temper.null, false)), CodePoints("c"), Repeat(Or({ Capture("option1", CodePoints("d")), Capture("alphaOption2", CodePoints("e")) }), 1, temper.null, false) }):compiled()
text = "🌍aaabbceef"
local subject = catcher:find(text)
local match = temper.is_null(subject) and error("panic") or (subject --[[@as std.regex.Match]])
checkGroup(match.full)
checkGroup(temper.mapped_get(match.groups, "intro"))
checkGroup(temper.mapped_get(match.groups, "alphaOption2"))
local thing = Repeat(CodeSet({ CodeRange(97, 122) }, false), 1, temper.null, false):compiled()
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
local or_ = Or({ CodePoints("ab"), CodePoints("bc") }):compiled().data
local option1 = "ab"
local option2 = "bc"
local optionNone = "cb"
temper.log("or option 1: " .. tostring(or_:found(option1)))
temper.log("or option 2: " .. tostring(or_:found(option2)))
temper.log("or option none: " .. tostring(or_:found(optionNone)))
local begin = Sequence({ Begin, CodePoints("a") }):compiled()
local beginsWithATrue = "ab"
local beginsWithAFalse = "bab"
temper.log("begin true: " .. tostring(begin:found(beginsWithATrue)))
temper.log("begin false: " .. tostring(begin:found(beginsWithAFalse)))
local negatedBasic = entire(Sequence({ CodePoints("a"), CodeSet({ CodeRange(97, 99) }, true) }):compiled().data):compiled()
local nbTrue = "a🌍"
local nbFalse = "ac"
temper.log("negated basic true: " .. tostring(negatedBasic:found(nbTrue)))
temper.log("negated basic false: " .. tostring(negatedBasic:found(nbFalse)))
local simplerLines = "It was the best of times.\nIt was the worst of times."
local subject9 = Repeat(CodeSet({}, true), 1, temper.null, false):compiled():find(simplerLines)
local subject8 = temper.is_null(subject9) and temper.null or (subject9 --[[@as std.regex.Match]]).full
local subject7 = temper.is_null(subject8) and temper.null or (subject8 --[[@as std.regex.Group]]).value
temper.log(temper.is_null(subject7) and "-" or (subject7 --[[@as string]]))
local subject12 = Repeat(CodeSet({}, false), 1, temper.null, false):compiled():find(simplerLines)
local subject11 = temper.is_null(subject12) and temper.null or (subject12 --[[@as std.regex.Match]]).full
local subject10 = temper.is_null(subject11) and temper.null or (subject11 --[[@as std.regex.Group]]).value
temper.log(temper.is_null(subject10) and "-" or (subject10 --[[@as string]]))
local notLow = oneOrMore(CodeSet({ CodeRange(0, 47) }, true)):compiled()
local subject15 = notLow:find("-/a🌍-")
local subject14 = temper.is_null(subject15) and temper.null or (subject15 --[[@as std.regex.Match]]).full
local subject13 = temper.is_null(subject14) and temper.null or (subject14 --[[@as std.regex.Group]]).value
temper.log("not low: " .. (temper.is_null(subject13) and "-" or (subject13 --[[@as string]])))
local subject18 = Repeat(CodeSet({ CodePoints("\t"), CodePoints("\n"), CodePoints(" "), CodePoints(">") }, true), 1, temper.null, false):compiled():find("ab>c")
local subject17 = temper.is_null(subject18) and temper.null or (subject18 --[[@as std.regex.Match]]).full
local subject16 = temper.is_null(subject17) and temper.null or (subject17 --[[@as std.regex.Group]]).value
temper.log("not space or >: " .. (temper.is_null(subject16) and "-" or (subject16 --[[@as string]])))
local idStart = CodeSet({ CodeRange(97, 122), CodeRange(65, 90), CodePoints("_") }, false):compiled().data
local idContinue = Or({ idStart, CodeSet({ CodeRange(48, 57) }, false):compiled().data })
local word = Sequence({ WordBoundary, idStart, Repeat(idContinue, 0, temper.null), WordBoundary }):compiled()
local expected = "def_456"
local subject21 = word:find("123_abc " .. expected .. " ghi_789")
local subject20 = temper.is_null(subject21) and temper.null or (subject21 --[[@as std.regex.Match]]).full
local subject19 = temper.is_null(subject20) and temper.null or (subject20 --[[@as std.regex.Group]]).value
local found = temper.is_null(subject19) and "-" or (subject19 --[[@as string]])
temper.log("Found id: " .. found)
local stringToEscape = "$(*^"
local regexWithInterpolatedString = Sequence({ Dot, Repeat(CodePoints(stringToEscape), 1, temper.null, false), Dot }):compiled()
local stringToEscapeAndMore = "a" .. stringToEscape .. stringToEscape .. "b"
local subject22 = regexWithInterpolatedString:find(stringToEscapeAndMore)
local escapedMatch = temper.is_null(subject22) and error("panic") or (subject22 --[[@as std.regex.Match]])
temper.log(escapedMatch.full.value)
local subject23 = Sequence({ Dot, Capture("full", Dot) }):compiled():find("ab")
local ownFullMatch = temper.is_null(subject23) and error("panic") or (subject23 --[[@as std.regex.Match]])
local ownFull = temper.mapped_get(ownFullMatch.groups, "full").value
temper.log("Own full: " .. ownFull .. " vs " .. ownFullMatch.full.value)
local comboLines = "It was the best\nof times.\r\n\rIt was the worst of times."
do
  local list = Or({ CodePoints("\n"), Sequence({ CodePoints("\r"), Repeat(CodePoints("\n"), 0, 1, false) }) }):compiled():split(comboLines)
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
local subject26 = Sequence({ Begin, CodePoints("b") }):compiled():find(abc, afterA)
local subject25 = temper.is_null(subject26) and temper.null or (subject26 --[[@as std.regex.Match]]).full
local subject24 = temper.is_null(subject25) and temper.null or (subject25 --[[@as std.regex.Group]]).value
local caret = temper.is_null(subject24) and "-" or (subject24 --[[@as string]])
local subject29 = Sequence({ WordBoundary, CodePoints("b") }):compiled():find(abc, afterA)
local subject28 = temper.is_null(subject29) and temper.null or (subject29 --[[@as std.regex.Match]]).full
local subject27 = temper.is_null(subject28) and temper.null or (subject28 --[[@as std.regex.Group]]).value
local edge = temper.is_null(subject27) and "-" or (subject27 --[[@as string]])
local subject30 = Sequence({ CodePoints("b"), Capture("c", CodePoints("c")) }):compiled():find(abc, temper.string_next(abc, afterA))
local later = temper.is_null(subject30) and error("panic") or (subject30 --[[@as std.regex.Match]])
local laterC = temper.mapped_get(later.groups, "c")
temper.log("from 1: ^b " .. caret .. ", \\bb " .. edge)
temper.log("from 2: full at " .. at(later.full.begin) .. ", c at " .. at(laterC.begin))
local topBasic = CodeSet({ CodeRange(65520, 65535) }):compiled()
temper.log("U+FFFF: " .. tostring(topBasic:found("x￿")) .. " " .. tostring(CodePoints("￿"):found("￿")))
local subject31 = Sequence({ Capture("a", CodePoints("x")), Repeat(Capture("b", CodePoints("y")), 0, 1, false), Capture("c", CodePoints("z")) }):compiled():find("xz")
local named = temper.is_null(subject31) and error("panic") or (subject31 --[[@as std.regex.Match]])
temper.log("groups: " .. temper.listed_join(temper.mapped_keys(named.groups), ",", function(it) return it end))
showSplit(Capture("d", CodeSet({ CodeRange(48, 57) }, false)):compiled(), "a1b2c")
showSplit(Or({ Capture("x", CodePoints("-")), CodePoints(",") }):compiled(), "a-b,c")
showSplit(Repeat(CodePoints("x"), 0, temper.null, false):compiled(), "axb")
showSplit(CodePoints(","):compiled(), ",a,b,")
showSplit(CodePoints(","):compiled(), "")
showSplit(Repeat(CodePoints("x"), 0, temper.null, false):compiled(), "")
temper.log("replaced: [" .. CodePoints("a"):compiled():replace("ab", function(m) return "" end) .. "]")
local dotText = "a\rb\226\128\168c\194\133d🌍"
local dots = Repeat(Dot, 1, temper.null, false):compiled():split(dotText)
local value = "dot: " .. temper.list_length(dots) .. " " .. tostring(Sequence({ Begin, Dot, End }):compiled():found("🌍")) .. " " .. tostring(Sequence({ Begin, Dot, End }):compiled():found("\194\133")) .. " "
local subject34 = Dot:compiled():find("🌍")
local subject33 = temper.is_null(subject34) and temper.null or (subject34 --[[@as std.regex.Match]]).full
local subject32 = temper.is_null(subject33) and temper.null or (subject33 --[[@as std.regex.Group]]).value
temper.log(value .. (temper.is_null(subject32) and "-" or (subject32 --[[@as string]])))
temper.log("end: " .. tostring(Sequence({ CodePoints("a"), End }):compiled():found("a\n")) .. " " .. tostring(Sequence({ CodePoints("a"), End }):compiled():found("a")))
temper.log("digit: " .. tostring(Digit:compiled():found("٣")) .. " " .. tostring(CodeSet({ Digit }, false):compiled():found("٣")))
temper.log("word: " .. tostring(Word:compiled():found("é")) .. " " .. tostring(CodeSet({ Word }, true):compiled():found("é")))
temper.log("boundary: " .. tostring(Sequence({ CodePoints("a"), WordBoundary }):compiled():found("aπ")) .. " " .. tostring(Sequence({ WordBoundary, CodePoints("π") }):compiled():found("π")))
local spaces = "\t\n\011\012\r     \226\128\168\226\128\169  　\239\187\191"
temper.log("space: " .. tostring(Sequence({ Begin, Repeat(Space, 1, temper.null, false), End }):compiled():found(spaces)) .. " " .. tostring(Sequence({ Begin, Repeat(CodeSet({ Space }, false), 1, temper.null, false), End }):compiled():found(spaces)) .. " " .. tostring(CodeSet({ Space }, true):compiled():found(" ")))
local string_2 = "not space: " .. tostring(Space:compiled():found("\014\194\133᠎\226\128\139")) .. " "
local subject37 = Repeat(CodeSet({ Space }, true), 1, temper.null, false):compiled():find(" x　")
local subject36 = temper.is_null(subject37) and temper.null or (subject37 --[[@as std.regex.Match]]).full
local subject35 = temper.is_null(subject36) and temper.null or (subject36 --[[@as std.regex.Group]]).value
temper.log(string_2 .. (temper.is_null(subject35) and "-" or (subject35 --[[@as string]])))
local subject38 = Repeat(Or({ Capture("a", CodePoints("a")), CodePoints("b") }), 1, temper.null, false):compiled():find("ab")
local repeated = temper.is_null(subject38) and error("panic") or (subject38 --[[@as std.regex.Match]])
temper.log("repeated: " .. temper.mapped_getor(repeated.groups, "a", repeated.full).value)

return {}
