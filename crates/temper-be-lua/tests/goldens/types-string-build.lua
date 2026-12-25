local temper = require("temper-core")

---@class build.StringBuilderOwner
---@field builder temper.StringBuilder

---@class build.StringBuilderOwner.type: temper.Type
---@operator call: build.StringBuilderOwner
local StringBuilderOwner = temper.type("build.StringBuilderOwner")

---@param this build.StringBuilderOwner
---@param builder temper.StringBuilder
function StringBuilderOwner.constructor(this, builder)
  this.builder = builder
end

---@param b temper.StringBuilder
---@param s string
---@return string
local function spaced(b, s)
  temper.stringbuilder_append(b, " ")
  return s
end

---@class build.Joiner
---@field parts temper.StringBuilder
---@field count integer
---@field separated fun(self: build.Joiner, s: string): string
---@field add fun(self: build.Joiner, s: string)

---@class build.Joiner.type: temper.Type
---@operator call: build.Joiner
local Joiner = temper.type("build.Joiner")

---@param this build.Joiner
---@param parts temper.StringBuilder
function Joiner.constructor(this, parts)
  this.parts = parts
  this.count = 0
end

---@param this build.Joiner
---@param s string
---@return string
function Joiner.methods.separated(this, s)
  if this.count > 0 then
    temper.stringbuilder_append(this.parts, ", ")
  end
  this.count = temper.int32_add(this.count, 1)
  return s
end

---@param this build.Joiner
---@param s string
function Joiner.methods.add(this, s)
  temper.stringbuilder_append(this.parts, this:separated(s))
end

local builder = temper.stringbuilder_constructor()
temper.stringbuilder_append(builder, "Hi ")
temper.stringbuilder_appendcodepoint(builder, 127759)
local source = "Wow!! Neato!"
local bangIndex = temper.string_step(source, 1, 3)
local spaceIndex = temper.string_step(source, bangIndex, 2)
temper.stringbuilder_appendbetween(builder, source, bangIndex, spaceIndex)
local built = temper.stringbuilder_tostring(builder)
temper.stringbuilder_append(builder, "\n")
temper.stringbuilder_append(builder, built)
temper.log(temper.stringbuilder_tostring(builder))
if not temper.pcall(function()
  temper.stringbuilder_appendcodepoint(builder, 1114112)
end) then
  temper.log("High code blocked.")
end
if not temper.pcall(function()
  temper.stringbuilder_appendcodepoint(builder, 55296)
end) then
  temper.log("Surrogate blocked.")
end
temper.log(temper.stringbuilder_tostring(builder))
temper.stringbuilder_clear(builder)
temper.stringbuilder_append(builder, "Back to square zero.")
temper.log(temper.stringbuilder_tostring(builder))
temper.stringbuilder_clear(builder)
temper.stringbuilder_append(builder, "a??=b??/c??>d???e")
local marks = temper.stringbuilder_tostring(builder)
temper.log(marks)
temper.log("Same: " .. tostring(marks == "a??=b??/c??>d???e"))
temper.stringbuilder_clear(builder)
temper.stringbuilder_append(builder, "??")
if not temper.pcall(function()
  temper.stringbuilder_appendcodepoint(builder, 1)
end) then
  temper.log("No U+1.")
end
temper.stringbuilder_append(builder, "0")
if not temper.pcall(function()
  temper.stringbuilder_appendcodepoint(builder, 8364)
end) then
  temper.log("No euro.")
end
temper.stringbuilder_append(builder, "1")
temper.log("Digits after escapes: " .. tostring(temper.stringbuilder_tostring(builder) == "??\0010€1"))
local owner = StringBuilderOwner(temper.stringbuilder_constructor())
temper.stringbuilder_append(owner.builder, "Hi from inside.")
temper.log(temper.stringbuilder_tostring(owner.builder))
temper.stringbuilder_clear(builder)
temper.stringbuilder_append(builder, "a")
temper.stringbuilder_append(builder, spaced(builder, "b"))
local cd = "cd"
temper.stringbuilder_appendbetween(builder, spaced(builder, cd), 1, temper.string_end(cd))
temper.log("[" .. temper.stringbuilder_tostring(builder) .. "]")
local joiner = Joiner(temper.stringbuilder_constructor())
joiner:add("x")
joiner:add("y")
joiner:add("z")
temper.log("[" .. temper.stringbuilder_tostring(joiner.parts) .. "]")

return {}
