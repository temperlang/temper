local temper = require("temper-core")

---@class panic-causes-panic-in-orelse-whose-body-throws-and-jumps.Problem
---@field message string
---@field cause any

---@class panic-causes-panic-in-orelse-whose-body-throws-and-jumps.Problem.type: temper.Type
local Problem = temper.error_type("panic-causes-panic-in-orelse-whose-body-throws-and-jumps.Problem")

---@class panic-causes-panic-in-orelse-whose-body-throws-and-jumps.NotPositive: panic-causes-panic-in-orelse-whose-body-throws-and-jumps.Problem
---@field n integer
---@field message string

---@class panic-causes-panic-in-orelse-whose-body-throws-and-jumps.NotPositive.type: temper.Type
---@operator call: panic-causes-panic-in-orelse-whose-body-throws-and-jumps.NotPositive
local NotPositive = temper.type("panic-causes-panic-in-orelse-whose-body-throws-and-jumps.NotPositive", Problem)

---@param this panic-causes-panic-in-orelse-whose-body-throws-and-jumps.NotPositive
---@param n integer
function NotPositive.constructor(this, n)
  this.n = n
end

---@param this panic-causes-panic-in-orelse-whose-body-throws-and-jumps.NotPositive
---@return string
function NotPositive.get.message(this)
  return "not positive (n: " .. this.n .. ")"
end

---@param n integer
---@return integer
local function noisy(n)
  temper.log("made " .. n)
  return n
end

---@param ns integer[]
---@return integer
local function first(ns)
  local found = 0
  do
    local i = 0
    while i < temper.list_length(ns) do
      local n = temper.list_get(ns, i)
      local t, t_1, t_2 = temper.catch(function()
        if n <= 0 then
          error(NotPositive(noisy(n)))
        end
        if found > 0 then
          return "break", "flow"
        end
        found = n
      end, NotPositive)
      if not t then
        local failure = t_1
        error("panic\ncaused by: " .. tostring(failure))
      elseif t_1 == "break" then
        break
      end
      i = temper.int32_add(i, 1)
    end
  end
  return found
end

temper.log("before")
temper.log("after " .. first({ 1, -2 }))

return {}
