local temper = require("temper-core")

---@param listed string[]
---@param i integer
---@return string
local function at(listed, i)
  return temper.listed_get(listed, i)
end

local letters = { "a", "b", "c" }
temper.log(at(letters, 2))
temper.log("before")
temper.log(at(letters, 3))
temper.log("not reached")

return {}
