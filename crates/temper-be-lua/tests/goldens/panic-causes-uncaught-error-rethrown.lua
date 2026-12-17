local temper = require("temper-core")

---@class panic-causes-uncaught-error-rethrown.Problem
---@field message string
---@field cause any

---@class panic-causes-uncaught-error-rethrown.Problem.type: temper.Type
local Problem = temper.error_type("panic-causes-uncaught-error-rethrown.Problem")

---@class panic-causes-uncaught-error-rethrown.NotPositive: panic-causes-uncaught-error-rethrown.Problem
---@field n integer
---@field message string

---@class panic-causes-uncaught-error-rethrown.NotPositive.type: temper.Type
---@operator call: panic-causes-uncaught-error-rethrown.NotPositive
local NotPositive = temper.type("panic-causes-uncaught-error-rethrown.NotPositive", Problem)

---@param this panic-causes-uncaught-error-rethrown.NotPositive
---@param n integer
function NotPositive.constructor(this, n)
  this.n = n
end

---@param this panic-causes-uncaught-error-rethrown.NotPositive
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

---@return integer
local function zero()
  error(NotPositive(0))
end

---@param n integer
---@return integer
local function again(n)
  ---@type integer
  local t
  local t_2, e = temper.catch(function()
    t = positive(n)
  end, NotPositive)
  if not t_2 then
    ---@type integer
    local t_1
    if not temper.catch(function()
      t_1 = zero()
    end, NotPositive) then
      error(e)
    end
    t = t_1
  end
  return t
end

---@param n integer
---@return integer
local function twice(n)
  ---@type integer
  local t
  local t_1, e = temper.catch(function()
    t = again(n)
  end, NotPositive)
  if not t_1 then
    error(e)
  end
  return t
end

temper.log("before")
twice(-1)
temper.log("after")

return {}
