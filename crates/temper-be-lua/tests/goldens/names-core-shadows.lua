local temper = require("temper-core")
local summary = require("core-shadows/mine").summary

---@param console integer
---@return integer
local function bump(console)
  return console + 1 > 2147483647 and console + 1 - 4294967296 or console + 1
end

temper.log(tostring(summary()))
local s = "core's string"
temper.log(s)
local xs = { 1, 2 }
temper.log(tostring(temper.list_length(xs)))
temper.log(tostring(bump(5)))

return {}
