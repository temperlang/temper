local temper = require("temper-core")

---@class panic-causes-uncaught-error.Problem
---@field message string
---@field cause any

---@class panic-causes-uncaught-error.Problem.type: temper.Type
local Problem = temper.error_type("panic-causes-uncaught-error.Problem")

---@class panic-causes-uncaught-error.NotPositive: panic-causes-uncaught-error.Problem
---@field n integer
---@field message string

---@class panic-causes-uncaught-error.NotPositive.type: temper.Type
---@operator call: panic-causes-uncaught-error.NotPositive
local NotPositive = temper.type("panic-causes-uncaught-error.NotPositive", Problem)

---@param this panic-causes-uncaught-error.NotPositive
---@param n integer
function NotPositive.constructor(this, n)
  this.n = n
end

---@param this panic-causes-uncaught-error.NotPositive
---@return string
function NotPositive.get.message(this)
  return "not positive (n: " .. this.n .. ")"
end

---@param n integer
---@return integer
local function positive(n)
  if n <= 0 then
    error(NotPositive(n))
  end
  return n
end

temper.log("before")
positive(-1)
temper.log("after")

return {}
