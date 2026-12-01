local temper = require("temper-core")

local items = temper.list_of_parts((function() return { "item 0 é✓𝄞", "item 1 é✓𝄞", "item 2 é✓𝄞", "item 3 é✓𝄞" } end)(), (function() return { "item 4 é✓𝄞", "item 5 é✓𝄞", "item 6 é✓𝄞", "item 7 é✓𝄞" } end)(), (function() return { "item 8 é✓𝄞", "item 9 é✓𝄞" } end)())
local table_ = temper.map_constructor(temper.list_of_parts((function() return { temper.pair_constructor("k0", "item 0 é✓𝄞"), temper.pair_constructor("k1", "item 1 é✓𝄞"), temper.pair_constructor("k2", "item 2 é✓𝄞"), temper.pair_constructor("k3", "item 3 é✓𝄞") } end)(), (function() return { temper.pair_constructor("k4", "item 4 é✓𝄞"), temper.pair_constructor("k5", "item 5 é✓𝄞") } end)()))
local long = "abcdefghij é✓𝄞 \000 abcdefghij é✓𝄞 \000 "
local built = temper.listbuilder_constructor()
temper.listbuilder_add(built, "item 0 é✓𝄞")
temper.listbuilder_add(built, "item 1 é✓𝄞")
temper.listbuilder_add(built, "item 2 é✓𝄞")
temper.listbuilder_add(built, "item 3 é✓𝄞")
temper.listbuilder_add(built, "item 4 é✓𝄞")
local mid = temper.listbuilder_length(built)
local subject = temper.mapped_getornull(table_, "absent")
local missing = temper.is_null(subject) and "none" or (subject --[[@as string]])
temper.listbuilder_add(built, "item 5 é✓𝄞")
temper.listbuilder_add(built, "item 6 é✓𝄞")
temper.listbuilder_add(built, "item 7 é✓𝄞")
temper.listbuilder_add(built, "item 8 é✓𝄞")
if mid < 0 then
  temper.listbuilder_add(built, missing)
end
temper.listbuilder_add(built, "item 9 é✓𝄞")
local all = temper.listbuilder_tolist(built)
temper.log(temper.list_length(items) .. " " .. temper.list_get(items, 9))
local string_ = temper.mapped_length(table_) .. " "
local subject2 = temper.mapped_getornull(table_, "k5")
temper.log(string_ .. (temper.is_null(subject2) and "none" or (subject2 --[[@as string]])))
temper.log(tostring(temper.list_length(temper.string_split(long, "✓"))))
temper.log(temper.list_length(all) .. " " .. temper.list_get(all, 9))
temper.log(mid .. " " .. temper.list_get(all, mid) .. " " .. missing)

return {}
