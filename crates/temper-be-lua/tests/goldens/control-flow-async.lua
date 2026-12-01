local temper = require("temper-core")

local function fn()
  do
    local b = temper.promisebuilder_constructor()
    temper.promisebuilder_complete(b, "Completed synchronously")
    temper.log(temper.promisebuilder_promise(b):await())
  end
  do
    local b = temper.promisebuilder_constructor()
    local function fn2()
      temper.promisebuilder_complete(b, "Completed asynchronously")
    end
    temper.async(temper.adapt_generator_fn(fn2))
    temper.log(temper.promisebuilder_promise(b):await())
  end
  do
    local b = temper.promisebuilder_constructor()
    temper.promisebuilder_complete(b, "Worth doing twice")
    temper.log(temper.promisebuilder_promise(b):await())
    temper.log(temper.promisebuilder_promise(b):await())
  end
  do
    local a = temper.promisebuilder_constructor()
    local b = temper.promisebuilder_constructor()
    local function fn2()
      temper.promisebuilder_promise(b):await()
      temper.log("After")
      temper.promisebuilder_complete(a, temper.empty())
    end
    temper.async(temper.adapt_generator_fn(fn2))
    local function fn3()
      temper.log("Before")
      temper.promisebuilder_complete(b, temper.empty())
    end
    temper.async(temper.adapt_generator_fn(fn3))
    temper.promisebuilder_promise(a):await()
  end
  do
    temper.log("What is your favourite colour?")
    local b = temper.promisebuilder_constructor()
    temper.promisebuilder_complete(b, "Blue")
    temper.promisebuilder_complete(b, "No, yell...")
    temper.log(temper.promisebuilder_promise(b):await())
  end
end

temper.async(temper.adapt_generator_fn(fn))

return {}
