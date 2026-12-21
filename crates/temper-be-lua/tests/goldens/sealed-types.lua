local temper = require("temper-core")

---@class sealed-types.Expr

---@class sealed-types.Expr.type: temper.Type
local Expr = temper.type("sealed-types.Expr")

---@class sealed-types.Lit: sealed-types.Expr
---@field text string

---@class sealed-types.Lit.type: temper.Type
local Lit = temper.type("sealed-types.Lit", Expr)

---@class sealed-types.Num: sealed-types.Lit
---@field value integer
---@field text string

---@class sealed-types.Num.type: temper.Type
---@operator call: sealed-types.Num
local Num = temper.type("sealed-types.Num", Lit)

---@param this sealed-types.Num
---@param value integer
function Num.constructor(this, value)
  this.value = value
end

---@param this sealed-types.Num
---@return string
function Num.get.text(this)
  return tostring(this.value)
end

---@class sealed-types.Str: sealed-types.Lit
---@field value string
---@field text string

---@class sealed-types.Str.type: temper.Type
---@operator call: sealed-types.Str
local Str = temper.type("sealed-types.Str", Lit)

---@param this sealed-types.Str
---@param value string
function Str.constructor(this, value)
  this.value = value
end

---@param this sealed-types.Str
---@return string
function Str.get.text(this)
  return "'" .. this.value .. "'"
end

---@class sealed-types.Add: sealed-types.Expr
---@field left sealed-types.Expr
---@field right sealed-types.Expr

---@class sealed-types.Add.type: temper.Type
---@operator call: sealed-types.Add
local Add = temper.type("sealed-types.Add", Expr)

---@param this sealed-types.Add
---@param left sealed-types.Expr
---@param right sealed-types.Expr
function Add.constructor(this, left, right)
  this.left = left
  this.right = right
end

---@param e sealed-types.Expr
---@return string
local function show(e)
  local shown = temper.instance_of(e, Lit) and (e --[[@as sealed-types.Lit]]).text or (temper.instance_of(e, Add) and "(" .. show((e --[[@as sealed-types.Add]]).left) .. " + " .. show((e --[[@as sealed-types.Add]]).right) .. ")" or error("panic"))
  return shown
end

---@param lit sealed-types.Lit
---@return string
local function litKind(lit)
  local kind = temper.instance_of(lit, Num) and "num" or (temper.instance_of(lit, Str) and "str" or error("panic"))
  return kind
end

---@class sealed-types.Tree

---@class sealed-types.Tree.type: temper.Type
local Tree = temper.type("sealed-types.Tree")

---@class sealed-types.Leaf: sealed-types.Tree
---@field value any

---@class sealed-types.Leaf.type: temper.Type
---@operator call: sealed-types.Leaf
local Leaf = temper.type("sealed-types.Leaf", Tree)

---@param this sealed-types.Leaf
---@param value any
function Leaf.constructor(this, value)
  this.value = value
end

---@class sealed-types.Fork: sealed-types.Tree
---@field left sealed-types.Tree
---@field right sealed-types.Tree

---@class sealed-types.Fork.type: temper.Type
---@operator call: sealed-types.Fork
local Fork = temper.type("sealed-types.Fork", Tree)

---@param this sealed-types.Fork
---@param left sealed-types.Tree
---@param right sealed-types.Tree
function Fork.constructor(this, left, right)
  this.left = left
  this.right = right
end

---@class sealed-types.Pin: sealed-types.Tree
---@field at integer

---@class sealed-types.Pin.type: temper.Type
---@operator call: sealed-types.Pin
local Pin = temper.type("sealed-types.Pin", Tree)

---@param this sealed-types.Pin
---@param at integer
function Pin.constructor(this, at)
  this.at = at
end

---@generic T
---@param tree sealed-types.Tree
---@return integer
local function leaves(tree)
  local count = temper.instance_of(tree, Leaf) and 1 or (temper.instance_of(tree, Fork) and temper.int32_add(leaves((tree --[[@as sealed-types.Fork]]).left), leaves((tree --[[@as sealed-types.Fork]]).right)) or 0)
  return count
end

---@class sealed-types.Token
---@field text string

---@class sealed-types.Token.type: temper.Type
local Token = temper.type("sealed-types.Token")

---@class sealed-types.Word: sealed-types.Token
---@field text string

---@class sealed-types.Word.type: temper.Type
---@operator call: sealed-types.Word
local Word = temper.type("sealed-types.Word", Token)

---@param this sealed-types.Word
---@param text string
function Word.constructor(this, text)
  this.text = text
end

---@class sealed-types.Space: sealed-types.Token
---@field text string

---@class sealed-types.Space.type: temper.Type
---@operator call: sealed-types.Space
local Space = temper.type("sealed-types.Space", Token)

---@param this sealed-types.Space
function Space.constructor(this)
end

---@param this sealed-types.Space
---@return string
function Space.get.text(this)
  return " "
end

---@return sealed-types.Token[]
local function tokens()
  return { Word("a"), Space(), Word("b") }
end

---@class sealed-types.Color
---@field name string

---@class sealed-types.Color.type: temper.Type
local Color = temper.type("sealed-types.Color")

---@class sealed-types.Red: sealed-types.Color
---@field name string

---@class sealed-types.Red.type: temper.Type
---@operator call: sealed-types.Red
local Red = temper.type("sealed-types.Red", Color)

---@param this sealed-types.Red
function Red.constructor(this)
end

---@param this sealed-types.Red
---@return string
function Red.get.name(this)
  return "red"
end

---@class sealed-types.Blue: sealed-types.Color
---@field name string

---@class sealed-types.Blue.type: temper.Type
---@operator call: sealed-types.Blue
local Blue = temper.type("sealed-types.Blue", Color)

---@param this sealed-types.Blue
function Blue.constructor(this)
end

---@param this sealed-types.Blue
---@return string
function Blue.get.name(this)
  return "blue"
end

---@class sealed-types.ColorEnum
---@field colors sealed-types.Color[]

---@class sealed-types.ColorEnum.type: temper.Type
---@operator call: sealed-types.ColorEnum
local ColorEnum = temper.type("sealed-types.ColorEnum")

---@param this sealed-types.ColorEnum
---@param colors sealed-types.Color[]
function ColorEnum.constructor(this, colors)
  this.colors = colors
end

---@return sealed-types.ColorEnum
local function colors()
  return ColorEnum({ Red(), Blue() })
end

---@param e sealed-types.Expr
---@return string
local function kindOf(e)
  if temper.instance_of(e, Lit) then
    return "lit"
  else
    return "other"
  end
end

local sum = Add(Num(1), Add(Str("two"), Num(3)))
temper.log(show(sum))
temper.log(litKind(Num(4)) .. " " .. litKind(Str("x")))
temper.log(kindOf(Num(5)) .. " " .. kindOf(sum))
local tree = Fork(Leaf(1), Fork(Pin(2), Leaf(3)))
temper.log("leaves " .. leaves(tree))
local text = ""
do
  local list = tokens()
  local length = temper.list_length(list)
  local i = 0
  while i < length do
    local t = temper.list_get(list, i)
    i = temper.int32_add(i, 1)
    text = text .. t.text
  end
end
temper.log("tokens '" .. text .. "'")
local names = ""
do
  local list2 = colors().colors
  local length2 = temper.list_length(list2)
  local i2 = 0
  while i2 < length2 do
    local c = temper.list_get(list2, i2)
    i2 = temper.int32_add(i2, 1)
    names = names .. " " .. c.name
  end
end
temper.log("colors" .. names)

return {
  Expr = Expr,
  Lit = Lit,
  Num = Num,
  Str = Str,
  Add = Add,
  show = show,
  litKind = litKind,
  Tree = Tree,
  Leaf = Leaf,
  Fork = Fork,
  Pin = Pin,
  leaves = leaves,
  Token = Token,
  Word = Word,
  tokens = tokens,
  Color = Color,
  Red = Red,
  Blue = Blue,
  ColorEnum = ColorEnum,
  colors = colors,
}
