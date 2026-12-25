local temper = require("temper-core")

---@class modules.state.State
---@field id integer

---@class modules.state.State.type: temper.Type
---@operator call: modules.state.State
local State = temper.type("modules.state.State")

---@param this modules.state.State
---@param id integer
function State.constructor(this, id)
  this.id = id
end

---@class modules.state.Engine
---@field n integer

---@class modules.state.Engine.type: temper.Type
---@operator call: modules.state.Engine
local Engine = temper.type("modules.state.Engine")

---@param this modules.state.Engine
---@param n integer
function Engine.constructor(this, n)
  this.n = n
end

---@class modules.state.Parts
---@field count integer

---@class modules.state.Parts.type: temper.Type
---@operator call: modules.state.Parts
local Parts = temper.type("modules.state.Parts")

---@param this modules.state.Parts
---@param count integer
function Parts.constructor(this, count)
  this.count = count
end

---@class modules.state.Spot
---@field x integer
---@field y integer

---@class modules.state.Spot.type: temper.Type
---@operator call: modules.state.Spot
local Spot = temper.type("modules.state.Spot")

---@param this modules.state.Spot
---@param x integer
---@param y integer
function Spot.constructor(this, x, y)
  this.x = x
  this.y = y
end

---@class modules.state.Tag
---@field name string|temper.Null
---@field size integer
---@field with fun(self: modules.state.Tag, n: integer): integer

---@class modules.state.Tag.type: temper.Type
---@operator call: modules.state.Tag
local Tag = temper.type("modules.state.Tag")

---@param this modules.state.Tag
---@param name string|temper.Null
---@param size? integer|temper.Null
function Tag.constructor(this, name, size)
  if temper.is_null(size) then
    size = 1
  end
  ---@cast size integer
  this.name = name
  this.size = size
end

---@param this modules.state.Tag
---@param n integer
---@return integer
function Tag.methods.with(this, n)
  return temper.int32_add(this.size, n)
end

---@class modules.state.Both
---@field first any
---@field second any

---@class modules.state.Both.type: temper.Type
---@operator call: modules.state.Both
local Both = temper.type("modules.state.Both")

---@param this modules.state.Both
---@param first any
---@param second any
function Both.constructor(this, first, second)
  this.first = first
  this.second = second
end

local firstId = 1

return {
  State = State,
  Engine = Engine,
  Parts = Parts,
  firstId = firstId,
  Spot = Spot,
  Tag = Tag,
  Both = Both,
}
