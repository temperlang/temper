package = 'host-exceptions-a-panic-passes-a-generic-call-s-handler-of-several-libraries'
version = 'dev-1'
rockspec_format = '3.0'
description = {
}
build = {
    type = 'builtin',
    modules = {
        ['host-exceptions-a-panic-passes-a-generic-call-s-handler-of-several-libraries'] = 'init.lua',
    },
}
dependencies = {
    'lua >= 5.1',
    'temper-core == 0.0.0.alpha.0.0',
    'count-errors',
}
source = {
    url = 'file://host-exceptions-a-panic-passes-a-generic-call-s-handler-of-several-libraries.zip',
}
