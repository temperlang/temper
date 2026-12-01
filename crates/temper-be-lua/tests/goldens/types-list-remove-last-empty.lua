local temper = require("temper-core")

local builder = temper.listbuilder_constructor()
temper.listbuilder_add(builder, "a")
temper.log(temper.listbuilder_removelast(builder))
temper.log("before")
temper.log(temper.listbuilder_removelast(builder))
temper.log("not reached")

return {}
