local temper = require("temper-core")
local BitVector = require("std/collections").BitVector

local v = temper.bitvector_constructor(2)
temper.bitvector_set(v, 5, false)
temper.log("v[5]=" .. tostring(temper.bitvector_get(v, 5)))
temper.log("before")
temper.bitvector_set(v, -1, false)
temper.log("not reached")

return {}
