local temper = require("temper-core")
local NetResponse = require("std/net").NetResponse
local NetRequest = require("std/net").NetRequest

---@type string
local url

url = "http://127.0.0.1:" .. 28461 .. "/missing"

local function fn()
  local resp = NetRequest(url):send():await()
  if temper.is_null(resp) then
    print("no response")
  else
    print("status " .. temper.netresponse_status(resp --[[@as temper.NetResponse]]))
    local subject = temper.netresponse_bodycontent(resp --[[@as temper.NetResponse]]):await()
    local body = temper.is_null(subject) and "missing" or (subject --[[@as string]])
    print("body " .. body)
  end
  local none = NetRequest("http://127.0.0.1:1/"):send():await()
  print(temper.is_null(none) and "no response from port 1" or "port 1 answered")
end

temper.async(temper.adapt_generator_fn(fn))

return {}
