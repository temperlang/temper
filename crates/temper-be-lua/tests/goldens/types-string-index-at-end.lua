local temper = require("temper-core")

---@param s string
---@param i integer
---@return integer
local function codeAt(s, i)
  return temper.string_get(s, i)
end

local text = "abc"
temper.log(tostring(codeAt(text, 1)))
temper.log("before")
temper.log(tostring(codeAt(text, temper.string_end(text))))
temper.log("not reached")

return {}
