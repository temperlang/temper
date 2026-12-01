local temper = require("temper-core")
local Date = require("std/temporal").Date

---@param year integer
---@param month integer
---@param day integer
---@return std.temporal.Date
local function date(year, month, day)
  do
    local subject = temper.date_fromymd(year, month, day)
    if temper.is_null(subject) then
      error("panic")
    else
      return subject --[[@as std.temporal.Date]]
    end
  end
end

---@param year integer
---@param month integer
---@param day integer
---@return string
local function check(year, month, day)
  do
    local subject2 = temper.date_fromymd(year, month, day)
    local subject = temper.is_null(subject2) and temper.null or temper.date_tostring(subject2 --[[@as std.temporal.Date]])
    if temper.is_null(subject) then
      return "none"
    else
      return subject --[[@as string]]
    end
  end
end

local d = date(2023, 6, 29)
temper.log("year    = " .. temper.date_year(d) .. "\nmonth   = " .. temper.date_month(d) .. "\nday     = " .. temper.date_day(d) .. "\nweekday = " .. temper.date_dayofweek(d))
temper.log("ISO 8601: " .. temper.date_tostring(d))
local yonksAgo = date(12, 11, 10)
temper.log("ISO 8601 yonks: " .. temper.date_tostring(yonksAgo))
temper.log("yonksAgo.year = " .. temper.date_year(yonksAgo))
do
  local list = { 1700, 1800, 1900, 2000, 2100, 2400 }
  local length = temper.list_length(list)
  local i = 0
  while i < length do
    local y = temper.list_get(list, i)
    i = temper.int32_add(i, 1)
    temper.log(y .. ": Jan 1 weekday " .. temper.date_dayofweek(date(y, 1, 1)) .. ", Mar 1 weekday " .. temper.date_dayofweek(date(y, 3, 1)))
  end
end
temper.log(check(2024, 2, 29) .. " " .. check(2023, 2, 29) .. " " .. check(1900, 2, 29) .. " " .. check(2023, 4, 31) .. " " .. check(2023, 13, 1) .. " " .. check(2023, 0, 1) .. " " .. check(2023, 1, 0) .. " " .. check(2023, 12, 31))
temper.date_today()
local start = date(2010, 3, 21)
local firstYears = temper.date_yearsbetween(start, date(2012, 3, 20))
temper.log("First years between: " .. firstYears)
local secondYears = temper.date_yearsbetween(start, date(2012, 3, 21))
temper.log("Second years between: " .. secondYears)
local subject = temper.date_fromisostring("1596-03-31")
local rdc = temper.is_null(subject) and error("panic") or (subject --[[@as std.temporal.Date]])
temper.log("Happy birthday, René: day=" .. temper.date_day(rdc) .. ", month=" .. temper.date_month(rdc) .. ", year=" .. temper.date_year(rdc))

return {}
