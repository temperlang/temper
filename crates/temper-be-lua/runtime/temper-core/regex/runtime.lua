package.preload['temper-regex-engine/ctype'] = function()
  local temper = require("temper-core")
  local BitVector = require("std/collections").BitVector
  
  ---@type temper.BitVector
  local wordChars
  
  ---@param ranges integer[]
  ---@param code integer
  ---@return boolean
  local function inRanges(ranges, code)
    local lo = 0
    local hi = temper.shr32(temper.listed_length(ranges), 1)
    while lo < hi do
      local mid = temper.shr32(temper.int32_add(lo, hi), 1)
      if code < temper.listed_get(ranges, temper.int32_mul(2, mid)) then
        hi = mid
      elseif code > temper.listed_get(ranges, temper.int32_add(temper.int32_mul(2, mid), 1)) then
        lo = temper.int32_add(mid, 1)
      else
        return true
      end
    end
    return false
  end
  
  ---@param codes integer[]
  ---@return integer[]
  local function normalRanges(codes)
    local pairs_ = temper.listbuilder_constructor()
    do
      local i = 0
      while temper.int32_add(i, 1) < temper.listed_length(codes) do
        if temper.listed_get(codes, i) <= temper.listed_get(codes, temper.int32_add(i, 1)) then
          temper.listbuilder_add(pairs_, temper.pair_constructor(temper.listed_get(codes, i), temper.listed_get(codes, temper.int32_add(i, 1))))
        end
        i = temper.int32_add(i, 2)
      end
    end
    local sorted = temper.listed_sorted(pairs_, function(a, b) return temper.int32_sub(a.key, b.key) end)
    local ret = temper.listbuilder_constructor()
    do
      local i = 0
      while i < temper.list_length(sorted) do
        local destructured = temper.list_get(sorted, i)
        local min = destructured.key
        local max = destructured.value
        local last = temper.int32_sub(temper.listbuilder_length(ret), 1)
        if last > 0 and min <= temper.int32_add(temper.listed_get(ret, last), 1) then
          if max > temper.listed_get(ret, last) then
            temper.listbuilder_set(ret, last, max)
          end
        else
          temper.listbuilder_add(ret, min)
          temper.listbuilder_add(ret, max)
        end
        i = temper.int32_add(i, 1)
      end
    end
    return ret
  end
  
  ---@param c integer
  ---@return boolean
  local function isWordChar(c)
    return temper.bitvector_get(wordChars, c)
  end
  
  local digitRanges = { 48, 57 }
  local wordRanges = { 48, 57, 65, 90, 95, 95, 97, 122 }
  local spaceRanges = { 9, 13, 32, 32, 160, 160, 5760, 5760, 8192, 8202, 8232, 8233, 8239, 8239, 8287, 8287, 12288, 12288, 65279, 65279 }
  local lineEndRanges = { 10, 10, 13, 13, 8232, 8233 }
  local bitset = temper.bitvector_constructor(128)
  do
    local i = 0
    while i < 128 do
      temper.bitvector_set(bitset, i, inRanges(wordRanges, i))
      i = temper.int32_add(i, 1)
    end
  end
  wordChars = bitset
  
  return {
    digitRanges = digitRanges,
    wordRanges = wordRanges,
    spaceRanges = spaceRanges,
    lineEndRanges = lineEndRanges,
    inRanges = inRanges,
    normalRanges = normalRanges,
    isWordChar = isWordChar,
  }
end
package.preload['temper-regex-engine/dfa/dfa'] = function()
  local temper = require("temper-core")
  local chr = require("temper-regex-engine/util").chr
  local Matcher = require("temper-regex-engine/nfa/matcher").Matcher
  local SingleMatcher = require("temper-regex-engine/nfa/matcher").SingleMatcher
  local BeginMatcher = require("temper-regex-engine/nfa/matcher").BeginMatcher
  local EndMatcher = require("temper-regex-engine/nfa/matcher").EndMatcher
  local WordBoundaryMatcher = require("temper-regex-engine/nfa/matcher").WordBoundaryMatcher
  local ContainsMatcher = require("temper-regex-engine/nfa/matcher").ContainsMatcher
  local StartGroupMatcher = require("temper-regex-engine/nfa/matcher").StartGroupMatcher
  local EndGroupMatcher = require("temper-regex-engine/nfa/matcher").EndGroupMatcher
  local EpsilonMatcher = require("temper-regex-engine/nfa/matcher").EpsilonMatcher
  local State = require("temper-regex-engine/nfa/state").State
  local Next = require("temper-regex-engine/nfa/state").Next
  local Engine = require("temper-regex-engine/nfa/engine").Engine
  local BitVector = require("std/collections").BitVector
  
  ---@type temper-regex-engine.dfa.dfa.Target
  local noTarget
  ---@type integer
  local maxAlphabet
  ---@type temper-regex-engine.dfa.dfa.Table
  local noTable
  ---@type integer
  local maxRows
  
  ---Gives a class's instances a `__tostring` that calls their `toString`.
  ---@param class temper.Type
  local function with_tostring(class)
    local construct = class.constructor
    ---@type table?
    local meta = nil
    class.constructor = function(this, ...)
      if meta == nil then
        meta = {}
        for k, v in _G.pairs(_G.getmetatable(this)) do
          meta[k] = v
        end
        meta.__tostring = function(self)
          return self:toString()
        end
      end
      _G.setmetatable(this, meta)
      construct(this, ...)
    end
  end
  
  ---@class temper-regex-engine.dfa.dfa.Target
  ---@field name integer[]
  ---@field key string
  ---@field id integer
  ---@field eq fun(self: temper-regex-engine.dfa.dfa.Target, other: temper-regex-engine.dfa.dfa.Target): boolean
  ---@field toString fun(self: temper-regex-engine.dfa.dfa.Target): string
  ---@field has fun(self: temper-regex-engine.dfa.dfa.Target, id: integer): boolean
  ---@field and_ fun(self: temper-regex-engine.dfa.dfa.Target, other: integer): temper-regex-engine.dfa.dfa.Target
  ---@field ands fun(self: temper-regex-engine.dfa.dfa.Target, other: temper-regex-engine.dfa.dfa.Target): temper-regex-engine.dfa.dfa.Target
  
  ---@class temper-regex-engine.dfa.dfa.Target.type: temper.Type
  ---@operator call: temper-regex-engine.dfa.dfa.Target
  local Target = temper.type("temper-regex-engine.dfa.dfa.Target")
  
  ---@param this temper-regex-engine.dfa.dfa.Target
  ---@param arg integer[]
  function Target.constructor(this, arg)
    this.name = temper.listed_sorted(arg, function(x, y) return temper.int32_sub(x, y) end)
    this.key = temper.listed_join(this.name, ",", function(x2) return tostring(x2) end)
    this.id = -1
  end
  
  ---@param this temper-regex-engine.dfa.dfa.Target
  ---@param other temper-regex-engine.dfa.dfa.Target
  ---@return boolean
  function Target.methods.eq(this, other)
    if temper.listed_length(other.name) ~= temper.listed_length(this.name) then
      return false
    end
    do
      local i = 0
      while i < temper.listed_length(this.name) do
        if temper.listed_get(other.name, i) ~= temper.listed_get(this.name, i) then
          return false
        end
        i = temper.int32_add(i, 1)
      end
    end
    return true
  end
  
  ---@param this temper-regex-engine.dfa.dfa.Target
  ---@return string
  function Target.methods.toString(this)
    if temper.listed_length(this.name) == 0 then
      return "<error>"
    end
    local body = temper.listed_join(this.name, ",", function(x) return "v" .. x end)
    return "{" .. body .. "}"
  end
  
  ---@param this temper-regex-engine.dfa.dfa.Target
  ---@param id integer
  ---@return boolean
  function Target.methods.has(this, id)
    do
      local i = 0
      while i < temper.listed_length(this.name) do
        if temper.listed_get(this.name, i) == id then
          return true
        end
        i = temper.int32_add(i, 1)
      end
    end
    return false
  end
  
  ---@param this temper-regex-engine.dfa.dfa.Target
  ---@param other integer
  ---@return temper-regex-engine.dfa.dfa.Target
  function Target.methods.and_(this, other)
    local r = temper.listbuilder_constructor()
    do
      local j = 0
      while j < temper.listed_length(this.name) do
        local exist = temper.listed_get(this.name, j)
        if exist ~= other then
          temper.listbuilder_add(r, exist)
        end
        j = temper.int32_add(j, 1)
      end
    end
    temper.listbuilder_add(r, other)
    return Target(r)
  end
  
  ---@param this temper-regex-engine.dfa.dfa.Target
  ---@param other temper-regex-engine.dfa.dfa.Target
  ---@return temper-regex-engine.dfa.dfa.Target
  function Target.methods.ands(this, other)
    local ret = Target(this.name)
    do
      local i = 0
      while i < temper.listed_length(other.name) do
        ret = ret:and_(temper.listed_get(other.name, i))
        i = temper.int32_add(i, 1)
      end
    end
    return ret
  end
  
  with_tostring(Target)
  
  ---@class temper-regex-engine.dfa.dfa.Row
  ---@field name temper-regex-engine.dfa.dfa.Target
  ---@field other temper-regex-engine.dfa.dfa.Target
  ---@field keys integer[]
  ---@field map table<integer, temper-regex-engine.dfa.dfa.Target>
  ---@field ok boolean
  ---@field toString fun(self: temper-regex-engine.dfa.dfa.Row): string
  
  ---@class temper-regex-engine.dfa.dfa.Row.type: temper.Type
  ---@operator call: temper-regex-engine.dfa.dfa.Row
  local Row = temper.type("temper-regex-engine.dfa.dfa.Row")
  
  ---@param this temper-regex-engine.dfa.dfa.Row
  ---@param name temper-regex-engine.dfa.dfa.Target
  ---@param other temper-regex-engine.dfa.dfa.Target
  ---@param keys integer[]
  ---@param map table<integer, temper-regex-engine.dfa.dfa.Target>
  ---@param ok boolean
  function Row.constructor(this, name, other, keys, map, ok)
    this.name = name
    this.other = other
    this.keys = keys
    this.map = map
    this.ok = ok
  end
  
  ---@param this temper-regex-engine.dfa.dfa.Row
  ---@return string
  function Row.methods.toString(this)
    local nameStr = this.name:toString()
    ---@param key integer
    ---@return string
    local function fn(key)
      local keyStr = 32 <= key and key <= 126 and "#" .. chr(key) or tostring(key)
      ---@type temper-regex-engine.dfa.dfa.Target
      local t_1
      local t_2, failure = temper.catch(function()
        t_1 = temper.mapped_get(this.map, key)
      end, temper.MissingKey)
      if not t_2 then
        error("panic\ncaused by: " .. tostring(failure))
      end
      local valueStr = t_1:toString()
      return "\n  " .. keyStr .. " => " .. valueStr
    end
    local mapStr = temper.listed_join(this.keys, "", fn)
    local elseStr = "\n  else => " .. this.other:toString()
    return nameStr .. ":" .. mapStr .. elseStr
  end
  
  with_tostring(Row)
  
  ---@class temper-regex-engine.dfa.dfa.Table
  ---@field rows temper-regex-engine.dfa.dfa.Row[]
  ---@field targets temper-regex-engine.dfa.dfa.Target[]
  ---@field targetsVar temper-regex-engine.dfa.dfa.Target[]
  ---@field byKey table<string, integer>
  ---@field update fun(self: temper-regex-engine.dfa.dfa.Table, t: temper-regex-engine.dfa.dfa.Target)
  ---@field finish fun(self: temper-regex-engine.dfa.dfa.Table)
  ---@field has fun(self: temper-regex-engine.dfa.dfa.Table, name: temper-regex-engine.dfa.dfa.Target): boolean
  ---@field add fun(self: temper-regex-engine.dfa.dfa.Table, row: temper-regex-engine.dfa.dfa.Row)
  ---@field addEmpty fun(self: temper-regex-engine.dfa.dfa.Table, name: temper-regex-engine.dfa.dfa.Target)
  ---@field toString fun(self: temper-regex-engine.dfa.dfa.Table): string
  ---@field scan fun(self: temper-regex-engine.dfa.dfa.Table, str: string, head: integer): integer
  
  ---@class temper-regex-engine.dfa.dfa.Table.type: temper.Type
  ---@operator call: temper-regex-engine.dfa.dfa.Table
  local Table = temper.type("temper-regex-engine.dfa.dfa.Table")
  
  ---@param this temper-regex-engine.dfa.dfa.Table
  ---@return temper-regex-engine.dfa.dfa.Target[]
  function Table.get.targets(this)
    return this.targetsVar
  end
  
  ---@param this temper-regex-engine.dfa.dfa.Table
  ---@param rows temper-regex-engine.dfa.dfa.Row[]
  ---@param targets temper-regex-engine.dfa.dfa.Target[]
  function Table.constructor(this, rows, targets)
    this.rows = rows
    this.targetsVar = targets
    this.byKey = temper.mapbuilder_constructor()
  end
  
  ---@param this temper-regex-engine.dfa.dfa.Table
  ---@param t temper-regex-engine.dfa.dfa.Target
  function Table.methods.update(this, t)
    if temper.listed_length(t.name) == 0 then
      t.id = -1
      return
    end
    ---@type integer
    local t_1
    local t_2, failure = temper.catch(function()
      t_1 = temper.mapped_get(this.byKey, t.key)
    end, temper.MissingKey)
    if not t_2 then
      error("panic\ncaused by: " .. tostring(failure))
    end
    t.id = t_1
  end
  
  ---@param this temper-regex-engine.dfa.dfa.Table
  function Table.methods.finish(this)
    local build = temper.listbuilder_constructor()
    this.targetsVar = build
    do
      local i = 0
      while i < temper.listbuilder_length(this.rows) do
        local row = temper.listed_get(this.rows, i)
        row.name.id = i
        temper.listbuilder_add(build, row.name)
        i = temper.int32_add(i, 1)
      end
    end
    do
      local i = 0
      while i < temper.listbuilder_length(this.rows) do
        local row = temper.listed_get(this.rows, i)
        this:update(row.other)
        do
          local j = 0
          while j < temper.listed_length(row.keys) do
            local key = temper.listed_get(row.keys, j)
            ---@type temper-regex-engine.dfa.dfa.Target
            local cur
            local t_1, failure = temper.catch(function()
              cur = temper.mapped_get(row.map, key)
            end, temper.MissingKey)
            if not t_1 then
              error("panic\ncaused by: " .. tostring(failure))
            end
            this:update(cur)
            j = temper.int32_add(j, 1)
          end
        end
        i = temper.int32_add(i, 1)
      end
    end
  end
  
  ---@param this temper-regex-engine.dfa.dfa.Table
  ---@param name temper-regex-engine.dfa.dfa.Target
  ---@return boolean
  function Table.methods.has(this, name)
    return temper.mapped_has(this.byKey, name.key)
  end
  
  ---@param this temper-regex-engine.dfa.dfa.Table
  ---@param row temper-regex-engine.dfa.dfa.Row
  function Table.methods.add(this, row)
    if not this:has(row.name) then
      temper.mapbuilder_set(this.byKey, row.name.key, temper.listbuilder_length(this.rows))
      temper.listbuilder_add(this.rows, row)
    end
  end
  
  ---@param this temper-regex-engine.dfa.dfa.Table
  ---@param name temper-regex-engine.dfa.dfa.Target
  function Table.methods.addEmpty(this, name)
    this:add(Row(name, noTarget, {}, temper.map_constructor({}), false))
  end
  
  ---@param this temper-regex-engine.dfa.dfa.Table
  ---@return string
  function Table.methods.toString(this)
    return temper.listed_join(this.rows, "\n", function(s) return s:toString() end)
  end
  
  ---@param this temper-regex-engine.dfa.dfa.Table
  ---@param str string
  ---@param head integer
  ---@return integer
  function Table.methods.scan(this, str, head)
    local cur = temper.listed_get(this.rows, 0)
    while not cur.ok and temper.string_hasindex(str, head) do
      cur = temper.listed_get(this.rows, temper.mapped_getor(cur.map, temper.string_get(str, head), cur.other).id)
      head = temper.string_next(str, head)
    end
    if cur.ok then
      return head
    else
      return -1
    end
  end
  
  with_tostring(Table)
  
  ---@class temper-regex-engine.dfa.dfa.Alphabet
  ---@field keys integer[]
  ---@field map table<integer, boolean>
  ---@field add fun(self: temper-regex-engine.dfa.dfa.Alphabet, key: integer)
  
  ---@class temper-regex-engine.dfa.dfa.Alphabet.type: temper.Type
  ---@operator call: temper-regex-engine.dfa.dfa.Alphabet
  local Alphabet = temper.type("temper-regex-engine.dfa.dfa.Alphabet")
  
  ---@param this temper-regex-engine.dfa.dfa.Alphabet
  function Alphabet.constructor(this)
    this.keys = temper.listbuilder_constructor()
    this.map = temper.mapbuilder_constructor()
  end
  
  ---@param this temper-regex-engine.dfa.dfa.Alphabet
  ---@param key integer
  function Alphabet.methods.add(this, key)
    if not temper.mapped_getor(this.map, key, false) then
      temper.listbuilder_add(this.keys, key)
      temper.mapbuilder_set(this.map, key, true)
    end
  end
  
  ---@param engine temper-regex-engine.nfa.engine.Engine
  ---@return temper-regex-engine.dfa.dfa.Alphabet|temper.Null
  function Alphabet.fromEngine(engine)
    local ret = Alphabet()
    local size = 0
    do
      local i = 0
      while i < temper.listbuilder_length(engine.states) do
        local state = temper.listed_get(engine.states, i)
        do
          local j = 0
          while j < temper.listbuilder_length(state.next) do
            local destructured = temper.listed_get(state.next, j)
            local matcher = destructured.matcher
            if temper.instance_of(matcher, ContainsMatcher) then
              local ranges = (matcher --[[@as temper-regex-engine.nfa.matcher.ContainsMatcher]]).ranges
              do
                local k = 0
                while temper.int32_add(k, 1) < temper.listed_length(ranges) do
                  size = temper.int32_add(size, temper.int32_add(temper.int32_sub(temper.listed_get(ranges, temper.int32_add(k, 1)), temper.listed_get(ranges, k)), 1))
                  if size > maxAlphabet then
                    return temper.null
                  end
                  do
                    local code = temper.listed_get(ranges, k)
                    while code <= temper.listed_get(ranges, temper.int32_add(k, 1)) do
                      ret:add(code)
                      code = temper.int32_add(code, 1)
                    end
                  end
                  k = temper.int32_add(k, 2)
                end
              end
            elseif temper.instance_of(matcher, SingleMatcher) then
              ret:add((matcher --[[@as temper-regex-engine.nfa.matcher.SingleMatcher]]).char)
            end
            j = temper.int32_add(j, 1)
          end
        end
        i = temper.int32_add(i, 1)
      end
    end
    return ret
  end
  
  ---@param matcher temper-regex-engine.nfa.matcher.Matcher
  ---@return boolean
  local function isEmptyEdge(matcher)
    if temper.instance_of(matcher, EpsilonMatcher) then
      return true
    elseif temper.instance_of(matcher, StartGroupMatcher) then
      return true
    else
      return temper.instance_of(matcher, EndGroupMatcher)
    end
  end
  
  ---@param state temper-regex-engine.nfa.state.State
  ---@param target temper-regex-engine.dfa.dfa.Target
  ---@return temper-regex-engine.dfa.dfa.Target
  local function epsilonClosure(state, target)
    if target:has(state.id) then
      return target
    end
    local ret = target:and_(state.id)
    do
      local j = 0
      while j < temper.listbuilder_length(state.next) do
        local destructured = temper.listed_get(state.next, j)
        local toState = destructured.toState
        local matcher = destructured.matcher
        if isEmptyEdge(matcher) then
          ret = epsilonClosure(toState, ret)
        end
        j = temper.int32_add(j, 1)
      end
    end
    return ret
  end
  
  ---@class temper-regex-engine.dfa.dfa.TargetBuilder
  ---@field ids integer[]
  ---@field seen temper.BitVector
  ---@field add fun(self: temper-regex-engine.dfa.dfa.TargetBuilder, id: integer): boolean
  ---@field withStart fun(self: temper-regex-engine.dfa.dfa.TargetBuilder, start: temper-regex-engine.dfa.dfa.Target): temper-regex-engine.dfa.dfa.Target
  
  ---@class temper-regex-engine.dfa.dfa.TargetBuilder.type: temper.Type
  ---@operator call: temper-regex-engine.dfa.dfa.TargetBuilder
  local TargetBuilder = temper.type("temper-regex-engine.dfa.dfa.TargetBuilder")
  
  ---@param this temper-regex-engine.dfa.dfa.TargetBuilder
  function TargetBuilder.constructor(this)
    this.ids = temper.listbuilder_constructor()
    this.seen = temper.bitvector_constructor(0)
  end
  
  ---@param this temper-regex-engine.dfa.dfa.TargetBuilder
  ---@param id integer
  ---@return boolean
  function TargetBuilder.methods.add(this, id)
    local fresh = not temper.bitvector_get(this.seen, id)
    if fresh then
      temper.bitvector_set(this.seen, id, true)
      temper.listbuilder_add(this.ids, id)
    end
    return fresh
  end
  
  ---@param this temper-regex-engine.dfa.dfa.TargetBuilder
  ---@param start temper-regex-engine.dfa.dfa.Target
  ---@return temper-regex-engine.dfa.dfa.Target
  function TargetBuilder.methods.withStart(this, start)
    do
      local i = 0
      while i < temper.listed_length(start.name) do
        this:add(temper.listed_get(start.name, i))
        i = temper.int32_add(i, 1)
      end
    end
    return Target(this.ids)
  end
  
  ---@class temper-regex-engine.dfa.dfa.DFA
  ---@field table temper-regex-engine.dfa.dfa.Table
  ---@field found fun(self: temper-regex-engine.dfa.dfa.DFA, s: string, start: integer): integer
  
  ---@class temper-regex-engine.dfa.dfa.DFA.type: temper.Type
  ---@operator call: temper-regex-engine.dfa.dfa.DFA
  local DFA = temper.type("temper-regex-engine.dfa.dfa.DFA")
  
  ---@param this temper-regex-engine.dfa.dfa.DFA
  ---@param table_ temper-regex-engine.dfa.dfa.Table
  function DFA.constructor(this, table_)
    this.table = table_
  end
  
  ---@return temper-regex-engine.dfa.dfa.DFA
  function DFA.none()
    return DFA(noTable)
  end
  
  ---@param engine temper-regex-engine.nfa.engine.Engine
  ---@return temper-regex-engine.dfa.dfa.DFA|temper.Null
  function DFA.fromEngine(engine)
    local alphabet = Alphabet.fromEngine(engine)
    if temper.is_null(alphabet) then
      return temper.null
    end
    local states = temper.mapbuilder_constructor()
    do
      local i = 0
      while i < temper.listbuilder_length(engine.states) do
        local state = temper.listed_get(engine.states, i)
        temper.mapbuilder_set(states, state.id, state)
        i = temper.int32_add(i, 1)
      end
    end
    local newTable = Table(temper.listbuilder_constructor(), {})
    local start = epsilonClosure(engine.startState, noTarget)
    newTable:addEmpty(start)
    local ok = true
    do
      local i = 0
      while i < temper.listbuilder_length(newTable.rows) do
        if i == maxRows or not ok then
          return temper.null
        end
        local row = temper.listed_get(newTable.rows, i)
        local other = TargetBuilder()
        local keys = temper.listbuilder_constructor()
        local map = temper.mapbuilder_constructor()
        ---@param toState temper-regex-engine.nfa.state.State
        local function addOther(toState)
          if not other:add(toState.id) then
            return
          end
          do
            local j = 0
            while j < temper.listbuilder_length(toState.next) do
              local destructured = temper.listed_get(toState.next, j)
              local dest = destructured.toState
              local matcher = destructured.matcher
              if isEmptyEdge(matcher) then
                addOther(dest)
              elseif temper.instance_of(matcher, WordBoundaryMatcher) or (temper.instance_of(matcher, BeginMatcher) or temper.instance_of(matcher, EndMatcher)) then
                ok = false
              end
              j = temper.int32_add(j, 1)
            end
          end
        end
        ---@param char integer
        ---@param toState2 temper-regex-engine.nfa.state.State
        local function add(char, toState2)
          if not temper.mapped_has(map, char) then
            temper.listbuilder_add(keys, char)
            temper.mapbuilder_set(map, char, TargetBuilder())
          end
          ---@type temper-regex-engine.dfa.dfa.TargetBuilder
          local t_1
          local t_2, failure = temper.catch(function()
            t_1 = temper.mapped_get(map, char)
          end, temper.MissingKey)
          if not t_2 then
            error("panic\ncaused by: " .. tostring(failure))
          end
          if not t_1:add(toState2.id) then
            return
          end
          do
            local j = 0
            while j < temper.listbuilder_length(toState2.next) do
              local destructured = temper.listed_get(toState2.next, j)
              local dest = destructured.toState
              local matcher = destructured.matcher
              if isEmptyEdge(matcher) then
                add(char, dest)
              elseif temper.instance_of(matcher, WordBoundaryMatcher) or (temper.instance_of(matcher, BeginMatcher) or temper.instance_of(matcher, EndMatcher)) then
                ok = false
              end
              j = temper.int32_add(j, 1)
            end
          end
        end
        ---@param state temper-regex-engine.nfa.state.State
        local function onState(state)
          do
            local j = 0
            while j < temper.listbuilder_length(state.next) do
              local destructured = temper.listed_get(state.next, j)
              local toState3 = destructured.toState
              local matcher = destructured.matcher
              if temper.instance_of(matcher, ContainsMatcher) then
                if (matcher --[[@as temper-regex-engine.nfa.matcher.ContainsMatcher]]).want then
                  local ranges = (matcher --[[@as temper-regex-engine.nfa.matcher.ContainsMatcher]]).ranges
                  do
                    local k = 0
                    while temper.int32_add(k, 1) < temper.listed_length(ranges) do
                      do
                        local code = temper.listed_get(ranges, k)
                        while code <= temper.listed_get(ranges, temper.int32_add(k, 1)) do
                          add(code, toState3)
                          code = temper.int32_add(code, 1)
                        end
                      end
                      k = temper.int32_add(k, 2)
                    end
                  end
                else
                  do
                    local k = 0
                    while k < temper.listbuilder_length((alphabet --[[@as temper-regex-engine.dfa.dfa.Alphabet]]).keys) do
                      local chr = temper.listed_get((alphabet --[[@as temper-regex-engine.dfa.dfa.Alphabet]]).keys, k)
                      if not (matcher --[[@as temper-regex-engine.nfa.matcher.ContainsMatcher]]):has(chr) then
                        add(chr, toState3)
                      elseif not temper.mapped_has(map, chr) then
                        temper.mapbuilder_set(map, chr, TargetBuilder())
                        temper.listbuilder_add(keys, chr)
                      end
                      k = temper.int32_add(k, 1)
                    end
                  end
                  addOther(toState3)
                end
              elseif temper.instance_of(matcher, SingleMatcher) then
                add((matcher --[[@as temper-regex-engine.nfa.matcher.SingleMatcher]]).char, toState3)
              elseif temper.instance_of(matcher, WordBoundaryMatcher) or (temper.instance_of(matcher, BeginMatcher) or temper.instance_of(matcher, EndMatcher)) then
                ok = false
              end
              j = temper.int32_add(j, 1)
            end
          end
        end
        do
          local j = 0
          while j < temper.listed_length(row.name.name) do
            ---@type temper-regex-engine.nfa.state.State
            local t_1
            local t_2, failure = temper.catch(function()
              t_1 = temper.mapped_get(states, temper.listed_get(row.name.name, j))
            end, temper.MissingKey)
            if not t_2 then
              error("panic\ncaused by: " .. tostring(failure))
            end
            onState(t_1)
            j = temper.int32_add(j, 1)
          end
        end
        local otherTarget = other:withStart(start)
        newTable:addEmpty(otherTarget)
        local targets = temper.mapbuilder_constructor()
        do
          local j = 0
          while j < temper.listbuilder_length(keys) do
            local key = temper.listed_get(keys, j)
            ---@type temper-regex-engine.dfa.dfa.TargetBuilder
            local t_3
            local t_4, failure = temper.catch(function()
              t_3 = temper.mapped_get(map, key)
            end, temper.MissingKey)
            if not t_4 then
              error("panic\ncaused by: " .. tostring(failure))
            end
            local val = t_3:withStart(start)
            temper.mapbuilder_set(targets, key, val)
            newTable:addEmpty(val)
            j = temper.int32_add(j, 1)
          end
        end
        temper.listbuilder_set(newTable.rows, i, Row(row.name, otherTarget, keys, targets, temper.listed_getor(row.name.name, 0, -1) == 1 or temper.listed_getor(row.name.name, 1, -1) == 1))
        i = temper.int32_add(i, 1)
      end
    end
    newTable:finish()
    if not ok then
      return temper.null
    else
      return DFA(newTable)
    end
  end
  
  ---@param this temper-regex-engine.dfa.dfa.DFA
  ---@param s string
  ---@param start integer
  ---@return integer
  function DFA.methods.found(this, s, start)
    return this.table:scan(s, start)
  end
  
  noTarget = Target({})
  maxAlphabet = 1000
  noTable = Table(temper.listbuilder_constructor(), {})
  maxRows = 500
  
  return { Target = Target, Row = Row, Table = Table, DFA = DFA }
end
package.preload['temper-regex-engine/dfa/javascript'] = function()
  local temper = require("temper-core")
  local Target = require("temper-regex-engine/dfa/dfa").Target
  local Row = require("temper-regex-engine/dfa/dfa").Row
  local Table = require("temper-regex-engine/dfa/dfa").Table
  
  ---@class temper-regex-engine.dfa.javascript.Javascript
  ---@field buf string[]
  ---@field addString fun(self: temper-regex-engine.dfa.javascript.Javascript, string_: string)
  ---@field addRow fun(self: temper-regex-engine.dfa.javascript.Javascript, row: temper-regex-engine.dfa.dfa.Row)
  ---@field addTable fun(self: temper-regex-engine.dfa.javascript.Javascript, table_: temper-regex-engine.dfa.dfa.Table)
  
  ---@class temper-regex-engine.dfa.javascript.Javascript.type: temper.Type
  ---@operator call: temper-regex-engine.dfa.javascript.Javascript
  local Javascript = temper.type("temper-regex-engine.dfa.javascript.Javascript")
  
  ---@param this temper-regex-engine.dfa.javascript.Javascript
  ---@param buf string[]
  function Javascript.constructor(this, buf)
    this.buf = buf
  end
  
  ---@param table_ temper-regex-engine.dfa.dfa.Table
  ---@return string
  function Javascript.fromTable(table_)
    local r = Javascript(temper.listbuilder_constructor())
    r:addTable(table_)
    return temper.listed_join(r.buf, "", function(s) return s end)
  end
  
  ---@param this temper-regex-engine.dfa.javascript.Javascript
  ---@param string_ string
  function Javascript.methods.addString(this, string_)
    temper.listbuilder_add(this.buf, string_)
  end
  
  ---@param this temper-regex-engine.dfa.javascript.Javascript
  ---@param row temper-regex-engine.dfa.dfa.Row
  function Javascript.methods.addRow(this, row)
    local id = tostring(row.name.id)
    this:addString("rows[" .. id .. "] = (code) => {\n")
    if temper.listed_length(row.keys) ~= 0 then
      this:addString("  switch (code) {\n")
      do
        local i = 0
        while i < temper.listed_length(row.keys) do
          local key = temper.listed_get(row.keys, i)
          ---@type temper-regex-engine.dfa.dfa.Target
          local target
          local t_1, failure = temper.catch(function()
            target = temper.mapped_get(row.map, key)
          end, temper.MissingKey)
          if not t_1 then
            error("panic\ncaused by: " .. tostring(failure))
          end
          this:addString("  case " .. key .. ": return " .. target.id .. ";\n")
          i = temper.int32_add(i, 1)
        end
      end
      this:addString("  }\n")
    end
    this:addString("  return " .. row.other.id .. ";\n")
    this:addString("};\n")
    if row.ok then
      this:addString("ok[" .. id .. "] = true;\n")
    end
  end
  
  ---@param this temper-regex-engine.dfa.javascript.Javascript
  ---@param table_ temper-regex-engine.dfa.dfa.Table
  function Javascript.methods.addTable(this, table_)
    this:addString("const rows = [];\n")
    this:addString("const ok = [];\n")
    do
      local i = 0
      while i < temper.listbuilder_length(table_.rows) do
        this:addRow(temper.listed_get(table_.rows, i))
        i = temper.int32_add(i, 1)
      end
    end
    this:addString("module.ret = (str, head) => {\n")
    this:addString("  let row = 0;\n")
    this:addString("  while (!ok[row]) {\n")
    this:addString("    if (head >= str.length) return -1;\n")
    this:addString("    const code = str.codePointAt(head);\n")
    this:addString("    head += code > 0xffff ? 2 : 1;\n")
    this:addString("    row = rows[row](code);\n")
    this:addString("  }\n")
    this:addString("  return head;\n")
    this:addString("};\n")
  end
  
  return { Javascript = Javascript }
end
package.preload['temper-regex-engine/dfa/lua'] = function()
  local temper = require("temper-core")
  local Target = require("temper-regex-engine/dfa/dfa").Target
  local Row = require("temper-regex-engine/dfa/dfa").Row
  local Table = require("temper-regex-engine/dfa/dfa").Table
  
  ---@class temper-regex-engine.dfa.lua.Lua
  ---@field buf string[]
  ---@field addString fun(self: temper-regex-engine.dfa.lua.Lua, string_: string)
  ---@field addRow fun(self: temper-regex-engine.dfa.lua.Lua, row: temper-regex-engine.dfa.dfa.Row)
  ---@field addTable fun(self: temper-regex-engine.dfa.lua.Lua, table_: temper-regex-engine.dfa.dfa.Table)
  
  ---@class temper-regex-engine.dfa.lua.Lua.type: temper.Type
  ---@operator call: temper-regex-engine.dfa.lua.Lua
  local Lua = temper.type("temper-regex-engine.dfa.lua.Lua")
  
  ---@param this temper-regex-engine.dfa.lua.Lua
  ---@param buf string[]
  function Lua.constructor(this, buf)
    this.buf = buf
  end
  
  ---@param table_ temper-regex-engine.dfa.dfa.Table
  ---@return string
  function Lua.fromTable(table_)
    local r = Lua(temper.listbuilder_constructor())
    r:addTable(table_)
    return temper.listed_join(r.buf, "", function(s) return s end)
  end
  
  ---@param this temper-regex-engine.dfa.lua.Lua
  ---@param string_ string
  function Lua.methods.addString(this, string_)
    temper.listbuilder_add(this.buf, string_)
  end
  
  ---@param this temper-regex-engine.dfa.lua.Lua
  ---@param row temper-regex-engine.dfa.dfa.Row
  function Lua.methods.addRow(this, row)
    local id = tostring(row.name.id)
    this:addString("rows[" .. id .. "] = {")
    do
      local i = 0
      while i < temper.listed_length(row.keys) do
        local key = temper.listed_get(row.keys, i)
        ---@type temper-regex-engine.dfa.dfa.Target
        local target
        local t_1, failure = temper.catch(function()
          target = temper.mapped_get(row.map, key)
        end, temper.MissingKey)
        if not t_1 then
          error("panic\ncaused by: " .. tostring(failure))
        end
        this:addString("[" .. key .. "]=" .. target.id .. ",")
        i = temper.int32_add(i, 1)
      end
    end
    this:addString("}\n")
    this:addString("others[" .. id .. "] = " .. row.other.id .. "\n")
    if row.ok then
      this:addString("ok[" .. id .. "] = true\n")
    end
  end
  
  ---@param this temper-regex-engine.dfa.lua.Lua
  ---@param table_ temper-regex-engine.dfa.dfa.Table
  function Lua.methods.addTable(this, table_)
    this:addString("local temper = package.loaded['temper-core/prelude']\n")
    this:addString("local string_byte = string.byte\n")
    this:addString("local string_get = temper.string_get\n")
    this:addString("local string_next = temper.string_next\n")
    this:addString("local rows = {}\n")
    this:addString("local others = {}\n")
    this:addString("local ok = {}\n")
    do
      local i = 0
      while i < temper.listbuilder_length(table_.rows) do
        this:addRow(temper.listed_get(table_.rows, i))
        i = temper.int32_add(i, 1)
      end
    end
    this:addString("return function(str, head)\n")
    this:addString("  local row = 0\n")
    this:addString("  while not ok[row] do\n")
    this:addString("    if head > #str then return -1 end\n")
    this:addString("    local code = string_byte(str, head)\n")
    this:addString("    if code < 128 then\n")
    this:addString("      head = head + 1\n")
    this:addString("    else\n")
    this:addString("      code = string_get(str, head)\n")
    this:addString("      head = string_next(str, head)\n")
    this:addString("    end\n")
    this:addString("    row = rows[row][code] or others[row]\n")
    this:addString("  end\n")
    this:addString("  return head\n")
    this:addString("end\n")
  end
  
  return { Lua = Lua }
end
package.preload['temper-regex-engine/nfa/engine'] = function()
  local temper = require("temper-core")
  local bogusMatch = require("temper-regex-engine/util").bogusMatch
  local Matcher = require("temper-regex-engine/nfa/matcher").Matcher
  local StartGroupMatcher = require("temper-regex-engine/nfa/matcher").StartGroupMatcher
  local EndGroupMatcher = require("temper-regex-engine/nfa/matcher").EndGroupMatcher
  local EpsilonMatcher = require("temper-regex-engine/nfa/matcher").EpsilonMatcher
  local State = require("temper-regex-engine/nfa/state").State
  local Next = require("temper-regex-engine/nfa/state").Next
  local Span = require("temper-regex-engine/nfa/stack").Span
  local StackSlot = require("temper-regex-engine/nfa/stack").StackSlot
  local Match = require("std/regex").Match
  local Group = require("std/regex").Group
  local BitVector = require("std/collections").BitVector
  
  ---@class temper-regex-engine.nfa.engine.Hit
  ---@field begin integer
  ---@field end_ integer
  ---@field spans temper-regex-engine.nfa.stack.Span|temper.Null
  
  ---@class temper-regex-engine.nfa.engine.Hit.type: temper.Type
  ---@operator call: temper-regex-engine.nfa.engine.Hit
  local Hit = temper.type("temper-regex-engine.nfa.engine.Hit")
  
  ---@param this temper-regex-engine.nfa.engine.Hit
  ---@param begin integer
  ---@param end_ integer
  ---@param spans temper-regex-engine.nfa.stack.Span|temper.Null
  function Hit.constructor(this, begin, end_, spans)
    this.begin = begin
    this.end_ = end_
    this.spans = spans
  end
  
  ---@alias temper-regex-engine.nfa.engine.Scan fun(str: string, from: integer): integer
  
  ---@class temper-regex-engine.nfa.engine.Marks
  ---@field stateCount integer
  ---@field byState temper.BitVector[]
  ---@field mark fun(self: temper-regex-engine.nfa.engine.Marks, state: temper-regex-engine.nfa.state.State, pos: integer): boolean
  ---@field has fun(self: temper-regex-engine.nfa.engine.Marks, state: temper-regex-engine.nfa.state.State, pos: integer): boolean
  
  ---@class temper-regex-engine.nfa.engine.Marks.type: temper.Type
  ---@operator call: temper-regex-engine.nfa.engine.Marks
  local Marks = temper.type("temper-regex-engine.nfa.engine.Marks")
  
  ---@param this temper-regex-engine.nfa.engine.Marks
  ---@param stateCount integer
  function Marks.constructor(this, stateCount)
    this.stateCount = stateCount
    this.byState = temper.listbuilder_constructor()
  end
  
  ---@param this temper-regex-engine.nfa.engine.Marks
  ---@param state temper-regex-engine.nfa.state.State
  ---@param pos integer
  ---@return boolean
  function Marks.methods.mark(this, state, pos)
    if temper.listed_isempty(this.byState) then
      do
        local i = 0
        while i < this.stateCount do
          temper.listbuilder_add(this.byState, temper.bitvector_constructor(0))
          i = temper.int32_add(i, 1)
        end
      end
    end
    local bits = temper.listed_get(this.byState, state.id)
    local fresh = not temper.bitvector_get(bits, pos)
    temper.bitvector_set(bits, pos, true)
    return fresh
  end
  
  ---@param this temper-regex-engine.nfa.engine.Marks
  ---@param state temper-regex-engine.nfa.state.State
  ---@param pos integer
  ---@return boolean
  function Marks.methods.has(this, state, pos)
    if not temper.listed_isempty(this.byState) then
      return temper.bitvector_get(temper.listed_get(this.byState, state.id), pos)
    else
      return false
    end
  end
  
  ---@param spans temper-regex-engine.nfa.stack.Span|temper.Null
  ---@param name string
  ---@param end_ integer
  ---@return temper-regex-engine.nfa.stack.Span
  local function closeSpan(spans, name, end_)
    ---@type temper-regex-engine.nfa.stack.Span|temper.Null
    local rest = spans
    while true do
      local span = rest
      if not temper.is_null(span) then
        if temper.is_null((span --[[@as temper-regex-engine.nfa.stack.Span]]).end_) and (span --[[@as temper-regex-engine.nfa.stack.Span]]).name == name then
          return Span(name, (span --[[@as temper-regex-engine.nfa.stack.Span]]).begin, end_, spans)
        end
        rest = (span --[[@as temper-regex-engine.nfa.stack.Span]]).rest
      else
        break
      end
    end
    error("panic")
  end
  
  ---@param str string
  ---@param hit temper-regex-engine.nfa.engine.Hit
  ---@param names string[]
  ---@return std.regex.Match
  local function buildMatch(str, hit, names)
    local latest = temper.mapbuilder_constructor()
    ---@type temper-regex-engine.nfa.stack.Span|temper.Null
    local rest = hit.spans
    while true do
      local span = rest
      if not temper.is_null(span) then
        local end_ = (span --[[@as temper-regex-engine.nfa.stack.Span]]).end_
        if not temper.is_null(end_) then
          if not temper.mapped_has(latest, (span --[[@as temper-regex-engine.nfa.stack.Span]]).name) then
            temper.mapbuilder_set(latest, (span --[[@as temper-regex-engine.nfa.stack.Span]]).name, Group((span --[[@as temper-regex-engine.nfa.stack.Span]]).name, temper.string_slice(str, (span --[[@as temper-regex-engine.nfa.stack.Span]]).begin, end_ --[[@as integer]]), (span --[[@as temper-regex-engine.nfa.stack.Span]]).begin, end_ --[[@as integer]]))
          end
        end
        rest = (span --[[@as temper-regex-engine.nfa.stack.Span]]).rest
      else
        break
      end
    end
    local groups = temper.mapbuilder_constructor()
    do
      local i = 0
      while i < temper.listed_length(names) do
        local name = temper.listed_get(names, i)
        if temper.mapped_has(latest, name) then
          ---@type std.regex.Group
          local t_1
          local t_2, failure = temper.catch(function()
            t_1 = temper.mapped_get(latest, name)
          end, temper.MissingKey)
          if not t_2 then
            error("panic\ncaused by: " .. tostring(failure))
          end
          temper.mapbuilder_set(groups, name, t_1)
        end
        i = temper.int32_add(i, 1)
      end
    end
    local full = Group("full", temper.string_slice(str, hit.begin, hit.end_), hit.begin, hit.end_)
    return Match(full, temper.mapped_tomap(groups))
  end
  
  ---@class temper-regex-engine.nfa.engine.Engine
  ---@field states temper-regex-engine.nfa.state.State[]
  ---@field startState temper-regex-engine.nfa.state.State
  ---@field endState temper-regex-engine.nfa.state.State
  ---@field epsilon temper-regex-engine.nfa.matcher.EpsilonMatcher
  ---@field groupNames string[]
  ---@field scan (temper-regex-engine.nfa.engine.Scan)|temper.Null
  ---@field newState fun(self: temper-regex-engine.nfa.engine.Engine): temper-regex-engine.nfa.state.State
  ---@field addGroupName fun(self: temper-regex-engine.nfa.engine.Engine, name: string)
  ---@field search fun(self: temper-regex-engine.nfa.engine.Engine, str: string, from: integer): temper-regex-engine.nfa.engine.Hit|temper.Null
  ---@field searchFrom fun(self: temper-regex-engine.nfa.engine.Engine, str: string, from: integer): temper-regex-engine.nfa.engine.Hit|temper.Null
  ---@field replace fun(self: temper-regex-engine.nfa.engine.Engine, str: string, replacer: std.regex.Replacer): string
  ---@field split fun(self: temper-regex-engine.nfa.engine.Engine, str: string): string[]
  ---@field found fun(self: temper-regex-engine.nfa.engine.Engine, str: string, start: integer): boolean
  ---@field find fun(self: temper-regex-engine.nfa.engine.Engine, str: string, begin?: integer|temper.Null): std.regex.Match
  
  ---@class temper-regex-engine.nfa.engine.Engine.type: temper.Type
  ---@operator call: temper-regex-engine.nfa.engine.Engine
  local Engine = temper.type("temper-regex-engine.nfa.engine.Engine")
  
  ---@param this temper-regex-engine.nfa.engine.Engine
  function Engine.constructor(this)
    this.states = temper.listbuilder_constructor()
    this.startState = Engine.newStateIn(this.states)
    this.endState = Engine.newStateIn(this.states)
    this.epsilon = EpsilonMatcher()
    this.groupNames = temper.listbuilder_constructor()
    this.scan = temper.null
  end
  
  ---@param states temper-regex-engine.nfa.state.State[]
  ---@return temper-regex-engine.nfa.state.State
  function Engine.newStateIn(states)
    local ret = State(temper.listbuilder_length(states))
    temper.listbuilder_add(states, ret)
    return ret
  end
  
  ---@param this temper-regex-engine.nfa.engine.Engine
  ---@return temper-regex-engine.nfa.state.State
  function Engine.methods.newState(this)
    return Engine.newStateIn(this.states)
  end
  
  ---@param this temper-regex-engine.nfa.engine.Engine
  ---@param name string
  function Engine.methods.addGroupName(this, name)
    do
      local i = 0
      while i < temper.listbuilder_length(this.groupNames) do
        if temper.listed_get(this.groupNames, i) == name then
          return
        end
        i = temper.int32_add(i, 1)
      end
    end
    temper.listbuilder_add(this.groupNames, name)
  end
  
  ---@param this temper-regex-engine.nfa.engine.Engine
  ---@param str string
  ---@param from integer
  ---@return temper-regex-engine.nfa.engine.Hit|temper.Null
  function Engine.methods.search(this, str, from)
    local scanner = this.scan
    if temper.is_null(scanner) or (scanner --[[@as temper-regex-engine.nfa.engine.Scan]])(str, from) ~= -1 then
      return this:searchFrom(str, from)
    else
      return temper.null
    end
  end
  
  ---@param this temper-regex-engine.nfa.engine.Engine
  ---@param str string
  ---@param from integer
  ---@return temper-regex-engine.nfa.engine.Hit|temper.Null
  function Engine.methods.searchFrom(this, str, from)
    local marks = Marks(temper.listbuilder_length(this.states))
    local stack = temper.listbuilder_constructor()
    local begin = from
    local beginPos = 0
    while true do
      temper.listbuilder_add(stack, StackSlot(begin, beginPos, this.startState, temper.null))
      while not temper.listed_isempty(stack) do
        local top = temper.listbuilder_removelast(stack)
        if top.state.incoming < 2 or marks:mark(top.state, top.pos) then
          if top.state.id == this.endState.id then
            return Hit(begin, top.index, top.spans)
          end
          local index = top.index
          local next_ = top.state.next
          do
            local c = temper.int32_sub(temper.listbuilder_length(next_), 1)
            while c >= 0 do
              local destructured = temper.listed_get(next_, c)
              local matcher = destructured.matcher
              local toState = destructured.toState
              local skip = matcher:matches(str, index)
              if skip >= 1 then
                local pos = skip == index and top.pos or temper.int32_add(top.pos, 1)
                if not marks:has(toState, pos) then
                  local spans = temper.instance_of(matcher, StartGroupMatcher) and Span((matcher --[[@as temper-regex-engine.nfa.matcher.StartGroupMatcher]]).name, index, temper.null, top.spans) or (temper.instance_of(matcher, EndGroupMatcher) and closeSpan(top.spans, (matcher --[[@as temper-regex-engine.nfa.matcher.EndGroupMatcher]]).name, index) or top.spans)
                  temper.listbuilder_add(stack, StackSlot(skip --[[@as integer]], pos, toState, spans))
                end
              end
              c = temper.int32_sub(c, 1)
            end
          end
        end
      end
      if not temper.string_hasindex(str, begin) then
        break
      end
      begin = temper.string_next(str, begin)
      beginPos = temper.int32_add(beginPos, 1)
    end
    return temper.null
  end
  
  ---@param this temper-regex-engine.nfa.engine.Engine
  ---@param str string
  ---@param replacer std.regex.Replacer
  ---@return string
  function Engine.methods.replace(this, str, replacer)
    local ret = temper.stringbuilder_constructor()
    local last = 1
    local from = 1
    while true do
      local hit = this:search(str, from)
      if not temper.is_null(hit) then
        temper.stringbuilder_appendbetween(ret, str, last, (hit --[[@as temper-regex-engine.nfa.engine.Hit]]).begin)
        temper.stringbuilder_append(ret, replacer(buildMatch(str, hit --[[@as temper-regex-engine.nfa.engine.Hit]], this.groupNames)))
        last = (hit --[[@as temper-regex-engine.nfa.engine.Hit]]).end_
        if (hit --[[@as temper-regex-engine.nfa.engine.Hit]]).end_ ~= (hit --[[@as temper-regex-engine.nfa.engine.Hit]]).begin then
          from = (hit --[[@as temper-regex-engine.nfa.engine.Hit]]).end_
        elseif temper.string_hasindex(str, (hit --[[@as temper-regex-engine.nfa.engine.Hit]]).end_) then
          from = temper.string_next(str, (hit --[[@as temper-regex-engine.nfa.engine.Hit]]).end_)
        else
          break
        end
      else
        break
      end
    end
    temper.stringbuilder_appendbetween(ret, str, last, temper.string_end(str))
    return temper.stringbuilder_tostring(ret)
  end
  
  ---@param this temper-regex-engine.nfa.engine.Engine
  ---@param str string
  ---@return string[]
  function Engine.methods.split(this, str)
    local ret = temper.listbuilder_constructor()
    local last = 1
    local from = 1
    while true do
      local hit = this:search(str, from)
      if not temper.is_null(hit) then
        if not temper.string_hasindex(str, (hit --[[@as temper-regex-engine.nfa.engine.Hit]]).begin) then
          break
        end
        if (hit --[[@as temper-regex-engine.nfa.engine.Hit]]).end_ == last then
          from = temper.string_next(str, (hit --[[@as temper-regex-engine.nfa.engine.Hit]]).begin)
        else
          temper.listbuilder_add(ret, temper.string_slice(str, last, (hit --[[@as temper-regex-engine.nfa.engine.Hit]]).begin))
          last = (hit --[[@as temper-regex-engine.nfa.engine.Hit]]).end_
          from = (hit --[[@as temper-regex-engine.nfa.engine.Hit]]).end_ == (hit --[[@as temper-regex-engine.nfa.engine.Hit]]).begin and temper.string_next(str, (hit --[[@as temper-regex-engine.nfa.engine.Hit]]).end_) or (hit --[[@as temper-regex-engine.nfa.engine.Hit]]).end_
        end
      else
        break
      end
    end
    temper.listbuilder_add(ret, temper.string_slice(str, last, temper.string_end(str)))
    return ret
  end
  
  ---@param this temper-regex-engine.nfa.engine.Engine
  ---@param str string
  ---@param start integer
  ---@return boolean
  function Engine.methods.found(this, str, start)
    local scanner = this.scan
    if not temper.is_null(scanner) then
      return (scanner --[[@as temper-regex-engine.nfa.engine.Scan]])(str, start) ~= -1
    else
      return not temper.is_null(this:searchFrom(str, start))
    end
  end
  
  ---@param this temper-regex-engine.nfa.engine.Engine
  ---@param str string
  ---@param begin? integer|temper.Null
  ---@return std.regex.Match
  function Engine.methods.find(this, str, begin)
    if temper.is_null(begin) then
      begin = 1
    end
    ---@cast begin integer
    local hit = this:search(str, begin)
    if not temper.is_null(hit) then
      return buildMatch(str, hit --[[@as temper-regex-engine.nfa.engine.Hit]], this.groupNames)
    else
      return bogusMatch()
    end
  end
  
  return { Engine = Engine }
end
package.preload['temper-regex-engine/nfa/matcher'] = function()
  local temper = require("temper-core")
  local chr = require("temper-regex-engine/util").chr
  local inRanges = require("temper-regex-engine/ctype").inRanges
  local normalRanges = require("temper-regex-engine/ctype").normalRanges
  local isWordChar = require("temper-regex-engine/ctype").isWordChar
  local BitVector = require("std/collections").BitVector
  
  ---Gives a class's instances a `__tostring` that calls their `toString`.
  ---@param class temper.Type
  local function with_tostring(class)
    local construct = class.constructor
    ---@type table?
    local meta = nil
    class.constructor = function(this, ...)
      if meta == nil then
        meta = {}
        for k, v in _G.pairs(_G.getmetatable(this)) do
          meta[k] = v
        end
        meta.__tostring = function(self)
          return self:toString()
        end
      end
      _G.setmetatable(this, meta)
      construct(this, ...)
    end
  end
  
  ---@class temper-regex-engine.nfa.matcher.Matcher
  ---@field matches fun(self: temper-regex-engine.nfa.matcher.Matcher, str: string, index: integer): integer
  ---@field toString fun(self: temper-regex-engine.nfa.matcher.Matcher): string
  
  ---@class temper-regex-engine.nfa.matcher.Matcher.type: temper.Type
  local Matcher = temper.type("temper-regex-engine.nfa.matcher.Matcher")
  
  ---@class temper-regex-engine.nfa.matcher.SingleMatcher: temper-regex-engine.nfa.matcher.Matcher
  ---@field char integer
  ---@field matches fun(self: temper-regex-engine.nfa.matcher.SingleMatcher, str: string, index: integer): integer
  ---@field toString fun(self: temper-regex-engine.nfa.matcher.SingleMatcher): string
  
  ---@class temper-regex-engine.nfa.matcher.SingleMatcher.type: temper.Type
  ---@operator call: temper-regex-engine.nfa.matcher.SingleMatcher
  local SingleMatcher = temper.type("temper-regex-engine.nfa.matcher.SingleMatcher", Matcher)
  
  ---@param this temper-regex-engine.nfa.matcher.SingleMatcher
  ---@param char integer
  function SingleMatcher.constructor(this, char)
    this.char = char
  end
  
  ---@param this temper-regex-engine.nfa.matcher.SingleMatcher
  ---@param str string
  ---@param index integer
  ---@return integer
  function SingleMatcher.methods.matches(this, str, index)
    if index - temper.string_end(str) < 0 and this.char == temper.string_get(str, index) then
      return temper.string_next(str, index)
    else
      return -1
    end
  end
  
  ---@param this temper-regex-engine.nfa.matcher.SingleMatcher
  ---@return string
  function SingleMatcher.methods.toString(this)
    return chr(this.char)
  end
  
  with_tostring(SingleMatcher)
  
  ---@param c integer
  ---@return temper-regex-engine.nfa.matcher.Matcher
  local function charCodeMatcher(c)
    return SingleMatcher(c)
  end
  
  ---@class temper-regex-engine.nfa.matcher.BeginMatcher: temper-regex-engine.nfa.matcher.Matcher
  ---@field matches fun(self: temper-regex-engine.nfa.matcher.BeginMatcher, str: string, index: integer): integer
  ---@field toString fun(self: temper-regex-engine.nfa.matcher.BeginMatcher): string
  
  ---@class temper-regex-engine.nfa.matcher.BeginMatcher.type: temper.Type
  ---@operator call: temper-regex-engine.nfa.matcher.BeginMatcher
  local BeginMatcher = temper.type("temper-regex-engine.nfa.matcher.BeginMatcher", Matcher)
  
  ---@param this temper-regex-engine.nfa.matcher.BeginMatcher
  function BeginMatcher.constructor(this)
  end
  
  ---@param this temper-regex-engine.nfa.matcher.BeginMatcher
  ---@param str string
  ---@param index integer
  ---@return integer
  function BeginMatcher.methods.matches(this, str, index)
    if index - 1 == 0 then
      return index
    else
      return -1
    end
  end
  
  ---@param this temper-regex-engine.nfa.matcher.BeginMatcher
  ---@return string
  function BeginMatcher.methods.toString(this)
    return "^"
  end
  
  with_tostring(BeginMatcher)
  
  ---@class temper-regex-engine.nfa.matcher.EndMatcher: temper-regex-engine.nfa.matcher.Matcher
  ---@field matches fun(self: temper-regex-engine.nfa.matcher.EndMatcher, str: string, index: integer): integer
  ---@field toString fun(self: temper-regex-engine.nfa.matcher.EndMatcher): string
  
  ---@class temper-regex-engine.nfa.matcher.EndMatcher.type: temper.Type
  ---@operator call: temper-regex-engine.nfa.matcher.EndMatcher
  local EndMatcher = temper.type("temper-regex-engine.nfa.matcher.EndMatcher", Matcher)
  
  ---@param this temper-regex-engine.nfa.matcher.EndMatcher
  function EndMatcher.constructor(this)
  end
  
  ---@param this temper-regex-engine.nfa.matcher.EndMatcher
  ---@param str string
  ---@param index integer
  ---@return integer
  function EndMatcher.methods.matches(this, str, index)
    if index - temper.string_end(str) == 0 then
      return index
    else
      return -1
    end
  end
  
  ---@param this temper-regex-engine.nfa.matcher.EndMatcher
  ---@return string
  function EndMatcher.methods.toString(this)
    return "$"
  end
  
  with_tostring(EndMatcher)
  
  ---@class temper-regex-engine.nfa.matcher.WordBoundaryMatcher: temper-regex-engine.nfa.matcher.Matcher
  ---@field matches fun(self: temper-regex-engine.nfa.matcher.WordBoundaryMatcher, str: string, index: integer): integer
  ---@field toString fun(self: temper-regex-engine.nfa.matcher.WordBoundaryMatcher): string
  
  ---@class temper-regex-engine.nfa.matcher.WordBoundaryMatcher.type: temper.Type
  ---@operator call: temper-regex-engine.nfa.matcher.WordBoundaryMatcher
  local WordBoundaryMatcher = temper.type("temper-regex-engine.nfa.matcher.WordBoundaryMatcher", Matcher)
  
  ---@param this temper-regex-engine.nfa.matcher.WordBoundaryMatcher
  function WordBoundaryMatcher.constructor(this)
  end
  
  ---@param this temper-regex-engine.nfa.matcher.WordBoundaryMatcher
  ---@param str string
  ---@param index integer
  ---@return integer
  function WordBoundaryMatcher.methods.matches(this, str, index)
    if (index - 1 > 0 and isWordChar(temper.string_get(str, temper.string_prev(str, index)))) ~= (index - temper.string_end(str) < 0 and isWordChar(temper.string_get(str, index))) then
      return index
    else
      return -1
    end
  end
  
  ---@param this temper-regex-engine.nfa.matcher.WordBoundaryMatcher
  ---@return string
  function WordBoundaryMatcher.methods.toString(this)
    return "\\b"
  end
  
  with_tostring(WordBoundaryMatcher)
  
  ---@param ranges integer[]
  ---@return temper.BitVector
  local function asciiBits(ranges)
    local bits = temper.bitvector_constructor(128)
    do
      local i = 0
      while i < 128 do
        temper.bitvector_set(bits, i, inRanges(ranges, i))
        i = temper.int32_add(i, 1)
      end
    end
    return bits
  end
  
  ---@class temper-regex-engine.nfa.matcher.ContainsMatcher: temper-regex-engine.nfa.matcher.Matcher
  ---@field ranges integer[]
  ---@field want boolean
  ---@field ascii temper.BitVector
  ---@field has fun(self: temper-regex-engine.nfa.matcher.ContainsMatcher, code: integer): boolean
  ---@field matches fun(self: temper-regex-engine.nfa.matcher.ContainsMatcher, str: string, index: integer): integer
  ---@field toString fun(self: temper-regex-engine.nfa.matcher.ContainsMatcher): string
  
  ---@class temper-regex-engine.nfa.matcher.ContainsMatcher.type: temper.Type
  ---@operator call: temper-regex-engine.nfa.matcher.ContainsMatcher
  local ContainsMatcher = temper.type("temper-regex-engine.nfa.matcher.ContainsMatcher", Matcher)
  
  ---@param this temper-regex-engine.nfa.matcher.ContainsMatcher
  ---@param ranges integer[]
  ---@param want boolean
  function ContainsMatcher.constructor(this, ranges, want)
    this.ranges = ranges
    this.want = want
    this.ascii = asciiBits(this.ranges)
  end
  
  ---@param this temper-regex-engine.nfa.matcher.ContainsMatcher
  ---@param code integer
  ---@return boolean
  function ContainsMatcher.methods.has(this, code)
    if code < 128 then
      return temper.bitvector_get(this.ascii, code)
    else
      return inRanges(this.ranges, code)
    end
  end
  
  ---@param this temper-regex-engine.nfa.matcher.ContainsMatcher
  ---@param str string
  ---@param index integer
  ---@return integer
  function ContainsMatcher.methods.matches(this, str, index)
    if index - temper.string_end(str) < 0 and this:has(temper.string_get(str, index)) == this.want then
      return temper.string_next(str, index)
    else
      return -1
    end
  end
  
  ---@param this temper-regex-engine.nfa.matcher.ContainsMatcher
  ---@return string
  function ContainsMatcher.methods.toString(this)
    local inner = temper.listbuilder_constructor()
    do
      local i = 0
      while temper.int32_add(i, 1) < temper.listed_length(this.ranges) do
        temper.listbuilder_add(inner, chr(temper.listed_get(this.ranges, i)))
        if temper.listed_get(this.ranges, temper.int32_add(i, 1)) ~= temper.listed_get(this.ranges, i) then
          temper.listbuilder_add(inner, "-" .. chr(temper.listed_get(this.ranges, temper.int32_add(i, 1))))
        end
        i = temper.int32_add(i, 2)
      end
    end
    local joined = temper.listed_join(inner, "", function(s) return s end)
    if not this.want then
      return "[^" .. joined .. "]"
    else
      return "[" .. joined .. "]"
    end
  end
  
  with_tostring(ContainsMatcher)
  
  ---@param ranges integer[]
  ---@param want boolean
  ---@return temper-regex-engine.nfa.matcher.Matcher
  local function fromRanges(ranges, want)
    local normal = normalRanges(ranges)
    if want and (temper.listed_length(normal) == 2 and temper.listed_get(normal, 0) == temper.listed_get(normal, 1)) then
      return SingleMatcher(temper.listed_get(normal, 0))
    end
    return ContainsMatcher(normal, want)
  end
  
  ---@class temper-regex-engine.nfa.matcher.StartGroupMatcher: temper-regex-engine.nfa.matcher.Matcher
  ---@field name string
  ---@field matches fun(self: temper-regex-engine.nfa.matcher.StartGroupMatcher, str: string, index: integer): integer
  ---@field toString fun(self: temper-regex-engine.nfa.matcher.StartGroupMatcher): string
  
  ---@class temper-regex-engine.nfa.matcher.StartGroupMatcher.type: temper.Type
  ---@operator call: temper-regex-engine.nfa.matcher.StartGroupMatcher
  local StartGroupMatcher = temper.type("temper-regex-engine.nfa.matcher.StartGroupMatcher", Matcher)
  
  ---@param this temper-regex-engine.nfa.matcher.StartGroupMatcher
  ---@param name string
  function StartGroupMatcher.constructor(this, name)
    this.name = name
  end
  
  ---@param this temper-regex-engine.nfa.matcher.StartGroupMatcher
  ---@param str string
  ---@param index integer
  ---@return integer
  function StartGroupMatcher.methods.matches(this, str, index)
    return index
  end
  
  ---@param this temper-regex-engine.nfa.matcher.StartGroupMatcher
  ---@return string
  function StartGroupMatcher.methods.toString(this)
    return "<" .. this.name .. ">"
  end
  
  with_tostring(StartGroupMatcher)
  
  ---@class temper-regex-engine.nfa.matcher.EndGroupMatcher: temper-regex-engine.nfa.matcher.Matcher
  ---@field name string
  ---@field matches fun(self: temper-regex-engine.nfa.matcher.EndGroupMatcher, str: string, index: integer): integer
  ---@field toString fun(self: temper-regex-engine.nfa.matcher.EndGroupMatcher): string
  
  ---@class temper-regex-engine.nfa.matcher.EndGroupMatcher.type: temper.Type
  ---@operator call: temper-regex-engine.nfa.matcher.EndGroupMatcher
  local EndGroupMatcher = temper.type("temper-regex-engine.nfa.matcher.EndGroupMatcher", Matcher)
  
  ---@param this temper-regex-engine.nfa.matcher.EndGroupMatcher
  ---@param name string
  function EndGroupMatcher.constructor(this, name)
    this.name = name
  end
  
  ---@param this temper-regex-engine.nfa.matcher.EndGroupMatcher
  ---@param str string
  ---@param index integer
  ---@return integer
  function EndGroupMatcher.methods.matches(this, str, index)
    return index
  end
  
  ---@param this temper-regex-engine.nfa.matcher.EndGroupMatcher
  ---@return string
  function EndGroupMatcher.methods.toString(this)
    return "</" .. this.name .. ">"
  end
  
  with_tostring(EndGroupMatcher)
  
  ---@class temper-regex-engine.nfa.matcher.EpsilonMatcher: temper-regex-engine.nfa.matcher.Matcher
  ---@field matches fun(self: temper-regex-engine.nfa.matcher.EpsilonMatcher, str: string, index: integer): integer
  ---@field toString fun(self: temper-regex-engine.nfa.matcher.EpsilonMatcher): string
  
  ---@class temper-regex-engine.nfa.matcher.EpsilonMatcher.type: temper.Type
  ---@operator call: temper-regex-engine.nfa.matcher.EpsilonMatcher
  local EpsilonMatcher = temper.type("temper-regex-engine.nfa.matcher.EpsilonMatcher", Matcher)
  
  ---@param this temper-regex-engine.nfa.matcher.EpsilonMatcher
  function EpsilonMatcher.constructor(this)
  end
  
  ---@param this temper-regex-engine.nfa.matcher.EpsilonMatcher
  ---@param str string
  ---@param index integer
  ---@return integer
  function EpsilonMatcher.methods.matches(this, str, index)
    return index
  end
  
  ---@param this temper-regex-engine.nfa.matcher.EpsilonMatcher
  ---@return string
  function EpsilonMatcher.methods.toString(this)
    return "ε"
  end
  
  with_tostring(EpsilonMatcher)
  
  return {
    Matcher = Matcher,
    SingleMatcher = SingleMatcher,
    charCodeMatcher = charCodeMatcher,
    BeginMatcher = BeginMatcher,
    EndMatcher = EndMatcher,
    WordBoundaryMatcher = WordBoundaryMatcher,
    ContainsMatcher = ContainsMatcher,
    fromRanges = fromRanges,
    StartGroupMatcher = StartGroupMatcher,
    EndGroupMatcher = EndGroupMatcher,
    EpsilonMatcher = EpsilonMatcher,
  }
end
package.preload['temper-regex-engine/nfa/nfa'] = function()
  local temper = require("temper-core")
  local TemperRegex = require("temper-regex-engine/regex").TemperRegex
  local digitRanges = require("temper-regex-engine/ctype").digitRanges
  local wordRanges = require("temper-regex-engine/ctype").wordRanges
  local spaceRanges = require("temper-regex-engine/ctype").spaceRanges
  local lineEndRanges = require("temper-regex-engine/ctype").lineEndRanges
  local Matcher = require("temper-regex-engine/nfa/matcher").Matcher
  local BeginMatcher = require("temper-regex-engine/nfa/matcher").BeginMatcher
  local EndMatcher = require("temper-regex-engine/nfa/matcher").EndMatcher
  local WordBoundaryMatcher = require("temper-regex-engine/nfa/matcher").WordBoundaryMatcher
  local StartGroupMatcher = require("temper-regex-engine/nfa/matcher").StartGroupMatcher
  local EndGroupMatcher = require("temper-regex-engine/nfa/matcher").EndGroupMatcher
  local charCodeMatcher = require("temper-regex-engine/nfa/matcher").charCodeMatcher
  local fromRanges = require("temper-regex-engine/nfa/matcher").fromRanges
  local State = require("temper-regex-engine/nfa/state").State
  local Engine = require("temper-regex-engine/nfa/engine").Engine
  local Table = require("temper-regex-engine/dfa/dfa").Table
  local DFA = require("temper-regex-engine/dfa/dfa").DFA
  local Lua = require("temper-regex-engine/dfa/lua").Lua
  local Javascript = require("temper-regex-engine/dfa/javascript").Javascript
  local Match = require("std/regex").Match
  local RegexNode = require("std/regex").RegexNode
  local Or = require("std/regex").Or
  local Capture = require("std/regex").Capture
  local CodePoints = require("std/regex").CodePoints
  local CodePart = require("std/regex").CodePart
  local CodeSet = require("std/regex").CodeSet
  local CodeRange = require("std/regex").CodeRange
  local Repeat = require("std/regex").Repeat
  local Sequence = require("std/regex").Sequence
  local Begin = require("std/regex").Begin
  local Dot = require("std/regex").Dot
  local End = require("std/regex").End
  local WordBoundary = require("std/regex").WordBoundary
  local SpecialSet = require("std/regex").SpecialSet
  local Digit = require("std/regex").Digit
  local Space = require("std/regex").Space
  
  local withScan
  
  ---@alias temper-regex-engine.nfa.nfa.ScanMaker fun(table_: temper-regex-engine.dfa.dfa.Table): temper-regex-engine.nfa.engine.Scan
  
  ---@alias temper-regex-engine.nfa.nfa.ScanLoader fun(source: string): temper-regex-engine.nfa.engine.Scan
  
  ---@param special std.regex.SpecialSet
  ---@return integer[]
  local function setRanges(special)
    if special:eq(Digit) then
      return digitRanges
    elseif special:eq(Space) then
      return spaceRanges
    else
      return wordRanges
    end
  end
  
  ---@class temper-regex-engine.nfa.nfa.TemperRegexNFA: temper-regex-engine.regex.TemperRegex
  ---@field engine temper-regex-engine.nfa.engine.Engine
  ---@field buildRegex fun(self: temper-regex-engine.nfa.nfa.TemperRegexNFA, regex: std.regex.RegexNode, input: temper-regex-engine.nfa.state.State, output: temper-regex-engine.nfa.state.State)
  ---@field replace fun(self: temper-regex-engine.nfa.nfa.TemperRegexNFA, text: string, format: std.regex.Replacer): string
  ---@field split fun(self: temper-regex-engine.nfa.nfa.TemperRegexNFA, text: string): string[]
  ---@field found fun(self: temper-regex-engine.nfa.nfa.TemperRegexNFA, text: string): boolean
  ---@field find fun(self: temper-regex-engine.nfa.nfa.TemperRegexNFA, text: string, begin?: integer|temper.Null): std.regex.Match
  
  ---@class temper-regex-engine.nfa.nfa.TemperRegexNFA.type: temper.Type
  ---@operator call: temper-regex-engine.nfa.nfa.TemperRegexNFA
  local TemperRegexNFA = temper.type("temper-regex-engine.nfa.nfa.TemperRegexNFA", TemperRegex)
  
  ---@param this temper-regex-engine.nfa.nfa.TemperRegexNFA
  ---@param engine temper-regex-engine.nfa.engine.Engine
  function TemperRegexNFA.constructor(this, engine)
    this.engine = engine
  end
  
  ---@param regex std.regex.RegexNode
  ---@return temper-regex-engine.nfa.nfa.TemperRegexNFA
  function TemperRegexNFA.fromRegex(regex)
    local nfa = TemperRegexNFA(Engine())
    nfa:buildRegex(regex, nfa.engine.startState, nfa.engine.endState)
    return nfa
  end
  
  ---@param regex std.regex.RegexNode
  ---@return temper-regex-engine.nfa.nfa.TemperRegexNFA
  function TemperRegexNFA.fromRegexDFA(regex)
    return withScan(regex, function(table_) return function(str, from) return table_:scan(str, from) end end)
  end
  
  ---@param regex std.regex.RegexNode
  ---@param load_ temper-regex-engine.nfa.nfa.ScanLoader
  ---@return temper-regex-engine.nfa.nfa.TemperRegexNFA
  function TemperRegexNFA.fromRegexLua(regex, load_)
    return withScan(regex, function(table_) return load_(Lua.fromTable(table_)) end)
  end
  
  ---@param regex std.regex.RegexNode
  ---@param load_ temper-regex-engine.nfa.nfa.ScanLoader
  ---@return temper-regex-engine.nfa.nfa.TemperRegexNFA
  function TemperRegexNFA.fromRegexJavascript(regex, load_)
    return withScan(regex, function(table_) return load_(Javascript.fromTable(table_)) end)
  end
  
  ---@param this temper-regex-engine.nfa.nfa.TemperRegexNFA
  ---@param regex std.regex.RegexNode
  ---@param input temper-regex-engine.nfa.state.State
  ---@param output temper-regex-engine.nfa.state.State
  function TemperRegexNFA.methods.buildRegex(this, regex, input, output)
    if temper.instance_of(regex, Capture) then
      this.engine:addGroupName((regex --[[@as std.regex.Capture]]).name)
      local mid1 = this.engine:newState()
      local mid2 = this.engine:newState()
      input:addNext(StartGroupMatcher((regex --[[@as std.regex.Capture]]).name), mid1)
      this:buildRegex((regex --[[@as std.regex.Capture]]).item, mid1, mid2)
      mid2:addNext(EndGroupMatcher((regex --[[@as std.regex.Capture]]).name), output)
    elseif temper.instance_of(regex, CodePoints) then
      if (regex --[[@as std.regex.CodePoints]]).value == "" then
        input:addNext(this.engine.epsilon, output)
      end
      local lastState = input
      local index = 1
      while temper.string_hasindex((regex --[[@as std.regex.CodePoints]]).value, index) do
        local chr = temper.string_get((regex --[[@as std.regex.CodePoints]]).value, index)
        index = temper.string_next((regex --[[@as std.regex.CodePoints]]).value, index)
        local curState = temper.string_hasindex((regex --[[@as std.regex.CodePoints]]).value, index) and this.engine:newState() or output
        lastState:addNext(charCodeMatcher(chr), curState)
        lastState = curState
      end
    elseif temper.instance_of(regex, CodeSet) then
      local ls = temper.listbuilder_constructor()
      do
        local j = 0
        while j < temper.list_length((regex --[[@as std.regex.CodeSet]]).items) do
          local subRegex = temper.list_get((regex --[[@as std.regex.CodeSet]]).items, j)
          if temper.instance_of(subRegex, CodeRange) then
            temper.listbuilder_add(ls, (subRegex --[[@as std.regex.CodeRange]]).min)
            temper.listbuilder_add(ls, (subRegex --[[@as std.regex.CodeRange]]).max)
          elseif temper.instance_of(subRegex, CodePoints) then
            local split = temper.string_split((subRegex --[[@as std.regex.CodePoints]]).value, "")
            do
              local i = 0
              while i < temper.list_length(split) do
                local code = temper.string_get(temper.list_get(split, i), 1)
                temper.listbuilder_add(ls, code)
                temper.listbuilder_add(ls, code)
                i = temper.int32_add(i, 1)
              end
            end
          elseif temper.instance_of(subRegex, SpecialSet) then
            temper.listbuilder_addall(ls, setRanges(subRegex --[[@as std.regex.SpecialSet]]))
          end
          j = temper.int32_add(j, 1)
        end
      end
      input:addNext(fromRanges(ls, not (regex --[[@as std.regex.CodeSet]]).negated), output)
    elseif temper.instance_of(regex, Or) then
      if temper.listed_isempty((regex --[[@as std.regex.Or]]).items) then
        input:addNext(this.engine.epsilon, output)
      end
      do
        local i = 0
        while i < temper.list_length((regex --[[@as std.regex.Or]]).items) do
          this:buildRegex(temper.list_get((regex --[[@as std.regex.Or]]).items, i), input, output)
          i = temper.int32_add(i, 1)
        end
      end
    elseif temper.instance_of(regex, Repeat) then
      local lastState = input
      do
        local i = 0
        while i < (regex --[[@as std.regex.Repeat]]).min do
          local curState = this.engine:newState()
          this:buildRegex((regex --[[@as std.regex.Repeat]]).item, lastState, curState)
          lastState = curState
          i = temper.int32_add(i, 1)
        end
      end
      local max = (regex --[[@as std.regex.Repeat]]).max
      if not temper.is_null(max) then
        do
          local i = (regex --[[@as std.regex.Repeat]]).min
          while i < (max --[[@as integer]]) do
            local curState = this.engine:newState()
            if (regex --[[@as std.regex.Repeat]]).reluctant then
              lastState:addNext(this.engine.epsilon, output)
              this:buildRegex((regex --[[@as std.regex.Repeat]]).item, lastState, curState)
            else
              this:buildRegex((regex --[[@as std.regex.Repeat]]).item, lastState, curState)
              lastState:addNext(this.engine.epsilon, output)
            end
            lastState = curState
            i = temper.int32_add(i, 1)
          end
        end
        lastState:addNext(this.engine.epsilon, output)
      else
        local loop = this.engine:newState()
        lastState:addNext(this.engine.epsilon, loop)
        if (regex --[[@as std.regex.Repeat]]).reluctant then
          loop:addNext(this.engine.epsilon, output)
          this:buildRegex((regex --[[@as std.regex.Repeat]]).item, loop, loop)
        else
          this:buildRegex((regex --[[@as std.regex.Repeat]]).item, loop, loop)
          loop:addNext(this.engine.epsilon, output)
        end
      end
    elseif temper.instance_of(regex, Sequence) then
      local items = (regex --[[@as std.regex.Sequence]]).items
      if temper.listed_isempty(items) then
        input:addNext(this.engine.epsilon, output)
      else
        local v1 = input
        do
          local i = 0
          while i < temper.list_length(items) do
            local v2 = temper.int32_add(i, 1) < temper.list_length(items) and this.engine:newState() or output
            this:buildRegex(temper.list_get(items, i), v1, v2)
            v1 = v2
            i = temper.int32_add(i, 1)
          end
        end
      end
    elseif regex:eq(Begin) then
      input:addNext(BeginMatcher(), output)
    elseif regex:eq(End) then
      input:addNext(EndMatcher(), output)
    elseif regex:eq(WordBoundary) then
      input:addNext(WordBoundaryMatcher(), output)
    elseif regex:eq(Dot) then
      input:addNext(fromRanges(lineEndRanges, false), output)
    elseif temper.instance_of(regex, SpecialSet) then
      input:addNext(fromRanges(setRanges(regex --[[@as std.regex.SpecialSet]]), true), output)
    end
  end
  
  ---@param this temper-regex-engine.nfa.nfa.TemperRegexNFA
  ---@param text string
  ---@param format std.regex.Replacer
  ---@return string
  function TemperRegexNFA.methods.replace(this, text, format)
    return this.engine:replace(text, format)
  end
  
  ---@param this temper-regex-engine.nfa.nfa.TemperRegexNFA
  ---@param text string
  ---@return string[]
  function TemperRegexNFA.methods.split(this, text)
    return this.engine:split(text)
  end
  
  ---@param this temper-regex-engine.nfa.nfa.TemperRegexNFA
  ---@param text string
  ---@return boolean
  function TemperRegexNFA.methods.found(this, text)
    return this.engine:found(text, 1)
  end
  
  ---@param this temper-regex-engine.nfa.nfa.TemperRegexNFA
  ---@param text string
  ---@param begin? integer|temper.Null
  ---@return std.regex.Match
  function TemperRegexNFA.methods.find(this, text, begin)
    if temper.is_null(begin) then
      begin = 1
    end
    ---@cast begin integer
    return this.engine:find(text, begin)
  end
  
  ---@param regex std.regex.RegexNode
  ---@param makeScan temper-regex-engine.nfa.nfa.ScanMaker
  ---@return temper-regex-engine.nfa.nfa.TemperRegexNFA
  function withScan(regex, makeScan)
    local nfa = TemperRegexNFA.fromRegex(regex)
    local dfa = DFA.fromEngine(nfa.engine)
    if not temper.is_null(dfa) then
      nfa.engine.scan = makeScan((dfa --[[@as temper-regex-engine.dfa.dfa.DFA]]).table)
    end
    return nfa
  end
  
  return { TemperRegexNFA = TemperRegexNFA }
end
package.preload['temper-regex-engine/nfa/stack'] = function()
  local temper = require("temper-core")
  local State = require("temper-regex-engine/nfa/state").State
  
  ---@class temper-regex-engine.nfa.stack.Span
  ---@field name string
  ---@field begin integer
  ---@field end_ integer|temper.Null
  ---@field rest temper-regex-engine.nfa.stack.Span|temper.Null
  
  ---@class temper-regex-engine.nfa.stack.Span.type: temper.Type
  ---@operator call: temper-regex-engine.nfa.stack.Span
  local Span = temper.type("temper-regex-engine.nfa.stack.Span")
  
  ---@param this temper-regex-engine.nfa.stack.Span
  ---@param name string
  ---@param begin integer
  ---@param end_ integer|temper.Null
  ---@param rest temper-regex-engine.nfa.stack.Span|temper.Null
  function Span.constructor(this, name, begin, end_, rest)
    this.name = name
    this.begin = begin
    this.end_ = end_
    this.rest = rest
  end
  
  ---@class temper-regex-engine.nfa.stack.StackSlot
  ---@field index integer
  ---@field pos integer
  ---@field state temper-regex-engine.nfa.state.State
  ---@field spans temper-regex-engine.nfa.stack.Span|temper.Null
  
  ---@class temper-regex-engine.nfa.stack.StackSlot.type: temper.Type
  ---@operator call: temper-regex-engine.nfa.stack.StackSlot
  local StackSlot = temper.type("temper-regex-engine.nfa.stack.StackSlot")
  
  ---@param this temper-regex-engine.nfa.stack.StackSlot
  ---@param index integer
  ---@param pos integer
  ---@param state temper-regex-engine.nfa.state.State
  ---@param spans temper-regex-engine.nfa.stack.Span|temper.Null
  function StackSlot.constructor(this, index, pos, state, spans)
    this.index = index
    this.pos = pos
    this.state = state
    this.spans = spans
  end
  
  return { Span = Span, StackSlot = StackSlot }
end
package.preload['temper-regex-engine/nfa/state'] = function()
  local temper = require("temper-core")
  local Matcher = require("temper-regex-engine/nfa/matcher").Matcher
  
  local Next
  
  ---@class temper-regex-engine.nfa.state.State
  ---@field id integer
  ---@field next temper-regex-engine.nfa.state.Next[]
  ---@field nextVar temper-regex-engine.nfa.state.Next[]
  ---@field incoming integer
  ---@field addNext fun(self: temper-regex-engine.nfa.state.State, matcher: temper-regex-engine.nfa.matcher.Matcher, toState: temper-regex-engine.nfa.state.State)
  ---@field addNextFirst fun(self: temper-regex-engine.nfa.state.State, matcher: temper-regex-engine.nfa.matcher.Matcher, toState: temper-regex-engine.nfa.state.State)
  
  ---@class temper-regex-engine.nfa.state.State.type: temper.Type
  ---@operator call: temper-regex-engine.nfa.state.State
  local State = temper.type("temper-regex-engine.nfa.state.State")
  
  ---@param this temper-regex-engine.nfa.state.State
  ---@return temper-regex-engine.nfa.state.Next[]
  function State.get.next(this)
    return this.nextVar
  end
  
  ---@param this temper-regex-engine.nfa.state.State
  ---@param id integer
  function State.constructor(this, id)
    this.id = id
    this.nextVar = temper.listbuilder_constructor()
    this.incoming = 0
  end
  
  ---@param this temper-regex-engine.nfa.state.State
  ---@param matcher temper-regex-engine.nfa.matcher.Matcher
  ---@param toState temper-regex-engine.nfa.state.State
  function State.methods.addNext(this, matcher, toState)
    temper.listbuilder_add(this.next, Next(toState, matcher))
    toState.incoming = temper.int32_add(toState.incoming, 1)
  end
  
  ---@param this temper-regex-engine.nfa.state.State
  ---@param matcher temper-regex-engine.nfa.matcher.Matcher
  ---@param toState temper-regex-engine.nfa.state.State
  function State.methods.addNextFirst(this, matcher, toState)
    local oldNext = this.next
    this.nextVar = temper.listbuilder_constructor()
    temper.listbuilder_add(this.next, Next(toState, matcher))
    toState.incoming = temper.int32_add(toState.incoming, 1)
    do
      local i = 0
      while i < temper.listbuilder_length(oldNext) do
        temper.listbuilder_add(this.next, temper.listed_get(oldNext, i))
        i = temper.int32_add(i, 1)
      end
    end
  end
  
  ---@class temper-regex-engine.nfa.state.Next
  ---@field toState temper-regex-engine.nfa.state.State
  ---@field matcher temper-regex-engine.nfa.matcher.Matcher
  
  ---@class temper-regex-engine.nfa.state.Next.type: temper.Type
  ---@operator call: temper-regex-engine.nfa.state.Next
  Next = temper.type("temper-regex-engine.nfa.state.Next")
  
  ---@param this temper-regex-engine.nfa.state.Next
  ---@param toState temper-regex-engine.nfa.state.State
  ---@param matcher temper-regex-engine.nfa.matcher.Matcher
  function Next.constructor(this, toState, matcher)
    this.toState = toState
    this.matcher = matcher
  end
  
  return { State = State, Next = Next }
end
package.preload['temper-regex-engine/regex'] = function()
  local temper = require("temper-core")
  local Match = require("std/regex").Match
  
  ---@class temper-regex-engine.regex.TemperRegex
  ---@field replace fun(self: temper-regex-engine.regex.TemperRegex, text: string, format: std.regex.Replacer): string
  ---@field split fun(self: temper-regex-engine.regex.TemperRegex, text: string): string[]
  ---@field found fun(self: temper-regex-engine.regex.TemperRegex, text: string): boolean
  ---@field find fun(self: temper-regex-engine.regex.TemperRegex, text: string, begin: integer|temper.Null): std.regex.Match
  
  ---@class temper-regex-engine.regex.TemperRegex.type: temper.Type
  local TemperRegex = temper.type("temper-regex-engine.regex.TemperRegex")
  
  return { TemperRegex = TemperRegex }
end
package.preload['temper-regex-engine/util'] = function()
  local temper = require("temper-core")
  local Match = require("std/regex").Match
  local RegexNode = require("std/regex").RegexNode
  local Or = require("std/regex").Or
  local Capture = require("std/regex").Capture
  local CodePoints = require("std/regex").CodePoints
  local CodePart = require("std/regex").CodePart
  local CodeSet = require("std/regex").CodeSet
  local CodeRange = require("std/regex").CodeRange
  local Repeat = require("std/regex").Repeat
  local Special = require("std/regex").Special
  local Sequence = require("std/regex").Sequence
  local Begin = require("std/regex").Begin
  local Dot = require("std/regex").Dot
  local End = require("std/regex").End
  local WordBoundary = require("std/regex").WordBoundary
  local Digit = require("std/regex").Digit
  local Space = require("std/regex").Space
  local Word = require("std/regex").Word
  local Group = require("std/regex").Group
  
  local regexToString
  
  ---@class temper-regex-engine.util.RegexToStringError
  ---@field message string
  ---@field cause any
  
  ---@class temper-regex-engine.util.RegexToStringError.type: temper.Type
  local RegexToStringError = temper.error_type("temper-regex-engine.util.RegexToStringError")
  
  ---@class temper-regex-engine.util.UnwritableNode: temper-regex-engine.util.RegexToStringError
  ---@field message string
  
  ---@class temper-regex-engine.util.UnwritableNode.type: temper.Type
  ---@operator call: temper-regex-engine.util.UnwritableNode
  local UnwritableNode = temper.type("temper-regex-engine.util.UnwritableNode", RegexToStringError)
  
  ---@param this temper-regex-engine.util.UnwritableNode
  function UnwritableNode.constructor(this)
  end
  
  ---@param this temper-regex-engine.util.UnwritableNode
  ---@return string
  function UnwritableNode.get.message(this)
    return "unwritable node"
  end
  
  ---@param ret table<string, boolean>
  ---@param ent std.regex.RegexNode
  local function addAlternatives(ret, ent)
    if temper.instance_of(ent, Or) then
      do
        local i = 0
        while i < temper.list_length((ent --[[@as std.regex.Or]]).items) do
          addAlternatives(ret, temper.list_get((ent --[[@as std.regex.Or]]).items, i))
          i = temper.int32_add(i, 1)
        end
      end
    else
      temper.mapbuilder_set(ret, regexToString(ent), true)
    end
  end
  
  ---@param base std.regex.RegexNode
  ---@return string
  function regexToString(base)
    if temper.instance_of(base, Capture) then
      return "(?" .. (base --[[@as std.regex.Capture]]).name .. "=" .. regexToString((base --[[@as std.regex.Capture]]).item) .. ")"
    elseif temper.instance_of(base, CodePoints) then
      return (base --[[@as std.regex.CodePoints]]).value
    elseif temper.instance_of(base, CodeSet) then
      local ret = temper.listbuilder_constructor()
      do
        local j = 0
        while j < temper.list_length((base --[[@as std.regex.CodeSet]]).items) do
          local subBase = temper.list_get((base --[[@as std.regex.CodeSet]]).items, j)
          if temper.instance_of(subBase, CodeRange) then
            ---@type string
            local min
            local t_1, failure = temper.catch(function()
              min = temper.string_fromcodepoint((subBase --[[@as std.regex.CodeRange]]).min)
            end, temper.InvalidCodePoint)
            if not t_1 then
              error(temper.with_cause(UnwritableNode(), failure))
            end
            ---@type string
            local max
            local t_2, failure2 = temper.catch(function()
              max = temper.string_fromcodepoint((subBase --[[@as std.regex.CodeRange]]).max)
            end, temper.InvalidCodePoint)
            if not t_2 then
              error(temper.with_cause(UnwritableNode(), failure2))
            end
            temper.listbuilder_add(ret, min .. "-" .. max)
          else
            temper.listbuilder_add(ret, regexToString(subBase))
          end
          j = temper.int32_add(j, 1)
        end
      end
      local inv = (base --[[@as std.regex.CodeSet]]).negated and "^" or ""
      return "[" .. inv .. temper.listed_join(ret, "", function(s) return s end) .. "]"
    elseif temper.instance_of(base, Or) then
      local ret = temper.mapbuilder_constructor()
      do
        local i = 0
        while i < temper.list_length((base --[[@as std.regex.Or]]).items) do
          addAlternatives(ret, temper.list_get((base --[[@as std.regex.Or]]).items, i))
          i = temper.int32_add(i, 1)
        end
      end
      local mid = temper.listed_join(temper.mapped_tolist(ret), "|", function(p) return p.key end)
      return "(?:" .. mid .. ")"
    elseif temper.instance_of(base, Repeat) then
      local mod = (base --[[@as std.regex.Repeat]]).min == 0 and (base --[[@as std.regex.Repeat]]).max == 1 and "?" or ((base --[[@as std.regex.Repeat]]).min == 0 and temper.is_null((base --[[@as std.regex.Repeat]]).max) and "*" or ((base --[[@as std.regex.Repeat]]).min == 1 and temper.is_null((base --[[@as std.regex.Repeat]]).max) and "+" or ((base --[[@as std.regex.Repeat]]).min == (base --[[@as std.regex.Repeat]]).max and "{" .. (base --[[@as std.regex.Repeat]]).min .. "}" or (temper.is_null((base --[[@as std.regex.Repeat]]).max) and "{" .. (base --[[@as std.regex.Repeat]]).min .. ",}" or "{" .. (base --[[@as std.regex.Repeat]]).min .. "," .. temper.cast_to_int((base --[[@as std.regex.Repeat]]).max) .. "}"))))
      local q = (base --[[@as std.regex.Repeat]]).reluctant and "?" or ""
      local str = regexToString((base --[[@as std.regex.Repeat]]).item)
      local item = (base --[[@as std.regex.Repeat]]).item
      ---@type string
      local string_
      if temper.instance_of(item, CodeSet) or (temper.instance_of(item, Or) or (temper.instance_of(item, Capture) or temper.instance_of(item, Special))) then
        string_ = str
      else
        ---@type string
        local string_2
        if temper.instance_of(item, CodePoints) then
          local value = (item --[[@as std.regex.CodePoints]]).value
          string_2 = temper.string_hasindex(value, 1) and not temper.string_hasindex(value, temper.string_next(value, 1)) and str or "(?:" .. str .. ")"
        else
          string_2 = "(?:" .. str .. ")"
        end
        string_ = string_2
      end
      local pat = string_
      return pat .. mod .. q
    elseif temper.instance_of(base, Sequence) then
      local strings = temper.listbuilder_constructor()
      do
        local i = 0
        while i < temper.list_length((base --[[@as std.regex.Sequence]]).items) do
          temper.listbuilder_add(strings, regexToString(temper.list_get((base --[[@as std.regex.Sequence]]).items, i)))
          i = temper.int32_add(i, 1)
        end
      end
      return temper.listed_join(strings, "", function(x) return x end)
    elseif base:eq(Begin) then
      return "^"
    elseif base:eq(Dot) then
      return "."
    elseif base:eq(End) then
      return "$"
    elseif base:eq(WordBoundary) then
      return "\\b"
    elseif base:eq(Digit) then
      return "\\d"
    elseif base:eq(Space) then
      return "\\s"
    elseif base:eq(Word) then
      return "\\w"
    else
      error(UnwritableNode())
    end
  end
  
  ---@return std.regex.Match
  local function bogusMatch()
    local bogusEnd = 1
    return Match(Group("", "", bogusEnd, bogusEnd), temper.map_constructor({}))
  end
  
  ---@param i integer
  ---@return string
  local function chr(i)
    ---@type string
    local t_1
    local t_2, failure = temper.catch(function()
      t_1 = temper.string_fromcodepoint(i)
    end, temper.InvalidCodePoint)
    if not t_2 then
      error("panic\ncaused by: " .. tostring(failure))
    end
    return t_1
  end
  
  return {
    RegexToStringError = RegexToStringError,
    UnwritableNode = UnwritableNode,
    regexToString = regexToString,
    bogusMatch = bogusMatch,
    chr = chr,
  }
end
