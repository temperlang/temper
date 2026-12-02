local temper = require("temper-core")

local function fn()
  local t, failure = temper.catch(function()
    local b = temper.promisebuilder_constructor()
    temper.promisebuilder_complete(b, "Completed synchronously")
    temper.log(temper.promisebuilder_promise(b):await())
  end, temper.BrokenPromise)
  if not t then
    error("panic\ncaused by: " .. tostring(failure))
  end
  do
    local b2 = temper.promisebuilder_constructor()
    temper.promisebuilder_breakpromise(b2)
    ---@type string
    local t_1
    if not temper.catch(function()
      t_1 = temper.promisebuilder_promise(b2):await()
    end, temper.BrokenPromise) then
      t_1 = "Broken synchronously"
    end
    temper.log(t_1)
  end
  do
    local b2 = temper.promisebuilder_constructor()
    temper.promisebuilder_breakpromise(b2)
    ---@type string
    local t_2
    local t_3, e = temper.catch(function()
      t_2 = temper.promisebuilder_promise(b2):await()
    end, temper.BrokenPromise)
    if not t_3 then
      t_2 = "Caught " .. temper.error_message(e)
    end
    temper.log(t_2)
  end
  do
    local b2 = temper.promisebuilder_constructor()
    local function fn2()
      temper.promisebuilder_breakpromise(b2)
    end
    temper.async(temper.adapt_generator_fn(fn2))
    ---@type string
    local t
    local t_1, e = temper.catch(function()
      t = temper.promisebuilder_promise(b2):await()
    end, temper.BrokenPromise)
    if not t_1 then
      t = "Caught " .. temper.error_message(e) .. " later"
    end
    temper.log(t)
  end
  local t, failure2 = temper.catch(function()
    local b3 = temper.promisebuilder_constructor()
    local function fn3()
      temper.promisebuilder_complete(b3, "Completed asynchronously")
    end
    temper.async(temper.adapt_generator_fn(fn3))
    temper.log(temper.promisebuilder_promise(b3):await())
  end, temper.BrokenPromise)
  if not t then
    error("panic\ncaused by: " .. tostring(failure2))
  end
  local t_1, failure3 = temper.catch(function()
    local b4 = temper.promisebuilder_constructor()
    temper.promisebuilder_complete(b4, "Worth doing twice")
    temper.log(temper.promisebuilder_promise(b4):await())
    temper.log(temper.promisebuilder_promise(b4):await())
  end, temper.BrokenPromise)
  if not t_1 then
    error("panic\ncaused by: " .. tostring(failure3))
  end
  local t, failure4 = temper.catch(function()
    local a = temper.promisebuilder_constructor()
    local b5 = temper.promisebuilder_constructor()
    local function fn4()
      local t, failure5 = temper.catch(function()
        temper.promisebuilder_promise(b5):await()
      end, temper.BrokenPromise)
      if not t then
        error("panic\ncaused by: " .. tostring(failure5))
      end
      temper.log("After")
      temper.promisebuilder_complete(a, temper.empty())
    end
    temper.async(temper.adapt_generator_fn(fn4))
    local function fn5()
      temper.log("Before")
      temper.promisebuilder_complete(b5, temper.empty())
    end
    temper.async(temper.adapt_generator_fn(fn5))
    temper.promisebuilder_promise(a):await()
  end, temper.BrokenPromise)
  if not t then
    error("panic\ncaused by: " .. tostring(failure4))
  end
  if not temper.catch(function()
    temper.log("What is your favourite colour?")
    local b6 = temper.promisebuilder_constructor()
    temper.promisebuilder_complete(b6, "Blue")
    temper.promisebuilder_complete(b6, "No, yell...")
    temper.log(temper.promisebuilder_promise(b6):await())
  end, temper.BrokenPromise) then
  end
end

temper.async(temper.adapt_generator_fn(fn))

return {}
