local temper = require("temper-core")
local Ratio = require("modules/core").Ratio
local State = require("modules/state").State
local firstId = require("modules/state").firstId

---@class modules.garage.Engine

---@class modules.garage.Engine.type: temper.Type
local Engine = temper.type("modules.garage.Engine")

---@class modules.garage.Diesel: modules.garage.Engine
---@field n integer

---@class modules.garage.Diesel.type: temper.Type
---@operator call: modules.garage.Diesel
local Diesel = temper.type("modules.garage.Diesel", Engine)

---@param this modules.garage.Diesel
---@param n integer
function Diesel.constructor(this, n)
  this.n = n
end

---@param engine modules.garage.Engine
---@return string
local function kind(engine)
  if temper.instance_of(engine, Diesel) then
    return "diesel " .. (engine --[[@as modules.garage.Diesel]]).n
  else
    return "other"
  end
end

---@return string
local function garage()
  local parts = Ratio(1, 2)
  local state = State(3)
  return kind(Diesel(temper.int32_add(firstId, 1))) .. " parts " .. parts.d .. " state " .. state.id
end

return { garage = garage }
