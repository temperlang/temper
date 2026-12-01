local temper = require("temper-core")

---@param n integer
---@return integer|temper.Null
local function positive(n)
  if n <= 0 then
    return temper.null
  end
  return n
end

temper.log("before")
local subject = positive(1)
local k = temper.is_null(subject) and 0 or (subject --[[@as integer]])
if k > 0 then
  error("panic")
else
  do
    local subject2 = positive(-1)
    if temper.is_null(subject2) then
      error("panic")
    end
  end
  error("panic")
end
temper.log("after")

return {}
