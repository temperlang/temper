
local TEMPER_LUA_DEBUG_PCALL = TEMPER_LUA_DEBUG_PCALL

local temper = {}

local temper_meta = {}

function temper_meta.__index(tab, ent)
    error("bad connected key: " .. ent)
end

local map_key_order = {}

setmetatable(temper, temper_meta)

package.loaded['temper-core/prelude'] = temper

local error = error
local math = math
local next = next
local pairs = pairs
local pcall = pcall
local print = print
local rawget = rawget
local rawset = rawset
local require = require
local select = select
local setmetatable = setmetatable
local tonumber = tonumber
local tostring = tostring
local type = type
local load = load or loadstring

local coro_yield = coroutine.yield

local math_exp = math.exp
local math_floor = math.floor
local math_fmod = math.fmod
local math_huge = math.huge
local math_log = math.log
local math_max = math.max
local math_min = math.min
local math_modf = math.modf

local string_byte = string.byte
local string_char = string.char
local string_find = string.find
local string_format = string.format
local string_gsub = string.gsub
local string_len = string.len
local string_match = string.match
local string_sub = string.sub

local table_concat = concat or table.concat
local table_insert = table.insert
local table_remove = table.remove
local table_unpack = unpack or table.unpack

-- Panics for a 0-based index out of bounds of a list or string of
-- `length`, as core's docs say reading or writing there does, with the
-- message every backend gives for a list; for a string, in its own units
-- (here UTF-8 bytes). Unlike other backends', `orelse` still catches it,
-- as it does `panic()` (notes/kotlin-differences.md).
local function index_out_of_bounds(index, length)
    error("index " .. tostring(index) .. " out of bounds for length " .. tostring(length), 2)
end

function temper.wrap_func(f)
    return f
end

local temper_bit, temper_int
do
    local success, int
    success, int = pcall(require, "temper-core/intnew")
    if success then
        temper_bit = int.bitops
        temper_int = int.temper
    else
        local int = require("temper-core/intold")
        temper_bit = int.bitops
        temper_int = int.temper
    end
end
for k, v in pairs(temper_int) do
    temper[k] = v
end

function temper.codepoint_fallback(s, i)
    -- returns the codepoint and the index of the next character in the stream.
    local b0, b1, b2, b3
    b0 = string.byte(s, i)
    if b0 == nil then return 0xFFFD; end

    if b0 < 128 then return b0; end

    if b0 < 192 then return 0xFFFD; end

    if b0 < 224 then
        b1 = string.byte(s, i + 1)
        -- TODO: these checks should really be (b1 & 192) == 128
        if b1 == nil or b1 >= 192 then return 0xFFFD; end
        return (b0 - 192)*64 + b1%64
    end

    if b0 < 240 then
        b1 = string.byte(s, i + 1)
        b2 = string.byte(s, i + 2)
        if b2 == nil or b1 >= 192 or b2 >= 192 then return 0xFFFD; end
        return (b0 - 224)*4096 + b1%64*64 + b2%64
    end

    if b0 < 248 then
        b1 = string.byte(s, i + 1)
        b2 = string.byte(s, i + 2)
        b3 = string.byte(s, i + 3)
        if b3 == nil or b1 >= 192 or b2 >= 192 or b3 >= 192 then return 0xFFFD; end
        return (b0 - 240)*262144 + b1%64*4096 + b2%64*64 + b3%64
    end

    return 0xFFFD
end

local temper_utf8 = {}
if utf8 ~= nil then
    temper_utf8 = utf8
else
    temper_utf8 = {}

    function temper_utf8.char(code)
        if code <= 0x7F then
            return string_char(code)
        end

        if code <= 0x7FF then
            local b0 = 0xC0 + math_floor(code / 0x40)
            local b1 = 0x80 + (code % 0x40)
            return string_char(b0, b1)
        end

        if code <= 0xFFFF then
            local b0 = 0xE0 +  math_floor(code / 0x1000)
            local b1 = 0x80 + (math_floor(code / 0x40) % 0x40)
            local b2 = 0x80 + (code % 0x40)
            return string_char(b0, b1, b2)
        end

        if code <= 0x10FFFF then
            local code = code
            local b3= 0x80 + (code % 0x40)
            code       = math_floor(code / 0x40)
            local b2= 0x80 + (code % 0x40)
            code       = math_floor(code / 0x40)
            local b1= 0x80 + (code % 0x40)
            code       = math_floor(code / 0x40)
            local b0= 0xF0 + code

            return string_char(b0, b1, b2, b3)
        end

        temper.bubble("temper_utf8.char > 0x10FFFF")
    end

    -- Counts the bytes from `i` to `j` that start a character.
    function temper_utf8.len(str, i, j)
        str = string.sub(str, i or 1, j or -1)
        return select(2, string.gsub(str, "[^\128-\193]", ""))
    end

    function temper_utf8.codepoint(str, i)
        return temper.codepoint_fallback(str, i)
    end
end

temper.null = setmetatable({}, {
    __tostring = function()
        return "temper.null"
    end
})
temper.type_tag = setmetatable({}, {
    __tostring = function()
        return "temper.type_tag"
    end
})

function temper.null_to_nil(x)
    if x == temper.null then
        return nil
    end
    return x
end

temper.pos_inf = math_huge
temper.neg_inf = -math_huge
temper.nan = 0.0 / 0.0

local utf8len_tab = {1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 3, 4}

local function utf8len(str, index)
    local len = utf8len_tab[math_floor(string_byte(str, index) / 16) + 1]
    local max_len = string_len(str) - index + 1
    if len > max_len then
        return max_len
    else
        return len
    end
end

-- Yielding from inside `pcall`, as `await` and a generator's yield do
-- under `orelse`, works on Lua 5.2 and later and on LuaJIT, but not on
-- PUC Lua 5.1, whose `pcall` is a C function. There, as coxpcall does,
-- `pcall` in a coroutine runs its function in a coroutine of its own,
-- passing on what that yields and what resumes it, and
-- `blocked_coroutine` finds the coroutine that a yield really parks.
-- Elsewhere both are Lua's own, so nothing changes.
local coro_create = coroutine.create
local coro_resume = coroutine.resume
local coro_running = coroutine.running
local coro_status = coroutine.status
local yieldable_pcall = pcall
local blocked_coroutine = coro_running
do
    local probe = coro_create(function()
        pcall(coro_yield)
    end)
    coro_resume(probe)
    if coro_status(probe) ~= "suspended" then
        -- Each pcall's coroutine's caller, weakly held.
        local caller_of = setmetatable({}, { __mode = "k" })

        local function resumed(co, ok, ...)
            if not ok then
                return false, ...
            elseif coro_status(co) == "dead" then
                return true, ...
            end
            return resumed(co, coro_resume(co, coro_yield(...)))
        end

        function yieldable_pcall(f, ...)
            local caller = coro_running()
            if caller == nil then
                -- On the main thread, nothing can yield anyway.
                return pcall(f, ...)
            end
            local co = coro_create(f)
            caller_of[co] = caller
            return resumed(co, coro_resume(co, ...))
        end

        function blocked_coroutine()
            local co = coro_running()
            while caller_of[co] ~= nil do
                co = caller_of[co]
            end
            return co
        end
    end
end

do
    local bubble_meta = {
        __tostring = function(self)
            return tostring(self.msg or "Bubble")
        end
    }

    local bubble_object = setmetatable({
        msg = "Bubble"
    }, bubble_meta)

    if TEMPER_LUA_DEBUG_PCALL then
        function temper.pcall(f, ...)
            local res = {yieldable_pcall(f, ...)}
            if res[1] then
                return table_unpack(res)
            end
            if type(res[2]) ~= 'table' then
                io.stderr:write(res[2] .. '\n')
                error(res[2])
            else
                return table_unpack(res)
            end
        end
    else
        temper.pcall = yieldable_pcall
    end

    function temper.bubble(msg)
        if msg ~= nil then
            error(setmetatable({
                msg = msg
            }, bubble_meta))
        else
            error(bubble_object)
        end
    end
end

function temper.yield(...)
    coro_yield(...)
end

-- A generator is a coroutine behind a callable table. Calling it steps
-- the coroutine to its next yield, giving `true` and what it yielded, or
-- nothing once it's done, so Lua's generic `for` loops over it:
-- `for _ in generator do ... end`. A step that fails leaves it done, and
-- stepping it when done gives nothing again, rather than an error.
local generator_meta = {}

local function generator_stepped(self, co, ok, ...)
    if not ok then
        self.co = nil
        error((...), 0)
    end
    if coroutine.status(co) == "dead" then
        self.co = nil
        return
    end
    return true, ...
end

generator_meta.__call = function(self)
    local co = self.co
    if co == nil then
        return
    end
    return generator_stepped(self, co, coroutine.resume(co))
end

function temper.adapt_generator_fn(f)
    -- The factory's arguments go to `f` when the first step starts it.
    return function(...)
        local n, args = select("#", ...), { ... }
        local co = coroutine.create(function()
            return f(table_unpack(args, 1, n))
        end)
        return setmetatable({ co = co }, generator_meta)
    end
end

function temper.generator_next(f)
    return f()
end

-- Promises, for `async` blocks, which run as coroutines. An `await` of a
-- promise not yet settled parks the block's coroutine among the promise's
-- waiters, and settling it queues every waiter's resume, so the call that
-- settles it returns first, as in the interpreter and JS. One block runs
-- at a time, from one FIFO queue, which whatever queues work drains
-- unless a drain is running already: a block starts at once and runs
-- until its first pause, as nothing else drives it. Generated code calls
-- only `temper.async`, `await`, and the promise builders, never the
-- queue, so the queue stays swappable (one per isolate, say).
do
    local promise_methods = {}
    local promise_meta = { __index = promise_methods }

    -- The queue's steps are ready[first] to ready[last].
    local ready = {}
    local first, last = 1, 0
    local draining = false

    -- I/O in flight outside any turn, as std/net's requests: each source
    -- a function that waits for some of its I/O, blocking only if `block`,
    -- settles what completed, and says whether it has more in flight.
    -- When no step is ready, the drain waits on them, as nothing else
    -- drives them; a host with an event loop of its own plugs in a client
    -- that needs no source.
    local io_sources = {}

    local function wait_for_io()
        local busy = false
        local block = #io_sources == 1
        for i = 1, #io_sources do
            if io_sources[i](block) then
                busy = true
            end
        end
        return busy
    end

    function temper.add_io_source(source)
        io_sources[#io_sources + 1] = source
    end

    local function drain()
        if draining then
            return
        end
        draining = true
        while true do
            while first <= last do
                local step = ready[first]
                ready[first] = nil
                first = first + 1
                local ok, err = pcall(step)
                if not ok then
                    -- Not wedged by a failing step: the rest run next time.
                    draining = false
                    error(err, 0)
                end
            end
            -- Waiting on I/O may settle promises, queueing more steps.
            if not wait_for_io() and first > last then
                break
            end
        end
        draining = false
    end

    local function enqueue(step)
        last = last + 1
        ready[last] = step
    end

    local function settle(promise, broken, value)
        local waiters = promise.waiters
        if waiters == nil then
            -- Settled already, which stays.
            return
        end
        promise.waiters = nil
        promise.broken = broken
        promise.value = value
        for i = 1, #waiters do
            local co = waiters[i]
            enqueue(function()
                local ok, err = coro_resume(co)
                if not ok then
                    error(err, 0)
                end
            end)
        end
        drain()
    end

    -- The promise's value once it's settled, or a bubble if it's broken.
    function promise_methods:await()
        if self.waiters ~= nil then
            local co, main = blocked_coroutine()
            if co == nil or main then
                error("await outside an async block")
            end
            local waiters = self.waiters
            waiters[#waiters + 1] = co
            coro_yield()
        end
        if self.broken then
            temper.bubble()
        end
        return self.value
    end

    function temper.promisebuilder_constructor()
        return {
            promise = setmetatable({ waiters = {} }, promise_meta),
        }
    end

    function temper.promisebuilder_complete(builder, value)
        settle(builder.promise, false, value)
    end

    function temper.promisebuilder_breakpromise(builder)
        settle(builder.promise, true, nil)
    end

    function temper.promisebuilder_promise(builder)
        return builder.promise
    end

    -- std/net sends through a client, a table with `send(self, request,
    -- respond)`: `request` has `url`, `method`, and `body_content` and
    -- `body_mime_type` or nil; the client calls `respond` once, later or
    -- at once, with a response table (`status`, and `content_type` and
    -- `body_content` or nil), or with nil if no response came. The
    -- default is LuaSocket's `socket.http` (`luasocket_client`), and
    -- `temper.set_net_client(client)`, called once at the edge, plugs in
    -- another (nil restores the default).
    local net_client = nil

    local function luasocket_client()
        local ok, socket = pcall(require, "socket")
        local ok_http, http = pcall(require, "socket.http")
        local ok_ltn12, ltn12 = pcall(require, "ltn12")
        if not (ok and ok_http and ok_ltn12) then
            return nil
        end
        local table_insert = table.insert
        -- Whether a request can yield inside `http.request`, through
        -- `socket.protect`, a C function: not on Lua 5.1 or LuaJIT, where
        -- each request blocks until it's done instead.
        local can_yield = false
        if socket.protect ~= nil then
            local protected = socket.protect(function()
                coro_yield()
            end)
            local probe = coro_create(function()
                protected()
            end)
            coro_resume(probe)
            can_yield = coro_status(probe) == "suspended"
        end
        -- Requests in flight, each a coroutine running `http.request` over
        -- a socket that yields instead of blocking: waiting[co] is the
        -- socket and whether it waits to read ("r") or write ("w").
        local waiting = {}
        local count = 0
        local source_added = false

        local function step(co)
            waiting[co] = nil
            local ok_step, sock, mode = coro_resume(co)
            if not ok_step then
                error(sock, 0)
            elseif coro_status(co) ~= "dead" then
                waiting[co] = { sock = sock, mode = mode }
            end
        end

        -- A TCP socket for `http.request` whose waits yield to the source
        -- below, so a request never blocks a turn or other requests.
        local function yielding(tcp)
            tcp:settimeout(0)
            local wrapper = {}
            function wrapper:settimeout()
                return 1
            end
            function wrapper:connect(host, port)
                local done, err = tcp:connect(host, port)
                while not done do
                    if err ~= "timeout" and err ~= "Operation already in progress" then
                        if err == "already connected" then
                            return 1
                        end
                        return nil, err
                    end
                    coro_yield(tcp, "w")
                    done, err = tcp:connect(host, port)
                end
                return done
            end
            function wrapper:send(data, i, j)
                local from = i or 1
                while true do
                    local sent, err, last_sent = tcp:send(data, from, j)
                    if sent then
                        return sent
                    elseif err ~= "timeout" then
                        return nil, err, last_sent
                    end
                    from = last_sent + 1
                    coro_yield(tcp, "w")
                end
            end
            function wrapper:receive(pattern, prefix)
                local got = prefix
                while true do
                    local data, err, partial = tcp:receive(pattern, got)
                    if data then
                        return data
                    elseif err ~= "timeout" then
                        return nil, err, partial
                    end
                    got = partial
                    coro_yield(tcp, "r")
                end
            end
            function wrapper:close()
                return tcp:close()
            end
            return setmetatable(wrapper, {
                __index = function(_, key)
                    local method = tcp[key]
                    return function(_, ...)
                        return method(tcp, ...)
                    end
                end,
            })
        end

        local function source(block)
            if count == 0 then
                return false
            end
            local readers, writers = {}, {}
            for _, w in pairs(waiting) do
                table_insert(w.mode == "r" and readers or writers, w.sock)
            end
            -- Every request in flight is waiting, so blocking is safe.
            local can_read, can_write = socket.select(readers, writers, block and 1 or 0)
            local ready_socks = {}
            for _, s in ipairs(can_read or {}) do
                ready_socks[s] = true
            end
            for _, s in ipairs(can_write or {}) do
                ready_socks[s] = true
            end
            local resume = {}
            for co, w in pairs(waiting) do
                if ready_socks[w.sock] then
                    resume[#resume + 1] = co
                end
            end
            for _, co in ipairs(resume) do
                step(co)
            end
            return count > 0
        end

        local client = {}
        function client:send(request, respond)
            local co = coro_create(function()
                local chunks = {}
                local headers = {}
                local body = request.body_content
                if body ~= nil then
                    headers["content-length"] = tostring(#body)
                    if request.body_mime_type ~= nil then
                        headers["content-type"] = request.body_mime_type
                    end
                end
                local ok_request, one, status, got_headers = pcall(http.request, {
                    url = request.url,
                    method = request.method,
                    headers = headers,
                    source = body and ltn12.source.string(body) or nil,
                    sink = ltn12.sink.table(chunks),
                    create = can_yield and function()
                        return yielding(socket.tcp())
                    end or nil,
                })
                count = count - 1
                -- 1, the status, and the headers, or nil and why.
                if ok_request and one == 1 and type(status) == "number" then
                    respond({
                        status = status,
                        content_type = got_headers and got_headers["content-type"],
                        body_content = table_concat(chunks),
                    })
                else
                    respond(nil)
                end
            end)
            if not source_added then
                source_added = true
                temper.add_io_source(source)
            end
            count = count + 1
            step(co)
        end
        return client
    end

    function temper.set_net_client(client)
        net_client = client
    end

    local default_client = false
    local net_warned = false

    local function current_client()
        if net_client ~= nil then
            return net_client
        end
        if default_client == false then
            default_client = luasocket_client()
        end
        return default_client
    end

    function temper.sendrequest(url, method, body_content, body_mime_type)
        local builder = temper.promisebuilder_constructor()
        local client = current_client()
        if client == nil then
            -- A broken promise, as std says a backend that can't send
            -- gives, and why, once.
            if not net_warned then
                net_warned = true
                io.stderr:write("std/net: no client: install LuaSocket, or call temper.set_net_client\n")
            end
            temper.promisebuilder_breakpromise(builder)
            return builder.promise
        end
        client:send({
            url = url,
            method = method,
            body_content = temper.null_to_nil(body_content),
            body_mime_type = temper.null_to_nil(body_mime_type),
        }, function(response)
            if response == nil then
                temper.promisebuilder_breakpromise(builder)
            else
                temper.promisebuilder_complete(builder, response)
            end
        end)
        return builder.promise
    end

    function temper.netresponse_status(response)
        return response.status
    end

    function temper.netresponse_contenttype(response)
        local content_type = response.content_type
        return content_type == nil and temper.null or content_type
    end

    function temper.netresponse_bodycontent(response)
        local builder = temper.promisebuilder_constructor()
        local body = response.body_content
        temper.promisebuilder_complete(builder, body == nil and temper.null or body)
        return builder.promise
    end

    function temper.async(generator_factory)
        local generator = generator_factory()
        enqueue(function()
            generator()
        end)
        drain()
    end
end

do
    local inst_meta = {
        __index = function(self, k)
            local tab = rawget(self, temper.type_tag)
            local getter = tab.get[k]
            if getter ~= nil then
                return getter(self, k)
            end
            local method = tab.methods[k]
            if method ~= nil then
                return method
            end
            local value = rawget(self, k)
            if value ~= nil then
                return value
            end
            temper.bubble("no such key, getter, or method on " .. tab.typename .. ": " .. k)
        end,
        __newindex = function(self, k, v)
            local tab = rawget(self, temper.type_tag)
            local setter = tab.set[k]
            if setter ~= nil then
                return setter(self, v)
            else
                return rawset(self, k, v)
            end
        end
    }

    local type_meta = {
        __call = function(self, ...)
            local inst = {}
            inst[temper.type_tag] = self
            setmetatable(inst, inst_meta)
            self.constructor(inst, ...)
            return inst
        end,
        __index = {
            constructor = function(self)
            end
        },
        __tostring = function(self)
            return self.typename
        end
    }

    function temper.type(typename, ...)
        local get = {}
        local set = {}
        local methods = {}
        local super = {}

        for i = select('#', ...), 1, -1 do
            local t = select(i, ...)
            for k, v in pairs(t.get) do
                get[k] = v
            end
            for k, v in pairs(t.set) do
                set[k] = v
            end
            for k, v in pairs(t.methods) do
                methods[k] = v
            end
            for k, v in pairs(t.super) do
                super[k] = true
            end
        end

        local tab = {
            get = get,
            set = set,
            methods = methods,
            super = super,
            typename = typename
        }

        tab.super[typename] = true

        setmetatable(tab, type_meta)

        return tab
    end
end

-- Math constants which we leave as functions for now for convenience.

do
    local e = math.exp(1)
    function temper.float64_e()
        return e
    end
end

do
    local pi = math.pi
    function temper.float64_pi()
        return pi
    end
end

-- Easy functions that are already supported well in builtin lua math.

temper.float64_abs = math.abs
temper.float64_acos = math.acos
temper.float64_asin = math.asin
temper.float64_atan = math.atan
temper.float64_ceil = math.ceil
temper.float64_cos = math.cos
temper.float64_exp = math.exp
temper.float64_floor = math.floor
temper.float64_log = math.log
temper.float64_sin = math.sin
temper.float64_sqrt = math.sqrt
temper.float64_tan = math.tan

-- Functions that take more effort.

if math.atan(1, -1) > 1 then
    -- Must be newer lua with optional-arg atan.
    temper.float64_atan2 = math.atan
else
    temper.float64_atan2 = math.atan2
end

if math.cosh ~= nil then
    -- Officially deprecated but might be available.
    temper.float64_cosh = math.cosh
else
    function temper.float64_cosh(x)
        -- TODO Numerical stability?
        return (math_exp(x) + math_exp(-x)) * 0.5
    end
end

function temper.float64_expm1(x)
    return math_exp(x) - 1
end

-- Lua 5.1's math.log takes no base, and 5.4 has no math.log10.
local math_log10 = math.log10 or function(x)
    return math_log(x, 10)
end

function temper.float64_log10(x)
    return math_log10(x)
end

function temper.float64_log1p(x)
    return math_log(x + 1)
end

function temper.float64_max(x, y)
    -- NaN if either is NaN. Lua 5.x's `math.max` keeps a NaN first
    -- argument, but LuaJIT's drops it, so check both.
    if x ~= x then
        return x
    elseif y ~= y then
        return y
    else
        return math_max(x, y)
    end
end

function temper.float64_min(x, y)
    -- NaN if either is NaN. Lua 5.x's `math.min` keeps a NaN first
    -- argument, but LuaJIT's drops it, so check both.
    if x ~= x then
        return x
    elseif y ~= y then
        return y
    else
        return math_min(x, y)
    end
end

function temper.float64_near(x, y, rel_tol, abs_tol)
    rel_tol = temper.null_to_nil(rel_tol) or 1e-9
    abs_tol = temper.null_to_nil(abs_tol) or 0.0
    -- Equal by Temper's `==`, so NaN is near NaN, or finite and within the
    -- margin, which a NaN margin never is: `float64_max` keeps NaN.
    local scale = temper.float64_max(temper.float64_abs(x), temper.float64_abs(y))
    local margin = temper.float64_max(scale * rel_tol, abs_tol)
    if temper.float_eq(x, y) then
        return true
    end
    if x == math_huge or x == -math_huge or y == math_huge or y == -math_huge then
        return false
    end
    return temper.float64_abs(x - y) <= margin
end

function temper.float64_round(x)
    -- TODO Do we worry about rounding modes?
    return math_floor(x + 0.5)
end

function temper.float64_sign(x)
    if x == 0 or x ~= x then
        -- Maintain sign for 0 and nan.
        return x
    elseif x < 0 then
        return -1.0
    else
        return 1.0
    end
end

if math.sinh ~= nil then
    -- Officially deprecated but might be available.
    temper.float64_sinh = math.sinh
else
    function temper.float64_sinh(x)
        -- TODO Numerical stability?
        return (math_exp(x) - math_exp(-x)) * 0.5
    end
end

if math.tanh ~= nil then
    -- Officially deprecated but might be available.
    temper.float64_tanh = math.tanh
else
    function temper.float64_tanh(x)
        -- TODO Numerical stability?
        local e2x = math_exp(2 * x)
        return (e2x - 1) / (e2x + 1)
    end
end

-- Other float functions.

function temper.float64_tostring(n)
    if n == nil or n ~= n then
        return "NaN"
    elseif n == math_huge then
        return "Infinity"
    elseif n == -math_huge then
        return "-Infinity"
    elseif n == 0 then
        local ret = tostring(n)
        if not string_find(ret, '.', 1, true) then
            ret = ret .. '.0'
        end
        return ret
    else
        local s = string_format("%.16g", n)
        -- Presumes we never see "N.0+" but possibly "N.M0+". TODO Examples?
        s = string_gsub(s, "0+e", "e")
        -- Ensure ".0" on integer significand.
        if string_find(s, ".", nil, true) == nil then
            if string_find(s, "e") then
                s = string_gsub(s, "e", ".0e")
            else
                s = s .. ".0"
            end
        end
        -- Strip leading exponent zeros on windows or elsewhere.
        s = string_gsub(s, "([eE][-+]?)0+(%d)", "%1%2")
        return s
    end
end

temper.int32_max = math_max
temper.int32_min = math_min

temper.int32_maxvalue = 0x7fffffff
temper.int32_minvalue = -0x80000000

function temper.is_safe_int32(n)
    return temper.int32_minvalue <= n and n <= temper.int32_maxvalue
end

function temper.is_safe_integer(n)
    local ret, _ = temper.pcall(function()
        return string_format("%i", n)
    end)
    return ret
end

function temper.float64_toint32(n)
    local ret = 0
    if n < 0 then
        ret = -math_floor(-n)
    else
        ret = math_floor(n)
    end
    if temper.is_safe_int32(ret) then
        return ret
    else
        return temper.bubble("core.type Float64.toInt32() failed")
    end
end

function temper.float64_toint32unsafe(n)
    if n < 0 then
        return -math_floor(-n)
    else
        return math_floor(n)
    end
end

-- Other functions.

function temper.listof(...)
    return {...}
end

-- A list literal too long for one function, whose constants Lua 5.1
-- limits, as its parts, each a list made by a function of its own.
function temper.list_of_parts(...)
    local all, n = {}, 0
    for p = 1, select('#', ...) do
        local part = select(p, ...)
        for i = 1, #part do
            all[n + i] = part[i]
        end
        n = n + #part
    end
    return all
end

function temper.listbuilder_constructor(list)
    local ret = {
        [temper.type_tag] = 'ListBuilder'
    }
    if list ~= nil then
        for i = 1, #list do
            ret[i] = list[i]
        end
    end
    return ret
end

function temper.list_length(list)
    if list == nil then
        return 0
    end
    return #list
end

function temper.queue_constructor()
    return {
        head = 1,
        tail = 1,
        [temper.type_tag] = 'Queue'
    }
end

function temper.queue_add(queue, obj)
    local tail = queue.tail
    queue[tail] = obj
    queue.tail = tail + 1
end

function temper.queue_isempty(queue)
    return queue.head == queue.tail
end

function temper.queue_removefirst(queue)
    local head = queue.head
    if head == queue.tail then
        -- Panics, as reading a list out of bounds does.
        index_out_of_bounds(0, 0)
    end
    local first = queue[head]
    queue.head = head + 1
    queue[head] = nil
    return first
end

function temper.empty()
    return {}
end

-- Walks (`map`, `filter`, `join`, `forEach`, and the `reduce`s) read
-- item 1, 2, 3, ... while the index is at most the list's length at that
-- moment, so a callback that changes the builder it walks sees its
-- changes as they happen. A list never holds nil (Temper's null is
-- `temper.null`), so each reads the next item ahead and ends at the
-- first nil, past the end, rather than reading `#list` for each item,
-- which LuaJIT doesn't hoist and finds by binary search where the
-- table's array part isn't full.

do
    local function temper_reduce_from_index(list, initial, index, accumulate)
        local result = initial
        local i = index
        local item = list[i]
        while item ~= nil do
            result = accumulate(result, item)
            i = i + 1
            item = list[i]
        end
        return result
    end

    function temper.listed_reduce(list, accumulate)
        local initial = temper.listed_get(list, 0)
        return temper_reduce_from_index(list, initial, 2, accumulate)
    end

    function temper.listed_reducefrom(list, initial, accumulate)
        return temper_reduce_from_index(list, initial, 1, accumulate)
    end

    -- From the 0-based `index`, none past the end; a negative index fails
    -- as `listed_get` does.
    function temper.listed_reducefromindex(list, initial, index, accumulate)
        if index < 0 then
            temper.listed_get(list, index)
        end
        return temper_reduce_from_index(list, initial, index + 1, accumulate)
    end
end

function temper.listed_slice(list, start, stop)
    local len = #list
    start = temper.null_to_nil(start) or 0
    stop = temper.null_to_nil(stop) or len
    if start < 0 then
        start = 0
    end
    if stop > len then
        stop = len
    end
    local ret = {}
    local head = 1
    for i = start + 1, stop do
        ret[head] = list[i]
        head = head + 1
    end
    return ret
end

function temper.listed_sorted(list, compare)
    local ret = temper.list_tolistbuilder(list)
    temper.listbuilder_sort(ret, compare)
    return ret
end

do
    local function temper_length(list)
        return #list
    end

    temper.list_length = temper_length
    temper.listed_length = temper_length
    temper.listbuilder_length = temper_length
end

do
    local function temper_tolist(list)
        if list == nil then
            return {}
        end
        local ret = {}
        for i = 1, #list do
            ret[i] = list[i]
        end
        return ret
    end

    temper.list_tolist = temper_tolist
    temper.listed_tolist = temper_tolist
    temper.listbuilder_tolist = temper_tolist
    temper.list_tolistbuilder = temper_tolist
    temper.listed_tolistbuilder = temper_tolist
    temper.listbuilder_tolistbuilder = temper_tolist
end

do
    local function temper_isempty(thing)
        return #thing == 0
    end

    temper.list_isempty = temper_isempty
    temper.listed_isempty = temper_isempty
    temper.listbuilder_isempty = temper_isempty
end

do
    local function temper_foreach(l, f)
        local i = 1
        local item = l[1]
        while item ~= nil do
            f(item)
            i = i + 1
            item = l[i]
        end
    end

    temper.list_foreach = temper_foreach
    temper.listed_foreach = temper_foreach
    temper.listbuilder_foreach = temper_foreach
end

function temper.listed_map(l, f)
    local r = {}
    local i = 1
    local item = l[1]
    while item ~= nil do
        r[i] = f(item)
        i = i + 1
        item = l[i]
    end
    return r
end

function temper.listed_filter(l, f)
    local ret = {}
    local head = 1
    local i = 1
    local cur = l[1]
    while cur ~= nil do
        if f(cur) then
            ret[head] = cur
            head = head + 1
        end
        i = i + 1
        cur = l[i]
    end
    return ret
end

function temper.listed_join(list, join, cb)
    local newlist = {}
    local i = 1
    local item = list[1]
    while item ~= nil do
        newlist[i] = tostring(cb(item))
        i = i + 1
        item = list[i]
    end
    return table_concat(newlist, join)
end

function temper.listed_getor(list, index, orvalue)
    local got = list[index + 1]
    if got == nil then
        return orvalue
    end
    return got
end

do
    local function temper_get(list, index)
        local got = list[index + 1]
        if got == nil then
            index_out_of_bounds(index, #list)
        end
        return got
    end

    temper.list_get = temper_get
    temper.listed_get = temper_get
end

do
    local function temper_get(mapped, index)
        local got = mapped[index]
        if got == nil then
            temper.bubble("core.type Mapped.get() no such key " .. tostring(index))
        end
        return got
    end

    temper.map_get = temper_get
    temper.mapped_get = temper_get
    temper.mapbuilder_get = temper_get
end

do
    local function temper_getor(mapped, index, otherwise)
        local got = mapped[index]
        if got == nil then
            return otherwise
        end
        return got
    end

    temper.map_getor = temper_getor
    temper.mapped_getor = temper_getor
    temper.mapbuilder_getor = temper_getor
end

function temper.mapped_has(mapped, key)
    return mapped[key] ~= nil
end

function temper.mapped_length(mapped)
    return #mapped[map_key_order]
end

function temper.mapped_keys(mapped)
    local list = {}
    local i = 1
    for k, v in temper.pairs(mapped) do
        list[i] = k
        i = i + 1
    end
    return list
end

function temper.mapped_values(mapped)
    local list = {}
    local i = 1
    for k, v in temper.pairs(mapped) do
        list[i] = v
        i = i + 1
    end
    return list
end

do
    -- One pass over the key order, with no iterator closure.
    local function temper_tolist(mapped)
        local key_order = rawget(mapped, map_key_order)
        local pair = temper.pair_constructor
        local list = {}
        for i = 1, #key_order do
            local k = key_order[i]
            list[i] = pair(k, rawget(mapped, k))
        end
        return list
    end

    temper.mapped_tolist = temper_tolist
    temper.mapped_tolistbuilder = temper_tolist
end

do
    local function temper_tolistwith(mapped, func)
        local list = {}
        local i = 1
        for k, v in temper.pairs(mapped) do
            list[i] = func(k, v)
            i = i + 1
        end
        return list
    end

    temper.mapped_tolistwith = temper_tolistwith
    temper.mapped_tolistbuilderwith = temper_tolistwith
end

function temper.mapped_foreach(mapped, func)
    for k, v in temper.pairs(mapped) do
        func(k, v)
    end
end

function temper.list_foreach(list, func)
    for _, v in ipairs(list) do
        func(v)
    end
end

function temper.listbuilder_set(list, index, value)
    -- Only a present value's slot, since a list holds no `nil`s.
    if list[index + 1] == nil then
        index_out_of_bounds(index, #list)
    end
    list[index + 1] = value
end

-- Defer loading powersort, because it also loads temper-core.
local powersort
-- Sorts a copy, as other backends do, so a comparison may read the
-- builder and change it: the sorted copy replaces a change that keeps its
-- length, and one that changes its length panics.
function temper.listbuilder_sort(list, compare)
    if powersort == nil then
        powersort = require("temper-core/powersort").powersort
    end
    local items = {}
    for i = 1, #list do
        items[i] = list[i]
    end
    powersort(items, compare)
    if #list ~= #items then
        error("ListBuilder changed length during sort")
    end
    for i = 1, #items do
        list[i] = items[i]
    end
end

function temper.import(mod, ent)
    return require(mod)[ent]
end

-- Removes `remove` values from `at`, both clamped to the builder's bounds,
-- as core says, and puts `new` in their place, moving the rest once each
-- way, so it takes time in proportion to the builder's length and the
-- new values', where removing and inserting one at a time took time in
-- proportion to their product.
function temper.listbuilder_splice(builder, at, remove, new)
    local len = #builder
    at = math.min(math.max(temper.null_to_nil(at) or 0, 0), len)
    remove = math.min(math.max(temper.null_to_nil(remove) or len, 0), len - at)
    new = temper.null_to_nil(new) or {}
    if new == builder then
        -- Its values as they were, before the removal changes them.
        new = temper.listbuilder_tolist(builder)
    end
    local ret = {}
    for i = 1, remove do
        ret[i] = builder[at + i]
    end
    for i = at + remove + 1, len do
        builder[i - remove] = builder[i]
    end
    for i = len - remove + 1, len do
        builder[i] = nil
    end
    temper.listbuilder_addall(builder, new, at)
    return ret
end

function temper.ignore()
end

-- Puts `from`'s values in at `at`, copied first if `from` is the builder,
-- moving the values after it once, not once per value.
function temper.listbuilder_addall(builder, from, at)
    local len = #builder
    at = temper.null_to_nil(at) or len
    if at < 0 or at > len then
        index_out_of_bounds(at, len)
    end
    if from == builder then
        -- Its values as they were, before inserting moves them.
        from = temper.listbuilder_tolist(builder)
    end
    local n = #from
    for i = len, at + 1, -1 do
        builder[i + n] = builder[i]
    end
    for i = 1, n do
        builder[at + i] = from[i]
    end
end

function temper.listbuilder_add(builder, obj, at)
    local len = #builder
    at = temper.null_to_nil(at) or len
    if at < 0 or at > len then
        index_out_of_bounds(at, len)
    end
    if at == len then
        builder[at + 1] = obj
    else
        table_insert(builder, at + 1, obj)
    end
end

function temper.table()
    return {}
end

function temper.getindex(t, k)
    return t[k]
end

function temper.setindex(t, k, v)
    t[k] = v
end

temper.int32_toint64 = temper.int64_constructor

-- Checked by the way back, so it works on either half's `Int64`s.
function temper.int64_toint32(n)
    local result = temper.int64_toint32unsafe(n)
    if temper.int32_toint64(result) == n then
        return result
    end
    return temper.bubble("core.type Int64.toInt32() failed")
end

-- -1, 0, or 1, by `n`'s sign.
function temper.int32_signum(n)
    if n > 0 then
        return 1
    elseif n < 0 then
        return -1
    end
    return 0
end

function temper.int32_tofloat64(n)
    return n
end

function temper.void(...)
    return nil
end

-- Lua's `print`, but on PUC Lua 5.1, whose `print` stops at a NUL, so
-- a message with one is written whole there.
if _VERSION == "Lua 5.1" and jit == nil and io ~= nil and io.stdout ~= nil then
    local stdout = io.stdout
    function temper.log(msg)
        if string_find(msg, "\0", 1, true) then
            stdout:write(msg, "\n")
        else
            print(msg)
        end
    end
else
    function temper.log(msg)
        print(msg)
    end
end

function temper.bool_not(a)
    return not a
end

-- `band`, `bor`, `bxor`, `bnot`, and the `Int64` shifts are the integer
-- half's (`intnew.lua` or `intold.lua`), as `Int64`s are.

function temper.shl32(a, b)
    b = b % 32
    local x = temper_bit.band(temper_bit.lshift(a, b), 0xFFFFFFFF)
    if x >= 0x80000000 then x = x - 0x100000000 end
    return x
end
function temper.shr32(a, b)
    b = b % 32
    local x = temper_bit.band(
        temper_bit.arshift(a, b),
        0xFFFFFFFF
    )
    if x >= 0x80000000 then
        x = x - 0x100000000
    end
    return x
end
function temper.ushr32(a, b)
    b = b % 32
    if b == 0 then return a end
    return temper_bit.band(
        temper_bit.rshift(a, b),
        temper_bit.rshift(0x7FFFFFFF, b - 1)
    )
end



function temper.concat(...)
    return table_concat({...})
end

local function zero_cmp(a, b)
    local ret = 0
    if 1 / a > 0 then
        ret = ret + 1
    end
    if 1 / b > 0 then
        ret = ret - 1
    end
    return ret
end

function temper.float_eq(a, b)
    if a ~= a and b ~= b then
        return true
    end
    if a == 0 and b == 0 then
        return zero_cmp(a, b) == 0
    end
    return a == b
end

function temper.float_cmp(a, b)
    if a < b then
        return -1
    elseif a > b then
        return 1
    elseif a == b then
        if a == 0 then
            return zero_cmp(a, b)
        end
        return 0
    elseif a == a then
        return -1
    elseif b == b then
        return 1
    end
    return 0
end

function temper.int_eq(a, b)
    return a == b
end

function temper.int_lt(a, b)
    return a < b
end

function temper.int_le(a, b)
    return a <= b
end

function temper.int_gt(a, b)
    return a > b
end

function temper.int_ge(a, b)
    return a >= b
end

function temper.int64_eq(a, b)
    return a == b
end

function temper.int64_cmp(a, b)
    if a < b then
        return -1
        end
    if a == b then
        return 0
    end
    return 1
end

function temper.bool_eq(a, b)
    return a == b
end

function temper.bool_cmp(a, b)
    local ai = 0;
    local bi = 0;
    if a then
        ai = 1
    end
    if b then
        bi = 1
    end
    return ai - bi
end

function temper.int_cmp(a, b)
    if a < b then
        return -1
    elseif a > b then
        return 1
    else
        return 0
    end
end

function temper.str_cmp(a, b)
    if a < b then
        return -1
    elseif a > b then
        return 1
    else
        return 0
    end
end

function temper.str_eq(a, b)
    return a == b
end

function temper.unm(a)
    return -a
end

function temper.add(a, b)
    return a + b
end

function temper.sub(a, b)
    return a - b
end

function temper.mul(a, b)
    return a * b
end

function temper.pow(a, b)
    return a ^ b
end

function temper.fdiv(a, b)
    return a / b
end

function temper.fmod(a, b)
    return math_fmod(a, b)
end

function temper.is_null(a)
    return a == temper.null or a == nil
end

do
    local digits = "0123456789abcdefghijklmnopqrstuvwxyz"

    local function temper_tostring(num, base)
        if num < 0 then
            if num == math.mininteger then
                local last_digit_value = num % base
                if last_digit_value ~= 0 then
                    last_digit_value = base - last_digit_value
                end
                local negatable = temper_int.int_div(num + last_digit_value, base)
                local digit_index = last_digit_value + 1
                local last_digit = string_sub(digits, digit_index, digit_index)
                return "-" .. temper_tostring(-negatable, base) .. last_digit
            else
                return "-" .. temper_tostring(-num, base)
            end
        elseif num >= base then
            local mod = num % base + 1
            return temper_tostring(temper_int.int_div(num, base), base) .. string_sub(digits, mod, mod)
        else
            local mod = num % base + 1
            return string_sub(digits, mod, mod)
        end
    end

    function temper.int32_tostring(num, base)
        base = temper.null_to_nil(base) or 10
        if base == 10 then
            return string_format("%i", num)
        else
            return temper_tostring(num, base)
        end
    end

    if rawget(temper, "int64_tostring") == nil then
        temper.int64_tostring = temper.int32_tostring
    end

    local function parse_int64(s, base)
        base = base or 10
        if base < 2 or base > 36 then
            temper.bubble("bad base")
        end
        -- Trim whitespace.
        s = s:match("^%s*(.-)%s*$")
        if s == "" then
            temper.bubble("empty")
        end
        -- Check sign.
        local neg = s:sub(1, 1) == "-"
        if neg then
            s = s:sub(2)
        end
        if s == "" then
            temper.bubble("empty")
        end
        -- Trim leading zeros.
        s = s:match("^0*(.*)")
        local max = temper.int64_maxvalue
        local min = temper.int64_minvalue
        local n = temper.int64_constructor(0)
        local b64 = temper.int64_constructor(base)
        for c in s:gmatch(".") do
            local d = 100
            if c >= "0" and c <= "9" then
                d = string.byte(c) - 48
            elseif c >= "A" and c <= "Z" then
                d = string.byte(c) - 55
            elseif c >= "a" and c <= "z" then
                d = string.byte(c) - 87
            end
            if d >= base then
                temper.bubble("bad digit")
            end
            d = temper.int64_constructor(d)
            if neg then
                if -n < temper.int64_div((min + d), b64) then
                    temper.bubble("underflow")
                end
            else
                if n > temper.int64_div((max - d), b64) then
                    temper.bubble("overflow")
                end
            end
            n = n * b64 + d
        end
        if neg then
            n = -n
        end
        return n
    end

    temper.string_toint64 = parse_int64
end

function temper.stringindex_compareto(a, b)
    if a < b then
        return -1
    elseif a > b then
        return 1
    else
        return 0
    end
end

function temper.string_isempty(s)
    return string_len(s) == 0
end

function temper.string_fromcodepoint(code_point)
    if
        code_point < 0
        or (code_point >= 0xD800 and code_point <= 0xDFFF)
        or code_point > 0x10FFFF
    then
        temper.bubble("core.type String.fromCodePoint() invalid scalar value")
    end
    return temper_utf8.char(code_point)
end

function temper.string_fromcodepoints(code_points)
    -- Buffer table expected faster for large arrays, whereas .. might be faster
    -- for small ones.
    local buffer = {}
    for _, code_point in ipairs(code_points) do
        -- This also checks the bounds of each.
        -- TODO Instead call splatted math_max in batches for bounds check?
        table_insert(buffer, temper.string_fromcodepoint(code_point))
    end
    return table_concat(buffer)
end

function temper.stringbuilder_constructor()
    return {
        [temper.type_tag] = 'StringBuilder'
    }
end

function temper.stringbuilder_append(builder, substring)
    builder[#builder + 1] = substring
end

function temper.stringbuilder_appendcodepoint(builder, cp)
    builder[#builder + 1] = temper.string_fromcodepoint(cp)
end

function temper.stringbuilder_appendbetween(builder, source, begin, end_)
    builder[#builder + 1] = temper.string_slice(source, begin, end_)
end

function temper.stringbuilder_clear(builder)
    while #builder ~= 0 do
        builder[#builder] = nil
    end
end

function temper.stringbuilder_end(builder)
    if #builder == 0 then
        return 1
    end

    local compacted = table.concat(builder, "")

    -- Compacting the stringbuilder amortizes the cost of this operation
    temper.stringbuilder_clear(builder)
    builder[1] = compacted

    return temper.string_end(compacted)
end

function temper.stringbuilder_tostring(builder)
    return table_concat(builder)
end

function temper.stringindexoption_compareto(a, b)
    return a - b
end

function temper.stringindexoption_compareto_eq(a, b)
    return a == b
end

function temper.stringindexoption_compareto_le(a, b)
    return a <= b
end

function temper.stringindexoption_compareto_lt(a, b)
    return a < b
end

function temper.stringindexoption_compareto_ge(a, b)
    return a >= b
end

function temper.stringindexoption_compareto_gt(a, b)
    return a > b
end

function temper.stringindexoption_compareto_ne(a, b)
    return a ~= b
end

function temper.string_tostring(s)
    return s
end

function temper.listbuilder_clear(lb)
    for k in pairs(lb) do
        if k ~= temper.type_tag then
            lb[k] = nil
        end
    end
end

function temper.listbuilder_removelast(lb)
    local len = #lb
    if len == 0 then
        index_out_of_bounds(-1, 0)
    end
    local got = lb[len]
    lb[len] = nil
    return got
end

function temper.listbuilder_reverse(lb)
    for head = 1, #lb / 2 do
        local tail = #lb - (head - 1)
        local tail_value = lb[tail]
        local head_value = lb[head]
        lb[head] = tail_value
        lb[tail] = head_value
    end

    return lb
end

function temper.string_split(str, sep)
    local b = 0
    local res = {}

    if #sep == 0 then
        local res = {
            [temper.type_tag] = 'List'
        }
        local index = 1
        local max = string_len(str)
        local head = 1
        while index <= max do
            local len = utf8len(str, index)
            res[head] = string_sub(str, index, index + len - 1)
            head = head + 1
            index = index + len
        end
        return res
    end

    while b <= #str do
        local e, e2 = string_find(str, sep, b, true)
        if e then
            res[#res + 1] = string_sub(str, b, e - 1)
            b = e2 + 1
            if b > #str then
                res[#res + 1] = ""
            end
        else
            res[#res + 1] = string_sub(str, b)
            break
        end
    end
    return res
end

local special_float_table = {
    ["Infinity"] = math_huge,
    ["-Infinity"] = -math_huge,
    ["NaN"] = 0.0 / 0.0
}

function temper.string_tofloat64(str)
    local ret = special_float_table[str]
    if ret ~= nil then
        return ret
    end
    local match = {string_match(str, "^%s*(-?)%d+(%.?)(%d*)[eE]?[-+]?%d*%s*$")}
    if next(match) then
        local sign, dot, frac = table_unpack(match)
        if dot == "" or frac ~= "" then
            ret = tonumber(str)
            if ret == 0 and sign == "-" then -- and dot == "", but meh
                -- Not `-0.0`: Lua 5.1 keeps one constant per function
                -- for equal numbers, so it would be the `0` above.
                ret = -1 / math_huge
            end
            if ret then
                return ret
            end
        end
    end
    temper.bubble("core.type String.toFloat64() failed")
end

function temper.string_toint32(str, radix)
    if radix == nil then
        radix = 10
    end
    local ret = tonumber(str, radix)
    if ret ~= nil and temper.is_safe_int32(ret) then
        return ret
    end
    -- Lua 5.1 reads a negative number in a radix other than 10 as
    -- unsigned, so too big, and the sign is read here instead.
    local digits = string_match(str, "^%s*%-(%w.*)$")
    ret = digits and tonumber(digits, radix)
    if ret ~= nil and temper.is_safe_int32(-ret) then
        return -ret
    end
    temper.bubble("core.type String.toInt32() failed")
end

function temper.string_end(str)
    return #str + 1 -- core.type String.begin is 1 and range ends need to be exclusive
end

function temper.string_slice(str, begin, end_)
    local str_end = #str + 1
    begin = math_min(begin, str_end)
    end_ = math_max(math_min(end_, str_end), end_)
    if begin == end_ then
        return ""
    end
    return string_sub(str, begin, end_ - 1)
end

function temper.string_get(str, i)
    if i > #str then
        -- As a 0-based offset, as other backends give it.
        index_out_of_bounds(i - 1, #str)
    end
    local ok, cp = pcall(temper_utf8.codepoint, str, i)
    if ok then return cp; end
    return temper.codepoint_fallback(str, i)
end

function temper.string_countbetween(str, begin, end_)
    local str_end = #str + 1
    begin = math_min(begin, str_end)
    end_ = math_max(math_min(end_, str_end), begin)
    if (begin == end_) then
        return 0
    end
    return temper_utf8.len(str, begin, end_ - 1)
end

function temper.string_hasatleast(str, begin, end_, min_count)
    local str_end = #str + 1
    begin = math_min(begin, str_end)
    end_ = math_max(math_min(end_, str_end), begin)
    if (begin == end_) then
        return false
    end
    local n_bytes = end_ - begin
    if (n_bytes < min_count) then
        return false
    end
    if n_bytes >= min_count * 4 then
        return true
    end
    -- TODO: do not iterate more than we need
    -- just count enough bytes ignoring ones that match 10xxxxxx
    return temper_utf8.len(str, begin, end_ - 1) >= min_count
end

function temper.string_hasindex(str, i)
    return 1 <= i and i <= #str
end

function temper.string_indexof(str, target, i)
    return string.find(str, target, i, true) or -1
end

function temper.string_next(str, i)
    local str_end = #str + 1
    if i >= #str then
        return str_end
    elseif i < 1 then
        return 1
    end
    i = i + 1
    while i < str_end do
        if temper.band(string_byte(str, i), 0xC0) == 0x80 then
            i = i + 1
        else
            break
        end
    end
    return i
end

function temper.string_prev(str, i)
    local str_end = #str + 1
    if i > str_end then
        return str_end
    elseif i <= 2 then
        return 1
    end
    i = i - 1
    while i > 1 do
        if temper.band(string_byte(str, i), 0xC0) == 0x80 then
            i = i - 1
        else
            break
        end
    end
    return i
end

function temper.string_step(str, i, by)
    local old_i
    if by >= 0 then
        for _ = 1, by do
            old_i = i
            i = temper.string_next(str, i)
            if i == old_i then
                break
            end
        end
    else
        for _ = 1, -by do
            old_i = i
            i = temper.string_prev(str, i)
            if i == old_i then
                break
            end
        end
    end
    return i
end

function temper.is_no_string_index(i)
    return i < 1
end

function temper.is_string_index(i)
    return i >= 1
end

function temper.require_no_string_index(i)
    if temper.is_no_string_index(i) then
        return -1
    else
        temper.bubble("required no string index but got " .. i)
    end
end

function temper.require_string_index(i)
    if temper.is_string_index(i) then
        return i
    else
        temper.bubble("required string index but got " .. i)
    end
end

function temper.string_foreach(str, f)
    local i = 1
    local len = string_len(str)
    while i <= len do
        local cp = temper.codepoint_fallback(str, i)
        f(cp)
        i = i + utf8len(str, i)
    end
end

function temper.boolean_tostring(b)
    if b then
        return "true"
    else
        return "false"
    end
end

function temper.pairs(self)
    local key_order = rawget(self, map_key_order)
    local i = 0
    return function()
        i = i + 1
        local key = key_order[i]
        if key == nil then
            return nil
        end
        return key, rawget(self, key)
    end
end

function temper.map_constructor(list)
    local key_order = {}
    local ret = {
        [map_key_order] = key_order,
        [temper.type_tag] = 'Map'
    }
    if list ~= nil then
        for i = 1, #list do
            local cur = list[i]
            local key = cur.key
            key_order[i] = key
            ret[key] = cur.value
        end
    end
    return ret
end

local mapbuilder_meta = {
    __newindex = function(self, key, value)
        local store = rawget(self, map_key_order)
        store[#store + 1] = key
        rawset(self, key, value)
    end
}

function temper.mapbuilder_constructor()
    return setmetatable({
        [map_key_order] = {},
        [temper.type_tag] = 'MapBuilder'
    }, mapbuilder_meta)
end

function temper.mapbuilder_set(builder, key, value)
    builder[key] = value
end

function temper.mapbuilder_clear(lb)
    for k in pairs(lb) do
        if k ~= temper.type_tag and k ~= map_key_order then
            lb[k] = nil
        end
    end
    local store = rawget(lb, map_key_order)
    for k in pairs(store) do
        store[k] = nil
    end
end

function temper.mapbuilder_remove(builder, key)
    local got = builder[key]
    if got == nil then
        temper.bubble("core.type MapBuilder.remove() key not found: " .. tostring(key))
    end
    rawset(builder, key, nil)
    local key_order_list = rawget(builder, map_key_order)
    for i = #key_order_list, 1, -1 do
        if key_order_list[i] == key then
            table_remove(key_order_list, i)
            break
        end
    end
    return got
end

do
    local function temper_tomap(mapped)
        if mapped[temper.type_tag] == 'Map' then
            return mapped
        end
        local map = {
            [temper.type_tag] = 'Map'
        }
        local order = {}
        local i = 1
        for k, v in temper.pairs(mapped) do
            order[i] = k
            map[k] = v
            i = i + 1
        end
        map[map_key_order] = order
        return map
    end

    temper.mapped_tomap = temper_tomap
    temper.map_tomap = temper_tomap
    temper.mapbuilder_tomap = temper_tomap
end

do
    local function temper_tomapbuilder(mapped)
        local mapbuilder = temper.mapbuilder_constructor()
        for k, v in temper.pairs(mapped) do
            mapbuilder[k] = v
        end
        return mapbuilder
    end

    temper.mapped_tomapbuilder = temper_tomapbuilder
    temper.map_tomapbuilder = temper_tomapbuilder
    temper.mapbuilder_tomapbuilder = temper_tomapbuilder
end

function temper.pair_constructor(a, b)
    return {
        key = a,
        value = b,
        [temper.type_tag] = 'Pair'
    }
end

do
    local is_leap_year_then_days = {
        [false] = {31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31},
        [true] = {31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31}
    }

    local function is_leap_year(year)
        return year % 4 == 0 and (year % 100 ~= 0 or year % 400 == 0)
    end

    local function days_in_month_of_year(year, month)
        return is_leap_year_then_days[is_leap_year(year)][month]
    end

    function temper.date_constructor(year, month, day)
        if not (1 <= month and month <= 12) then
            temper.bubble("std/temporal.type Date.constructor() bad month " .. month)
        end
        if not (1 <= day and day <= days_in_month_of_year(year, month)) then
            temper.bubble("std/temporal.type Date.constructor() can only go up to day " .. days_in_month_of_year(year, month) .. ", got " .. day)
        end
        return {
            year = year,
            month = month,
            day = day,
            [temper.type_tag] = 'Date'
        }
    end
end

function temper.date_year(date)
    return date.year
end

function temper.date_month(date)
    return date.month
end

function temper.date_day(date)
    return date.day
end

function temper.date_dayofweek(date)
    -- ISO week days, Monday = 1, ... Sunday = 7, by arithmetic on the
    -- proleptic Gregorian calendar (days since 1970-01-01, a Thursday),
    -- not os.time, which fails for years before 1900 on some platforms,
    -- such as macOS.
    local y, m = date.year, date.month
    if m <= 2 then y = y - 1 end
    local era = math_floor(y / 400)
    local yoe = y - era * 400
    local doy = math_floor((153 * ((m + 9) % 12) + 2) / 5) + date.day - 1
    local doe = yoe * 365 + math_floor(yoe / 4) - math_floor(yoe / 100) + doy
    local days = era * 146097 + doe - 719468
    return (days + 3) % 7 + 1
end

do
    local function pad_num_with(pad, num)
        local str = string_format("%i", num)
        local sign
        if string_byte(str, 1) == 45 then
            sign = "-"
            str = string_sub(str, 2)
        else
            sign = ""
        end
        local needpad = string_len(pad) - string_len(str)
        if needpad <= 0 then
            return str
        else
            return sign .. string_sub(pad, 1, needpad) .. str
        end
    end

    function temper.date_tostring(date)
        local t = {}
        t[1] = pad_num_with("0000", date.year)
        t[2] = pad_num_with("00", date.month)
        t[3] = pad_num_with("00", date.day)
        return table_concat(t, "-")
    end
end

function temper.date_fromisostring(isostring)
    if string_len(isostring) ~= 10 or string_byte(isostring, 5) ~= 45 or string_byte(isostring, 8) ~= 45 then
        temper.bubble(isostring)
    end
    local year  = tonumber(string_sub(isostring, 1, 4))
    local month = tonumber(string_sub(isostring, 6, 7))
    local day   = tonumber(string_sub(isostring, 9, 10))
    if year == nil or month == nil or day == nil then
        temper.bubble(isostring)
    end
    return temper.date_constructor(year, month, day)
end

function temper.date_today()
    -- The '!' below causes formatting according to UTC.
    return temper.date_fromisostring(os.date('!%Y-%m-%d', os.time()))
end

function temper.date_yearsbetween(start, end_)
    local yearDelta = end_.year - start.year
    local monthDelta = end_.month - start.month
    local adj = 0
    if monthDelta < 0 or (monthDelta == 0 and end_.day < start.day) then
        adj = -1
    end
    return yearDelta + adj
end

function temper.bitvector_constructor(size)
    local vec = {
        [temper.type_tag] = 'BitVector'
    }
    return vec
end

function temper.bitvector_get(vec, key)
    return vec[key] == true
end

function temper.bitvector_set(vec, key, setto)
    if key < 0 then
        -- Panics, even to set false, as a list's set out of bounds does,
        -- for length 0: a bit vector has none.
        index_out_of_bounds(key, 0)
    end
    vec[key] = setto
end

-- Core's old names, which the regex engine's compiled runtime
-- (`regex/runtime.lua`) calls.
temper.densebitvector_constructor = temper.bitvector_constructor
temper.densebitvector_get = temper.bitvector_get
temper.densebitvector_set = temper.bitvector_set

function temper.cast_to_boolean(thing)
    if type(thing) ~= 'boolean' then
        return temper.bubble("cast to Boolean")
    end
    return thing
end

function temper.cast_to_float64(thing)
    if type(thing) ~= 'number' then
        return temper.bubble("cast to Float64")
    end
    return thing
end

function temper.cast_to_int(thing)
    if type(thing) ~= 'number' or thing ~= math_floor(thing) then
        return temper.bubble("cast to Int")
    end
    return thing
end

function temper.cast_to_string(thing)
    if type(thing) ~= 'string' then
        return temper.bubble("cast to String")
    end
    return thing
end

function temper.cast_to_function(thing)
    if type(thing) ~= 'function' then
        return temper.bubble("cast to Function")
    end
    return thing
end

function temper.cast_to_list(thing)
    if type(thing) ~= 'table' or thing[temper.type_tag] ~= 'List' then
        return temper.bubble("cast to List")
    end
    return thing
end

function temper.cast_to_listbuilder(thing)
    if type(thing) ~= 'table' or thing[temper.type_tag] ~= 'ListBuilder' then
        return temper.bubble("cast to ListBuilder")
    end
    return thing
end

function temper.cast_to_listed(thing)
    if type(thing) ~= 'table' or (thing[temper.type_tag] ~= 'List' and thing[temper.type_tag] ~= 'ListBuilder') then
        return temper.bubble("cast to Listed")
    end
    return thing
end

function temper.cast_to_map(thing)
    if type(thing) ~= 'table' or thing[temper.type_tag] ~= 'Map' then
        return temper.bubble("cast to Map")
    end
    return thing
end

function temper.cast_to_mapbuilder(thing)
    if type(thing) ~= 'table' or thing[temper.type_tag] ~= 'MapBuilder' then
        return temper.bubble("cast to MapBuilder")
    end
    return thing
end

function temper.cast_to_map(thing)
    if type(thing) ~= 'table' or (thing[temper.type_tag] ~= 'Map' and thing[temper.type_tag] ~= 'MapBuilder') then
        return temper.bubble("cast to Mapped")
    end
    return thing
end

function temper.cast_to_not_null(thing)
    if thing == temper.null or thing == nil then
        return temper.bubble("cast to a non-null value")
    end
    return thing
end

function temper.cast_to_null(thing)
    if thing ~= temper.null then
        return temper.bubble("cast to null")
    end
    return thing
end

-- Whether a value is of a class's or interface's type. Other values, as
-- strings and core's tables, whose tags are names, as 'Pair', aren't.
local function is_of(thing, want)
    if type(thing) ~= "table" then
        return false
    end
    local tag = thing[temper.type_tag]
    return type(tag) == "table" and tag.super[want.typename] ~= nil
end

function temper.cast_to(thing, type)
    if is_of(thing, type) then
        return thing
    else
        return temper.bubble("cast to " .. tostring(type) .. " type")
    end
end

function temper.instance_of(thing, ...)
    local n = select('#', ...)
    for i=1,n do
        if is_of(thing, select(i, ...)) then
            return true
        end
    end
    return false
end

function temper.test_bail()
    return temper.bubble()
end

function temper.test_asserthard(test, ok, msg)
    if not ok then
        return temper.test_bail(msg)
    end
end

function temper.test_passing(test)
    return #test.failures == 0
end

function temper.test_messages(test)
    return temper.listbuilder_tolist(test.failures)
end

function temper.test_failedonassert(test)

end

-- Use for explicitly coordinating LuaUnit in generated test modules.
temper.test_failure_prefix = 'temper test FAILURE: '

function temper.test(name, cb)
    local test = {
        failures = {
            [temper.type_tag] = 'ListBuilder'
        }
    }
    local ok, err = temper.pcall(function()
        cb(test)
    end)

    -- Presume any error/bubble was just a hard assertion by default.
    -- TODO Instead check if failed on assert.
    if #test.failures ~= 0 then
        error(temper.test_failure_prefix .. table_concat(test.failures, ", "), 2)
    elseif not ok then
        -- TODO Does this lose the original stack trace? Sad if so.
        error(err)
    end
end

function temper.test_assert(test, ok, get_msg)
    if not ok then
        test.failures[#test.failures + 1] = get_msg()
    end
end

do
    local TemperRegexNFA = nil

    function temper.regexformatter_regexformat(data)
        if TemperRegexNFA == nil then
            require('temper-core/regex/runtime')
            TemperRegexNFA = require("temper-regex-engine/nfa/nfa").TemperRegexNFA
        end
        -- return TemperRegexNFA.fromRegex(regex.data)
        -- retutrn TemperRegexNFA.fromRegexDFA(regex.data)
        return TemperRegexNFA.fromRegexLua(data, function(str)
            return load(str)()
        end)
    end

    function temper.regex_compiledfind(self, pat, text, begin)
        local got = pat:find(text, begin)
        if got.full.name ~= "" then
            return got
        end
        return temper.bubble('could not text in pattern')
    end

    function temper.regex_compiledfound(self, pat, text)
        return pat:found(text)
    end

    function temper.regexformatter_regexcompileformatted(self, regex)
        return regex
    end

    function temper.regex_compiledreplace(self, pat, text, replacer, refs)
        return pat:replace(text, replacer)
    end

    function temper.regex_compiledsplit(self, pat, text)
        return pat:split(text)
    end
end

do
    local unpack_chunk = 4096

    local function check_span(len, offset, size)
        if offset < 0 then
            index_out_of_bounds(offset, len)
        elseif offset + size > len then
            index_out_of_bounds(math_max(offset, len), len)
        end
    end

    local function out_of_range(value, width)
        error("value " .. tostring(value) .. " out of range for " .. width, 3)
    end

    local function word(b, offset, size, little)
        local v = 0
        if little then
            for i = offset + size, offset + 1, -1 do
                v = v * 256 + string_byte(b, i)
            end
        else
            for i = offset + 1, offset + size do
                v = v * 256 + string_byte(b, i)
            end
        end
        return v
    end

    local function unsigned(b, offset, size, little)
        check_span(#b, offset, size)
        return word(b, offset, size, little)
    end

    local function halves(b, offset, little)
        check_span(#b, offset, 8)
        if little then
            return word(b, offset + 4, 4, true), word(b, offset, 4, true)
        end
        return word(b, offset, 4, false), word(b, offset + 4, 4, false)
    end

    local function signed(v, span)
        if v >= span / 2 then
            return v - span
        end
        return v
    end

    local function f64_value(hi, lo)
        local sign = 1
        if hi >= 0x80000000 then
            sign = -1
            hi = hi - 0x80000000
        end
        local e = math_floor(hi / 0x100000)
        local m = hi % 0x100000 * 0x100000000 + lo
        if e == 0x7FF then
            if m == 0 then
                return sign * math_huge
            end
            return temper.nan
        elseif e == 0 then
            return sign * (m * 2.0 ^ -1022 * 2.0 ^ -52)
        end
        return sign * ((m + 0x10000000000000) * 2.0 ^ -52 * 2.0 ^ (e - 1023))
    end

    local function exponent(x)
        local e = math_floor(math_log(x) / math_log(2))
        while 2.0 ^ e > x do
            e = e - 1
        end
        while 2.0 ^ (e + 1) <= x do
            e = e + 1
        end
        return e
    end

    local function negative(x)
        return x < 0 or (x == 0 and 1 / x < 0)
    end

    local function f64_bits(x)
        if x ~= x then
            return 0x7FF80000, 0
        end
        local sign = 0
        if negative(x) then
            sign = 0x80000000
            x = -x
        end
        if x == math_huge then
            return sign + 0x7FF00000, 0
        elseif x == 0 then
            return sign, 0
        end
        local e = exponent(x)
        local m
        if e < -1022 then
            e = -1023
            m = x * 2.0 ^ 1022 * 2.0 ^ 52
        else
            m = (x * 2.0 ^ -e - 1) * 2.0 ^ 52
        end
        local m_hi = math_floor(m / 0x100000000)
        return sign + (e + 1023) * 0x100000 + m_hi, m - m_hi * 0x100000000
    end

    local function u8(v)
        if v < 0 or v > 0xFF then
            out_of_range(v, "u8")
        end
        return v
    end

    local function i8(v)
        if v < -0x80 or v > 0x7F then
            out_of_range(v, "i8")
        end
        return v % 0x100
    end

    local function u16(v)
        if v < 0 or v > 0xFFFF then
            out_of_range(v, "u16")
        end
        return v
    end

    local function i16(v)
        if v < -0x8000 or v > 0x7FFF then
            out_of_range(v, "i16")
        end
        return v % 0x10000
    end

    local function i32(v)
        return v % 0x100000000
    end

    local function u32(v)
        local hi, lo = temper.int64_halves(v)
        if hi ~= 0 then
            out_of_range(v, "u32")
        end
        return lo
    end

    local function bits64(v)
        return temper.int64_halves(v)
    end

    local function put(bb, at, v, size, little)
        if little then
            for i = 0, size - 1 do
                bb[at + i] = v % 256
                v = math_floor(v / 256)
            end
        else
            for i = size - 1, 0, -1 do
                bb[at + i] = v % 256
                v = math_floor(v / 256)
            end
        end
    end

    local function store(bb, at, size, little, hi, lo)
        if size <= 4 then
            put(bb, at, hi, size, little)
        elseif little then
            put(bb, at, lo, 4, true)
            put(bb, at + 4, hi, 4, true)
        else
            put(bb, at, hi, 4, false)
            put(bb, at + 4, lo, 4, false)
        end
    end

    local function append(bb, size, little, hi, lo)
        local at = bb.n + 1
        bb.n = bb.n + size
        store(bb, at, size, little, hi, lo)
    end

    -- `s`'s bytes into `bb` after `at`, eight at a time into locals, as no
    -- table is needed for them, then one at a time.
    local function put_string(bb, at, s)
        local len = #s
        local i = 1
        while i + 7 <= len do
            local b1, b2, b3, b4, b5, b6, b7, b8 = string_byte(s, i, i + 7)
            local k = at + i
            bb[k] = b1
            bb[k + 1] = b2
            bb[k + 2] = b3
            bb[k + 3] = b4
            bb[k + 4] = b5
            bb[k + 5] = b6
            bb[k + 6] = b7
            bb[k + 7] = b8
            i = i + 8
        end
        while i <= len do
            bb[at + i] = string_byte(s, i)
            i = i + 1
        end
    end

    local function append_string(bb, s)
        local n = bb.n
        put_string(bb, n, s)
        bb.n = n + #s
    end

    local u32_of, append_f64, set_f64
    if string.pack then
        local string_pack, string_unpack = string.pack, string.unpack
        local nan_be, nan_le = "\127\248\0\0\0\0\0\0", "\0\0\0\0\0\0\248\127"

        local function f64_packed(x, little)
            if x ~= x then
                if little then
                    return nan_le
                end
                return nan_be
            end
            if little then
                return string_pack("<d", x)
            end
            return string_pack(">d", x)
        end

        u32_of = function(v)
            return v
        end

        append_f64 = function(bb, value, little)
            append_string(bb, f64_packed(value, little))
        end

        set_f64 = function(bb, offset, value, little)
            check_span(bb.n, offset, 8)
            put_string(bb, offset, f64_packed(value, little))
        end

        function temper.float64_tobits(x)
            return (string_unpack("<i8", f64_packed(x, true)))
        end

        function temper.float64_frombits(bits)
            return (string_unpack("<d", string_pack("<i8", bits)))
        end
    else
        u32_of = function(v)
            return temper.int64_constructor(0, v)
        end

        append_f64 = function(bb, value, little)
            append(bb, 8, little, f64_bits(value))
        end

        set_f64 = function(bb, offset, value, little)
            check_span(bb.n, offset, 8)
            store(bb, offset + 1, 8, little, f64_bits(value))
        end

        function temper.float64_tobits(x)
            return temper.int64_constructor(f64_bits(x))
        end

        function temper.float64_frombits(bits)
            return f64_value(temper.int64_halves(bits))
        end
    end

    function temper.bytes_get(b, index)
        local byte = string_byte(b, index + 1)
        if byte == nil or index < 0 then
            index_out_of_bounds(index, #b)
        end
        return byte
    end

    function temper.bytes_geti8(b, offset)
        return signed(temper.bytes_get(b, offset), 0x100)
    end

    function temper.bytes_slice(b, begin, end_)
        local len = #b
        begin = math_min(math_max(begin, 0), len)
        end_ = math_min(math_max(end_, 0), len)
        if end_ <= begin then
            return ""
        end
        return string_sub(b, begin + 1, end_)
    end

    function temper.bytes_concat(parts)
        return table_concat(parts)
    end

    function temper.fromvalidutf8(b, begin, end_)
        return string_sub(b, begin + 1, end_)
    end

    function temper.bytes_getu16be(b, offset)
        return unsigned(b, offset, 2, false)
    end

    function temper.bytes_getu16le(b, offset)
        return unsigned(b, offset, 2, true)
    end

    function temper.bytes_geti16be(b, offset)
        return signed(unsigned(b, offset, 2, false), 0x10000)
    end

    function temper.bytes_geti16le(b, offset)
        return signed(unsigned(b, offset, 2, true), 0x10000)
    end

    function temper.bytes_geti32be(b, offset)
        return signed(unsigned(b, offset, 4, false), 0x100000000)
    end

    function temper.bytes_geti32le(b, offset)
        return signed(unsigned(b, offset, 4, true), 0x100000000)
    end

    function temper.bytes_getu32be(b, offset)
        return u32_of(unsigned(b, offset, 4, false))
    end

    function temper.bytes_getu32le(b, offset)
        return u32_of(unsigned(b, offset, 4, true))
    end

    function temper.bytes_geti64be(b, offset)
        return temper.int64_constructor(halves(b, offset, false))
    end

    function temper.bytes_geti64le(b, offset)
        return temper.int64_constructor(halves(b, offset, true))
    end

    temper.bytes_getu64bitsbe = temper.bytes_geti64be
    temper.bytes_getu64bitsle = temper.bytes_geti64le

    function temper.bytes_getf64be(b, offset)
        return f64_value(halves(b, offset, false))
    end

    function temper.bytes_getf64le(b, offset)
        return f64_value(halves(b, offset, true))
    end

    function temper.bytesbuilder_constructor()
        return { n = 0 }
    end

    function temper.bytesbuilder_length(bb)
        return bb.n
    end

    temper.bytesbuilder_append = append_string
    temper.bytesbuilder_appendutf8 = append_string

    function temper.bytesbuilder_tobytes(bb)
        local parts, n = {}, bb.n
        for i = 1, n, unpack_chunk do
            parts[#parts + 1] = string_char(table_unpack(bb, i, math_min(i + unpack_chunk - 1, n)))
        end
        return table_concat(parts)
    end

    function temper.bytesbuilder_appendu8(bb, value)
        append(bb, 1, false, u8(value))
    end

    function temper.bytesbuilder_appendi8(bb, value)
        append(bb, 1, false, i8(value))
    end

    function temper.bytesbuilder_appendu16be(bb, value)
        append(bb, 2, false, u16(value))
    end

    function temper.bytesbuilder_appendu16le(bb, value)
        append(bb, 2, true, u16(value))
    end

    function temper.bytesbuilder_appendi16be(bb, value)
        append(bb, 2, false, i16(value))
    end

    function temper.bytesbuilder_appendi16le(bb, value)
        append(bb, 2, true, i16(value))
    end

    function temper.bytesbuilder_appendi32be(bb, value)
        append(bb, 4, false, i32(value))
    end

    function temper.bytesbuilder_appendi32le(bb, value)
        append(bb, 4, true, i32(value))
    end

    function temper.bytesbuilder_appendu32be(bb, value)
        append(bb, 4, false, u32(value))
    end

    function temper.bytesbuilder_appendu32le(bb, value)
        append(bb, 4, true, u32(value))
    end

    function temper.bytesbuilder_appendi64be(bb, value)
        append(bb, 8, false, bits64(value))
    end

    function temper.bytesbuilder_appendi64le(bb, value)
        append(bb, 8, true, bits64(value))
    end

    temper.bytesbuilder_appendu64bitsbe = temper.bytesbuilder_appendi64be
    temper.bytesbuilder_appendu64bitsle = temper.bytesbuilder_appendi64le

    function temper.bytesbuilder_appendf64be(bb, value)
        append_f64(bb, value, false)
    end

    function temper.bytesbuilder_appendf64le(bb, value)
        append_f64(bb, value, true)
    end

    function temper.bytesbuilder_setu8(bb, offset, value)
        check_span(bb.n, offset, 1)
        store(bb, offset + 1, 1, false, u8(value))
    end

    function temper.bytesbuilder_seti8(bb, offset, value)
        check_span(bb.n, offset, 1)
        store(bb, offset + 1, 1, false, i8(value))
    end

    function temper.bytesbuilder_setu16be(bb, offset, value)
        check_span(bb.n, offset, 2)
        store(bb, offset + 1, 2, false, u16(value))
    end

    function temper.bytesbuilder_setu16le(bb, offset, value)
        check_span(bb.n, offset, 2)
        store(bb, offset + 1, 2, true, u16(value))
    end

    function temper.bytesbuilder_seti16be(bb, offset, value)
        check_span(bb.n, offset, 2)
        store(bb, offset + 1, 2, false, i16(value))
    end

    function temper.bytesbuilder_seti16le(bb, offset, value)
        check_span(bb.n, offset, 2)
        store(bb, offset + 1, 2, true, i16(value))
    end

    function temper.bytesbuilder_seti32be(bb, offset, value)
        check_span(bb.n, offset, 4)
        store(bb, offset + 1, 4, false, i32(value))
    end

    function temper.bytesbuilder_seti32le(bb, offset, value)
        check_span(bb.n, offset, 4)
        store(bb, offset + 1, 4, true, i32(value))
    end

    function temper.bytesbuilder_setu32be(bb, offset, value)
        check_span(bb.n, offset, 4)
        store(bb, offset + 1, 4, false, u32(value))
    end

    function temper.bytesbuilder_setu32le(bb, offset, value)
        check_span(bb.n, offset, 4)
        store(bb, offset + 1, 4, true, u32(value))
    end

    function temper.bytesbuilder_seti64be(bb, offset, value)
        check_span(bb.n, offset, 8)
        store(bb, offset + 1, 8, false, bits64(value))
    end

    function temper.bytesbuilder_seti64le(bb, offset, value)
        check_span(bb.n, offset, 8)
        store(bb, offset + 1, 8, true, bits64(value))
    end

    temper.bytesbuilder_setu64bitsbe = temper.bytesbuilder_seti64be
    temper.bytesbuilder_setu64bitsle = temper.bytesbuilder_seti64le

    function temper.bytesbuilder_setf64be(bb, offset, value)
        set_f64(bb, offset, value, false)
    end

    function temper.bytesbuilder_setf64le(bb, offset, value)
        set_f64(bb, offset, value, true)
    end
end

return temper
