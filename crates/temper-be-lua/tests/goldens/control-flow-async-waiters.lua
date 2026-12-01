local temper = require("temper-core")

local function fn()
  do
    local b = temper.promisebuilder_constructor()
    local firstDone = temper.promisebuilder_constructor()
    local secondDone = temper.promisebuilder_constructor()
    local function fn2()
      local v = temper.promisebuilder_promise(b):await()
      temper.promisebuilder_complete(firstDone, v)
    end
    temper.async(temper.adapt_generator_fn(fn2))
    local function fn3()
      local v = temper.promisebuilder_promise(b):await()
      temper.promisebuilder_complete(secondDone, v)
    end
    temper.async(temper.adapt_generator_fn(fn3))
    local function fn4()
      temper.promisebuilder_complete(b, 7)
    end
    temper.async(temper.adapt_generator_fn(fn4))
    local first = temper.promisebuilder_promise(firstDone):await()
    local second = temper.promisebuilder_promise(secondDone):await()
    temper.log("after complete: first got " .. first .. ", second got " .. second)
  end
end

temper.async(temper.adapt_generator_fn(fn))

return {}
