local temper = require("temper-core")
local Queue = require("std/collections").Queue

local queue = temper.queue_constructor()
temper.queue_add(queue, "a")
temper.log(temper.queue_removefirst(queue))
temper.log("before")
temper.log(temper.queue_removefirst(queue))
temper.log("not reached")

return {}
