local temper = require("temper-core")
local NetRequest = require("std/net").NetRequest
local NetResponse = require("std/net").NetResponse

---@type string
local url

url = "http://127.0.0.1:" .. 28461

local function fn()
  local req = NetRequest(url)
  req:post("[]", "application/json")
  local resp = req:send():await()
  if temper.is_null(resp) then
    temper.log("failed")
  elseif temper.netresponse_status(resp --[[@as temper.NetResponse]]) == 200 then
    local subject = temper.netresponse_bodycontent(resp --[[@as temper.NetResponse]]):await()
    local body = temper.is_null(subject) and "missing" or (subject --[[@as string]])
    temper.log("Thanks, server.  I got " .. body .. ".")
  else
    temper.log("HTTP status was not 200: " .. temper.netresponse_status(resp --[[@as temper.NetResponse]]) .. "!")
  end
end

temper.async(temper.adapt_generator_fn(fn))

return {}
