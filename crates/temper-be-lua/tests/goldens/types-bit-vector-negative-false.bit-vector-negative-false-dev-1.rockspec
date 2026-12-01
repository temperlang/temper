package = 'bit-vector-negative-false'
version = 'dev-1'
rockspec_format = '3.0'
description = {
}
build = {
    type = 'builtin',
    modules = {
        ['bit-vector-negative-false'] = 'init.lua',
    },
}
dependencies = {
    'lua >= 5.1',
    'temper-core == 0.0.0.alpha.0.0',
    'std == 0.0.0.alpha.0.0',
}
source = {
    url = 'file://bit-vector-negative-false.zip',
}
