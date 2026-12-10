local temper = require("temper-core")

local i = 0
while i < 2 do
  local x = i
  temper.log(tostring(x))
  i = i + 1 > 2147483647 and i + 1 - 4294967296 or i + 1
end

return {}
