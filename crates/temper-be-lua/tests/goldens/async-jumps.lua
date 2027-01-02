local temper = require("temper-core")

---@param n integer
---@return temper.Promise
local function soon(n)
  local pb = temper.promisebuilder_constructor()
  local function fn()
    if n < 0 then
      temper.promisebuilder_breakpromise(pb)
    else
      temper.promisebuilder_complete(pb, temper.int32_mul(n, 2))
    end
  end
  temper.async(temper.adapt_generator_fn(fn))
  return temper.promisebuilder_promise(pb)
end

---@param n integer
local function returning(n)
  local function fn()
    ---@type integer
    local got
    ---@type integer|temper.Null
    local held = temper.null
    if not temper.pcall(function()
      held = soon(n):await()
    end) then
    end
    if temper.is_null(held) then
      temper.log("returning " .. n .. ": broken")
      return
    else
      got = held --[[@as integer]]
    end
    temper.log("returning " .. n .. ": got " .. got)
  end
  temper.async(temper.adapt_generator_fn(fn))
end

---@param n integer
local function branching(n)
  local function fn()
    ---@type integer
    local first
    if not temper.pcall(function()
      first = soon(1):await()
    end) then
      first = -1
    end
    ---@type string
    local size
    if n > first then
      temper.log("branching " .. n .. ": big")
      return
    else
      size = "small"
    end
    temper.log("branching " .. n .. ": " .. size)
  end
  temper.async(temper.adapt_generator_fn(fn))
end

---@param n integer
local function bubbling(n)
  local function fn()
    if not temper.pcall(function()
      ---@type integer
      local got
      if not temper.pcall(function()
        got = soon(n):await()
      end) then
        temper.log("bubbling " .. n .. ": broken")
        got = temper.bubble()
      end
      temper.log("bubbling " .. n .. ": got " .. got)
    end) then
      temper.log("bubbling " .. n .. ": caught")
    end
  end
  temper.async(temper.adapt_generator_fn(fn))
end

---@param n integer|temper.Null
---@return string
local function shown(n)
  if temper.is_null(n) then
    return "none"
  else
    return tostring(n --[[@as integer]])
  end
end

---@param n integer
local function panicking(n)
  local function fn()
    ---@type integer
    local t
    if not temper.pcall(function()
      t = soon(n):await()
    end) then
      temper.log("unreached")
      t = error("panic")
    end
    local got = t
    temper.log("panicking " .. n .. ": got " .. shown(got))
  end
  temper.async(temper.adapt_generator_fn(fn))
end

---@param last integer
local function summing(last)
  local function fn()
    local sum = 0
    if not temper.pcall(function()
      do
        local i = 3
        while i >= last do
          local got = soon(i):await()
          sum = temper.int32_add(sum, got)
          i = temper.int32_sub(i, 1)
        end
      end
      if sum > 11 then
        local got = soon(50):await()
        sum = temper.int32_add(sum, got)
      end
    end) then
      sum = temper.int32_unm(sum)
    end
    temper.log("summing to " .. last .. ": " .. sum)
  end
  temper.async(temper.adapt_generator_fn(fn))
end

---@class async-jumps.Meter
---@field name string
---@field total integer
---@field add fun(self: async-jumps.Meter, n: integer)

---@class async-jumps.Meter.type: temper.Type
---@operator call: async-jumps.Meter
local Meter = temper.type("async-jumps.Meter")

---@param this async-jumps.Meter
---@param name string
function Meter.constructor(this, name)
  this.name = name
  this.total = 0
end

---@param this async-jumps.Meter
---@param n integer
function Meter.methods.add(this, n)
  local function fn()
    ---@type integer
    local got
    if not temper.pcall(function()
      got = soon(n):await()
    end) then
      got = 0
    end
    this.total = temper.int32_add(this.total, got)
    temper.log(this.name .. " " .. this.total)
  end
  temper.async(temper.adapt_generator_fn(fn))
end

---@class async-jumps.Gauge
---@field level integer
---@field fill fun(self: async-jumps.Gauge, n: integer)

---@class async-jumps.Gauge.type: temper.Type
---@operator call: async-jumps.Gauge
local Gauge = temper.type("async-jumps.Gauge")

---@param this async-jumps.Gauge
---@param level integer
function Gauge.constructor(this, level)
  this.level = level
end

---@param this async-jumps.Gauge
---@param n integer
function Gauge.methods.fill(this, n)
  local function fn()
    ---@type integer
    local t
    if not temper.pcall(function()
      t = soon(n):await()
    end) then
      t = -1
    end
    this.level = t
    temper.log("gauge " .. this.level)
  end
  temper.async(temper.adapt_generator_fn(fn))
end

---@alias async-jumps.Step fun()

---@return temper.Promise
local function pause()
  return soon(1)
end

local function fn()
  local steps = { function() returning(1) end, function() returning(-1) end, function() branching(1) end, function() branching(3) end, function() bubbling(1) end, function() bubbling(-1) end, function() panicking(1) end, function() summing(1) end, function() summing(-1) end, function() Meter("meter"):add(4) end, function() Gauge(0):fill(6) end }
  local turns = 0
  do
    local i = 0
    while i < temper.list_length(steps) do
      temper.list_get(steps, i)()
      do
        local j = 0
        while j < 12 do
          ---@type integer
          local more
          if not temper.pcall(function()
            more = pause():await()
          end) then
            more = 0
          end
          turns = temper.int32_add(turns, more)
          j = temper.int32_add(j, 1)
        end
      end
      i = temper.int32_add(i, 1)
    end
  end
  temper.log("after " .. turns .. " turns")
end

temper.async(temper.adapt_generator_fn(fn))

return {}
