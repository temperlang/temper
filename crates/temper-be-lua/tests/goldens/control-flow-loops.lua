local temper = require("temper-core")

do
  local i = 0
  while i < 5 do
    repeat
      if i == 1 or i == 3 then
        i = i + 1 > 2147483647 and i + 1 - 4294967296 or i + 1
        break
      end
      temper.log(tostring(i))
      i = i + 1 > 2147483647 and i + 1 - 4294967296 or i + 1
    until true
  end
end
do
  local i2 = 0
  while i2 < 5 do
    if i2 == 3 then
      break
    end
    temper.log(tostring(i2))
    i2 = i2 + 1 > 2147483647 and i2 + 1 - 4294967296 or i2 + 1
  end
end
local n = 0
do
  local i3 = 0
  while i3 < 4 do
    local jump
    repeat
      local str = "row " .. i3 .. " ="
      local j = 0
      while true do
        local t = n
        n = t + 1 > 2147483647 and t + 1 - 4294967296 or t + 1
        str = str .. " " .. t
        if i3 <= j then
          temper.log(str)
          i3 = i3 + 1 > 2147483647 and i3 + 1 - 4294967296 or i3 + 1
          jump = "continue"
          break
        end
        j = j + 1 > 2147483647 and j + 1 - 4294967296 or j + 1
      end
      if jump then
        break
      end
    until true
  end
end
local prime = 1
do
  local i4 = 0
  while i4 < 25 do
    local jump2
    repeat
      do
        local j2 = 0
        while j2 < 25 do
          local jump3
          repeat
            do
              local k = 0
              while k < 25 do
                repeat
                  prime = prime + 1 > 2147483647 and prime + 1 - 4294967296 or prime + 1
                  if prime ~= 2 and temper.int32_mod(prime, 2) == 0 then
                    i4 = i4 + 1 > 2147483647 and i4 + 1 - 4294967296 or i4 + 1
                    jump2 = "continue"
                    break
                  end
                  if prime ~= 3 and temper.int32_mod(prime, 3) == 0 then
                    j2 = j2 + 1 > 2147483647 and j2 + 1 - 4294967296 or j2 + 1
                    jump3 = "continue"
                    break
                  end
                  if prime ~= 5 and temper.int32_mod(prime, 5) == 0 then
                    k = k + 1 > 2147483647 and k + 1 - 4294967296 or k + 1
                    break
                  end
                  if prime ~= 7 and temper.int32_mod(prime, 7) == 0 then
                    k = k + 1 > 2147483647 and k + 1 - 4294967296 or k + 1
                    break
                  end
                  temper.log(tostring(prime))
                  k = k + 1 > 2147483647 and k + 1 - 4294967296 or k + 1
                until true
                if jump2 or jump3 then
                  break
                end
              end
              if jump2 or jump3 then
                break
              end
            end
            j2 = j2 + 1 > 2147483647 and j2 + 1 - 4294967296 or j2 + 1
          until true
          if jump2 then
            break
          end
        end
        if jump2 then
          break
        end
      end
      i4 = i4 + 1 > 2147483647 and i4 + 1 - 4294967296 or i4 + 1
    until true
  end
end
local val = 0
do
  local i5 = 0
  while i5 < 10 do
    local jump4
    repeat
      local str2 = "row " .. i5 .. " ="
      local j3 = 0
      while true do
        local t2 = val
        val = t2 + 1 > 2147483647 and t2 + 1 - 4294967296 or t2 + 1
        str2 = str2 .. " " .. t2
        if i5 == 4 then
          temper.log("break")
          jump4 = "break"
          break
        end
        if i5 <= j3 then
          temper.log(str2)
          i5 = i5 + 1 > 2147483647 and i5 + 1 - 4294967296 or i5 + 1
          jump4 = "continue"
          break
        end
        j3 = j3 + 1 > 2147483647 and j3 + 1 - 4294967296 or j3 + 1
      end
      if jump4 then
        break
      end
    until true
    if jump4 == "break" then
      break
    end
  end
end

return {}
