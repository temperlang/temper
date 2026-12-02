local temper = require("temper-core")

---@class trailing-quest.Box
---@field label string
---@field inner trailing-quest.Box|temper.Null
---@field depth integer|temper.Null
---@field labelLength fun(self: trailing-quest.Box): integer

---@class trailing-quest.Box.type: temper.Type
---@operator call: trailing-quest.Box
local Box = temper.type("trailing-quest.Box")

---@param this trailing-quest.Box
---@param label string
---@param inner trailing-quest.Box|temper.Null
function Box.constructor(this, label, inner)
  this.label = label
  this.inner = inner
end

---@param this trailing-quest.Box
---@return integer|temper.Null
function Box.get.depth(this)
  ---@type trailing-quest.Box
  local t
  local subject = this.inner
  if temper.is_null(subject) then
    return temper.null
  else
    t = subject --[[@as trailing-quest.Box]]
  end
  return temper.int32_add(t:labelLength(), 1)
end

---@param this trailing-quest.Box
---@return integer
function Box.methods.labelLength(this)
  return temper.string_countbetween(this.label, 1, temper.string_end(this.label))
end

---@param s string
---@return integer|temper.Null
local function parse(s)
  return temper.string_toint32(s)
end

---@param a string
---@param b string
---@return integer|temper.Null
local function sum(a, b)
  ---@type integer
  local t
  local subject = parse(a)
  if temper.is_null(subject) then
    return temper.null
  else
    t = subject --[[@as integer]]
  end
  ---@type integer
  local t2
  local subject2 = parse(b)
  if temper.is_null(subject2) then
    return temper.null
  else
    t2 = subject2 --[[@as integer]]
  end
  return temper.int32_add(t, t2)
end

---@param box trailing-quest.Box|temper.Null
---@return string|temper.Null
local function innerLabel(box)
  ---@type string
  local t
  local subject2 = temper.is_null(box) and temper.null or (box --[[@as trailing-quest.Box]]).inner
  local subject = temper.is_null(subject2) and temper.null or (subject2 --[[@as trailing-quest.Box]]).label
  if temper.is_null(subject) then
    return temper.null
  else
    t = subject --[[@as string]]
  end
  return "[" .. t .. "]"
end

---@param texts string[]
---@return integer[]|temper.Null
local function firstDigits(texts)
  local out = temper.listbuilder_constructor()
  do
    local length = temper.list_length(texts)
    local i = 0
    while i < length do
      local text = temper.list_get(texts, i)
      i = temper.int32_add(i, 1)
      ---@type integer
      local t
      local subject = parse(text)
      if temper.is_null(subject) then
        return temper.null
      else
        t = subject --[[@as integer]]
      end
      temper.listbuilder_add(out, t)
    end
  end
  return temper.listbuilder_tolist(out)
end

---@param s string
---@param f fun(arg0: integer|temper.Null): integer|temper.Null
---@return string
local function applied(s, f)
  local subject = f(parse(s))
  return tostring(temper.is_null(subject) and -1 or (subject --[[@as integer]]))
end

---@param x integer|temper.Null
---@return string
local function show(x)
  return tostring(temper.is_null(x) and -1 or (x --[[@as integer]]))
end

---@param x integer|temper.Null
---@return integer|temper.Null
local function double(x)
  ---@type integer
  local t
  if temper.is_null(x) then
    return temper.null
  else
    t = x --[[@as integer]]
  end
  return temper.int32_mul(t, 2)
end

temper.log("sum: " .. show(sum("1", "2")) .. " " .. show(sum("1", "x")) .. " " .. show(sum("y", "2")))
local box = Box("outer", Box("in", temper.null))
local subject = innerLabel(box)
local subject2 = innerLabel(box.inner)
local subject3 = innerLabel(temper.null)
temper.log("inner: " .. (temper.is_null(subject) and "none" or (subject --[[@as string]])) .. " " .. (temper.is_null(subject2) and "none" or (subject2 --[[@as string]])) .. " " .. (temper.is_null(subject3) and "none" or (subject3 --[[@as string]])))
temper.log("depth: " .. show(box.depth) .. " " .. show(Box("leaf", temper.null).depth))
local subject4 = firstDigits({ "1", "2" })
temper.log("digits: " .. temper.list_length(temper.is_null(subject4) and {} or (subject4 --[=[@as integer[]]=])) .. " " .. tostring(temper.is_null(firstDigits({ "1", "z" }))))
temper.log("literal: " .. applied("4", double) .. " " .. applied("w", double))

return {}
