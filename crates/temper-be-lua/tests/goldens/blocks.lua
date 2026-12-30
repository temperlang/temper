local temper = require("temper-core")

---@return integer
local function helper()
  return 1
end

---@return integer
local function shadowed()
  local t = 0
  do
    local helper2 = 5
    t = temper.int32_add(t, helper2)
  end
  return temper.int32_add(t, helper())
end

---@return string
local function redeclared()
  local s = ""
  do
    local x = 1
    s = s .. temper.int32_add(x, 1)
  end
  do
    local x = "a"
    s = s .. x .. "b"
  end
  return s
end

---@param n integer
---@return integer
local function scoped(n)
  local t = 0
  do
    local doubled = temper.int32_mul(n, 2)
    t = temper.int32_add(t, doubled)
  end
  do
    local i = 0
    while i < n do
      t = temper.int32_add(t, i)
      i = temper.int32_add(i, 1)
    end
  end
  t = temper.int32_add(t, 1)
  return t
end

---@return integer[]
local function counts()
  return { 1, 2, 3 }
end

---@return integer
local function held()
  local t = 0
  do
    local list = counts()
    local length = temper.list_length(list)
    local i = 0
    while i < length do
      local c = temper.list_get(list, i)
      i = temper.int32_add(i, 1)
      t = temper.int32_add(t, c)
    end
  end
  do
    local b = temper.listbuilder_constructor()
    while temper.listbuilder_length(b) < 3 do
      t = temper.int32_add(t, 1)
      temper.listbuilder_add(b, t)
    end
  end
  do
    local list = counts()
    local length = temper.list_length(list)
    local i = 0
    while i < length do
      local jump
      repeat
        local c = temper.list_get(list, i)
        i = temper.int32_add(i, 1)
        do
          local list2 = counts()
          local length2 = temper.list_length(list2)
          local i2 = 0
          while i2 < length2 do
            local d = temper.list_get(list2, i2)
            i2 = temper.int32_add(i2, 1)
            if d > c then
              jump = "continue"
              break
            end
            if c == 3 then
              jump = "break"
              break
            end
            t = temper.int32_add(t, d)
          end
          if jump then
            break
          end
        end
      until true
      if jump == "break" then
        break
      end
    end
  end
  return t
end

---@param n integer
---@return integer
local function chain(n)
  ---@type integer
  local d
  if n == 0 then
    d = 10
  elseif n == 1 then
    d = 11
  else
    d = 12
  end
  return temper.int32_add(d, n)
end

---@param n integer
---@return integer
local function again(n)
  ---@type integer
  local d
  if n > 0 then
    d = n
  else
    d = temper.int32_unm(n)
  end
  d = temper.int32_add(d, 1)
  return d
end

---@param n integer
---@return integer
local function partial(n)
  local total = 0
  ---@type integer
  local d
  if n > 0 then
    d = n
    total = temper.int32_add(total, d)
  else
    temper.log("none")
  end
  return total
end

---@param n integer
---@return integer
local function unset(n)
  ---@type integer
  local d
  if n > 0 then
    d = temper.int32_mul(n, 2)
  else
    temper.log("unset")
  end
  return n
end

temper.log("shadowed " .. shadowed())
temper.log("redeclared " .. redeclared())
temper.log("scoped " .. scoped(3))
temper.log("held " .. held())
temper.log("chain " .. chain(0) .. " " .. chain(1) .. " " .. chain(2))
temper.log("again " .. again(2) .. " " .. again(-3))
temper.log("partial " .. partial(2) .. " " .. partial(0))
temper.log("unset " .. unset(3) .. " " .. unset(0))

return {}
