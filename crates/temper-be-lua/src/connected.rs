//! The connection tables: how core's connected declarations and types are
//! written, by qname, with Kotlin's strings as keys (notes/tmpl/names.md,
//! "Connected declarations"). Each entry matches what Kotlin's Lua backend
//! gives for it (its `LuaSupportNetwork.kt`), or a prettier equivalent:
//! `tostring(n)` for `temper.int32_tostring(n)` without a radix,
//! which formats an integer the same way; and `s == ""` for `#s == 0`.

use crate::NotYet;
use crate::translate::Translator;
use crate::tree::{Bin, Expr, Unary};
use temper_tmpl::{Node, NodeId};

/// Custom output: from the call's argument nodes, a method's receiver
/// first, and `Omitted` for an argument left out.
pub type Hook = fn(&mut Translator<'_>, &[NodeId]) -> Result<Expr, NotYet>;

/// How a connected declaration is written.
#[derive(Clone, Copy)]
pub enum Connection {
    /// A function of Lua's `math`, given the arguments, a method's
    /// receiver first: `math.min(a, b)`.
    Math(&'static str),
    /// A function of the runtime's, given the arguments, a method's
    /// receiver first, and leaving out trailing ones left out:
    /// `temper.string_toint32(s)`.
    Helper(&'static str),
    /// The receiver itself, as `String.toString()`.
    Same,
    /// Custom output.
    Translate(Hook),
    /// A function whose result Lua doesn't keep, because the type it gives
    /// is erased ([`TYPES`]): its calls go where they'd be stored.
    Erased,
}

/// Sorted by qname.
pub const TABLE: &[(&str, Connection)] = &[
    ("core.async()", Connection::Helper("async")),
    ("core.empty()", Connection::Helper("empty")),
    (
        "core.fromValidUtf8()",
        Connection::Helper("fromvalidutf8"),
    ),
    ("core.getConsole()", Connection::Erased),
    ("core.listedMap()", Connection::Helper("listed_map")),
    (
        "core.listedReduceFrom()",
        Connection::Helper("listed_reducefrom"),
    ),
    (
        "core.listedReduceFromIndex()",
        Connection::Helper("listed_reducefromindex"),
    ),
    (
        "core.mappedToListWith()",
        Connection::Helper("mapped_tolistwith"),
    ),
    (
        "core.type Boolean.toString()",
        Connection::Translate(boolean_to_string),
    ),
    (
        "core.type Bytes.concat()",
        Connection::Helper("bytes_concat"),
    ),
    ("core.type Bytes.eq()", Connection::Translate(equals)),
    (
        "core.type Bytes.get length()",
        Connection::Translate(bytes_length),
    ),
    ("core.type Bytes.get()", Connection::Translate(bytes_get)),
    (
        "core.type Bytes.getF64Be()",
        Connection::Helper("bytes_getf64be"),
    ),
    (
        "core.type Bytes.getF64Le()",
        Connection::Helper("bytes_getf64le"),
    ),
    (
        "core.type Bytes.getI16Be()",
        Connection::Helper("bytes_geti16be"),
    ),
    (
        "core.type Bytes.getI16Le()",
        Connection::Helper("bytes_geti16le"),
    ),
    (
        "core.type Bytes.getI32Be()",
        Connection::Helper("bytes_geti32be"),
    ),
    (
        "core.type Bytes.getI32Le()",
        Connection::Helper("bytes_geti32le"),
    ),
    (
        "core.type Bytes.getI64Be()",
        Connection::Helper("bytes_geti64be"),
    ),
    (
        "core.type Bytes.getI64Le()",
        Connection::Helper("bytes_geti64le"),
    ),
    ("core.type Bytes.getI8()", Connection::Helper("bytes_geti8")),
    (
        "core.type Bytes.getU16Be()",
        Connection::Helper("bytes_getu16be"),
    ),
    (
        "core.type Bytes.getU16Le()",
        Connection::Helper("bytes_getu16le"),
    ),
    (
        "core.type Bytes.getU32Be()",
        Connection::Helper("bytes_getu32be"),
    ),
    (
        "core.type Bytes.getU32Le()",
        Connection::Helper("bytes_getu32le"),
    ),
    (
        "core.type Bytes.getU64BitsBe()",
        Connection::Helper("bytes_getu64bitsbe"),
    ),
    (
        "core.type Bytes.getU64BitsLe()",
        Connection::Helper("bytes_getu64bitsle"),
    ),
    ("core.type Bytes.getU8()", Connection::Translate(bytes_get)),
    ("core.type Bytes.slice()", Connection::Helper("bytes_slice")),
    (
        "core.type BytesBuilder.append()",
        Connection::Helper("bytesbuilder_append"),
    ),
    (
        "core.type BytesBuilder.appendF64Be()",
        Connection::Helper("bytesbuilder_appendf64be"),
    ),
    (
        "core.type BytesBuilder.appendF64Le()",
        Connection::Helper("bytesbuilder_appendf64le"),
    ),
    (
        "core.type BytesBuilder.appendI16Be()",
        Connection::Helper("bytesbuilder_appendi16be"),
    ),
    (
        "core.type BytesBuilder.appendI16Le()",
        Connection::Helper("bytesbuilder_appendi16le"),
    ),
    (
        "core.type BytesBuilder.appendI32Be()",
        Connection::Helper("bytesbuilder_appendi32be"),
    ),
    (
        "core.type BytesBuilder.appendI32Le()",
        Connection::Helper("bytesbuilder_appendi32le"),
    ),
    (
        "core.type BytesBuilder.appendI64Be()",
        Connection::Helper("bytesbuilder_appendi64be"),
    ),
    (
        "core.type BytesBuilder.appendI64Le()",
        Connection::Helper("bytesbuilder_appendi64le"),
    ),
    (
        "core.type BytesBuilder.appendI8()",
        Connection::Helper("bytesbuilder_appendi8"),
    ),
    (
        "core.type BytesBuilder.appendU16Be()",
        Connection::Helper("bytesbuilder_appendu16be"),
    ),
    (
        "core.type BytesBuilder.appendU16Le()",
        Connection::Helper("bytesbuilder_appendu16le"),
    ),
    (
        "core.type BytesBuilder.appendU32Be()",
        Connection::Helper("bytesbuilder_appendu32be"),
    ),
    (
        "core.type BytesBuilder.appendU32Le()",
        Connection::Helper("bytesbuilder_appendu32le"),
    ),
    (
        "core.type BytesBuilder.appendU64BitsBe()",
        Connection::Helper("bytesbuilder_appendu64bitsbe"),
    ),
    (
        "core.type BytesBuilder.appendU64BitsLe()",
        Connection::Helper("bytesbuilder_appendu64bitsle"),
    ),
    (
        "core.type BytesBuilder.appendU8()",
        Connection::Helper("bytesbuilder_appendu8"),
    ),
    (
        "core.type BytesBuilder.appendUtf8()",
        Connection::Helper("bytesbuilder_appendutf8"),
    ),
    (
        "core.type BytesBuilder.constructor()",
        Connection::Helper("bytesbuilder_constructor"),
    ),
    (
        "core.type BytesBuilder.get length()",
        Connection::Helper("bytesbuilder_length"),
    ),
    (
        "core.type BytesBuilder.setF64Be()",
        Connection::Helper("bytesbuilder_setf64be"),
    ),
    (
        "core.type BytesBuilder.setF64Le()",
        Connection::Helper("bytesbuilder_setf64le"),
    ),
    (
        "core.type BytesBuilder.setI16Be()",
        Connection::Helper("bytesbuilder_seti16be"),
    ),
    (
        "core.type BytesBuilder.setI16Le()",
        Connection::Helper("bytesbuilder_seti16le"),
    ),
    (
        "core.type BytesBuilder.setI32Be()",
        Connection::Helper("bytesbuilder_seti32be"),
    ),
    (
        "core.type BytesBuilder.setI32Le()",
        Connection::Helper("bytesbuilder_seti32le"),
    ),
    (
        "core.type BytesBuilder.setI64Be()",
        Connection::Helper("bytesbuilder_seti64be"),
    ),
    (
        "core.type BytesBuilder.setI64Le()",
        Connection::Helper("bytesbuilder_seti64le"),
    ),
    (
        "core.type BytesBuilder.setI8()",
        Connection::Helper("bytesbuilder_seti8"),
    ),
    (
        "core.type BytesBuilder.setU16Be()",
        Connection::Helper("bytesbuilder_setu16be"),
    ),
    (
        "core.type BytesBuilder.setU16Le()",
        Connection::Helper("bytesbuilder_setu16le"),
    ),
    (
        "core.type BytesBuilder.setU32Be()",
        Connection::Helper("bytesbuilder_setu32be"),
    ),
    (
        "core.type BytesBuilder.setU32Le()",
        Connection::Helper("bytesbuilder_setu32le"),
    ),
    (
        "core.type BytesBuilder.setU64BitsBe()",
        Connection::Helper("bytesbuilder_setu64bitsbe"),
    ),
    (
        "core.type BytesBuilder.setU64BitsLe()",
        Connection::Helper("bytesbuilder_setu64bitsle"),
    ),
    (
        "core.type BytesBuilder.setU8()",
        Connection::Helper("bytesbuilder_setu8"),
    ),
    (
        "core.type BytesBuilder.toBytes()",
        Connection::Helper("bytesbuilder_tobytes"),
    ),
    (
        "core.type Console.log()",
        Connection::Translate(console_log),
    ),
    ("core.type Float64.abs()", Connection::Math("abs")),
    ("core.type Float64.acos()", Connection::Math("acos")),
    ("core.type Float64.asin()", Connection::Math("asin")),
    ("core.type Float64.atan()", Connection::Math("atan")),
    (
        "core.type Float64.atan2()",
        Connection::Helper("float64_atan2"),
    ),
    ("core.type Float64.ceil()", Connection::Math("ceil")),
    ("core.type Float64.cos()", Connection::Math("cos")),
    (
        "core.type Float64.cosh()",
        Connection::Helper("float64_cosh"),
    ),
    ("core.type Float64.e", Connection::Translate(float64_e)),
    ("core.type Float64.exp()", Connection::Math("exp")),
    (
        "core.type Float64.expm1()",
        Connection::Helper("float64_expm1"),
    ),
    ("core.type Float64.floor()", Connection::Math("floor")),
    (
        "core.type Float64.fromBits()",
        Connection::Helper("float64_frombits"),
    ),
    ("core.type Float64.log()", Connection::Math("log")),
    (
        "core.type Float64.log10()",
        Connection::Helper("float64_log10"),
    ),
    (
        "core.type Float64.log1p()",
        Connection::Helper("float64_log1p"),
    ),
    ("core.type Float64.max()", Connection::Helper("float64_max")),
    ("core.type Float64.min()", Connection::Helper("float64_min")),
    (
        "core.type Float64.near()",
        Connection::Helper("float64_near"),
    ),
    ("core.type Float64.pi", Connection::Translate(float64_pi)),
    (
        "core.type Float64.round()",
        Connection::Helper("float64_round"),
    ),
    (
        "core.type Float64.sign()",
        Connection::Helper("float64_sign"),
    ),
    ("core.type Float64.sin()", Connection::Math("sin")),
    (
        "core.type Float64.sinh()",
        Connection::Helper("float64_sinh"),
    ),
    ("core.type Float64.sqrt()", Connection::Math("sqrt")),
    ("core.type Float64.tan()", Connection::Math("tan")),
    (
        "core.type Float64.tanh()",
        Connection::Helper("float64_tanh"),
    ),
    (
        "core.type Float64.toBits()",
        Connection::Helper("float64_tobits"),
    ),
    (
        "core.type Float64.toInt32()",
        Connection::Helper("float64_toint32"),
    ),
    (
        "core.type Float64.toInt32Unsafe()",
        Connection::Helper("float64_toint32unsafe"),
    ),
    (
        "core.type Float64.toInt64()",
        Connection::Helper("float64_toint64"),
    ),
    (
        "core.type Float64.toInt64Unsafe()",
        Connection::Helper("float64_toint64unsafe"),
    ),
    (
        "core.type Float64.toString()",
        Connection::Helper("float64_tostring"),
    ),
    (
        "core.type Int32.get signum()",
        Connection::Helper("int32_signum"),
    ),
    ("core.type Int32.max()", Connection::Math("max")),
    ("core.type Int32.min()", Connection::Math("min")),
    (
        "core.type Int32.toFloat64()",
        Connection::Helper("int32_tofloat64"),
    ),
    (
        "core.type Int32.toInt64()",
        Connection::Helper("int32_toint64"),
    ),
    (
        "core.type Int32.toString()",
        Connection::Translate(int_to_string),
    ),
    ("core.type Int64.max()", Connection::Helper("int64_max")),
    ("core.type Int64.min()", Connection::Helper("int64_min")),
    (
        "core.type Int64.toFloat64()",
        Connection::Helper("int64_tofloat64"),
    ),
    (
        "core.type Int64.toFloat64Unsafe()",
        Connection::Helper("int64_tofloat64unsafe"),
    ),
    (
        "core.type Int64.toInt32()",
        Connection::Helper("int64_toint32"),
    ),
    (
        "core.type Int64.toInt32Unsafe()",
        Connection::Helper("int64_toint32unsafe"),
    ),
    (
        "core.type Int64.toString()",
        Connection::Helper("int64_tostring"),
    ),
    (
        "core.type List.get length()",
        Connection::Helper("list_length"),
    ),
    ("core.type List.get()", Connection::Helper("list_get")),
    ("core.type List.toList()", Connection::Helper("list_tolist")),
    (
        "core.type List.toListBuilder()",
        Connection::Helper("list_tolistbuilder"),
    ),
    (
        "core.type ListBuilder.add()",
        Connection::Helper("listbuilder_add"),
    ),
    (
        "core.type ListBuilder.addAll()",
        Connection::Helper("listbuilder_addall"),
    ),
    (
        "core.type ListBuilder.clear()",
        Connection::Helper("listbuilder_clear"),
    ),
    (
        "core.type ListBuilder.constructor()",
        Connection::Helper("listbuilder_constructor"),
    ),
    (
        "core.type ListBuilder.get length()",
        Connection::Helper("listbuilder_length"),
    ),
    (
        "core.type ListBuilder.removeLast()",
        Connection::Helper("listbuilder_removelast"),
    ),
    (
        "core.type ListBuilder.reverse()",
        Connection::Helper("listbuilder_reverse"),
    ),
    (
        "core.type ListBuilder.set()",
        Connection::Helper("listbuilder_set"),
    ),
    (
        "core.type ListBuilder.sort()",
        Connection::Helper("listbuilder_sort"),
    ),
    (
        "core.type ListBuilder.splice()",
        Connection::Helper("listbuilder_splice"),
    ),
    (
        "core.type ListBuilder.toList()",
        Connection::Helper("listbuilder_tolist"),
    ),
    (
        "core.type ListBuilder.toListBuilder()",
        Connection::Helper("listbuilder_tolistbuilder"),
    ),
    (
        "core.type Listed.filter()",
        Connection::Helper("listed_filter"),
    ),
    (
        "core.type Listed.get isEmpty()",
        Connection::Helper("listed_isempty"),
    ),
    (
        "core.type Listed.get length()",
        Connection::Helper("listed_length"),
    ),
    ("core.type Listed.get()", Connection::Helper("listed_get")),
    (
        "core.type Listed.getOr()",
        Connection::Helper("listed_getor"),
    ),
    ("core.type Listed.join()", Connection::Helper("listed_join")),
    (
        "core.type Listed.reduce()",
        Connection::Helper("listed_reduce"),
    ),
    (
        "core.type Listed.slice()",
        Connection::Helper("listed_slice"),
    ),
    (
        "core.type Listed.sorted()",
        Connection::Helper("listed_sorted"),
    ),
    (
        "core.type Listed.toList()",
        Connection::Helper("listed_tolist"),
    ),
    (
        "core.type Listed.toListBuilder()",
        Connection::Helper("listed_tolistbuilder"),
    ),
    (
        "core.type Map.constructor()",
        Connection::Helper("map_constructor"),
    ),
    (
        "core.type MapBuilder.clear()",
        Connection::Helper("mapbuilder_clear"),
    ),
    (
        "core.type MapBuilder.constructor()",
        Connection::Helper("mapbuilder_constructor"),
    ),
    (
        "core.type MapBuilder.remove()",
        Connection::Helper("mapbuilder_remove"),
    ),
    (
        "core.type MapBuilder.set()",
        Connection::Helper("mapbuilder_set"),
    ),
    (
        "core.type Mapped.forEach()",
        Connection::Helper("mapped_foreach"),
    ),
    (
        "core.type Mapped.get length()",
        Connection::Helper("mapped_length"),
    ),
    ("core.type Mapped.get()", Connection::Helper("mapped_get")),
    (
        "core.type Mapped.getOr()",
        Connection::Helper("mapped_getor"),
    ),
    ("core.type Mapped.has()", Connection::Helper("mapped_has")),
    ("core.type Mapped.keys()", Connection::Helper("mapped_keys")),
    (
        "core.type Mapped.toList()",
        Connection::Helper("mapped_tolist"),
    ),
    (
        "core.type Mapped.toMap()",
        Connection::Helper("mapped_tomap"),
    ),
    (
        "core.type Mapped.toMapBuilder()",
        Connection::Helper("mapped_tomapbuilder"),
    ),
    (
        "core.type Mapped.values()",
        Connection::Helper("mapped_values"),
    ),
    (
        "core.type Pair.constructor()",
        Connection::Helper("pair_constructor"),
    ),
    (
        "core.type PromiseBuilder.breakPromise()",
        Connection::Helper("promisebuilder_breakpromise"),
    ),
    (
        "core.type PromiseBuilder.complete()",
        Connection::Helper("promisebuilder_complete"),
    ),
    (
        "core.type PromiseBuilder.constructor()",
        Connection::Helper("promisebuilder_constructor"),
    ),
    (
        "core.type PromiseBuilder.get promise()",
        Connection::Helper("promisebuilder_promise"),
    ),
    (
        "core.type SafeGenerator.nextSafe()",
        Connection::Translate(next_safe),
    ),
    (
        "core.type String.begin",
        Connection::Translate(string_begin),
    ),
    (
        "core.type String.countBetween()",
        Connection::Helper("string_countbetween"),
    ),
    (
        "core.type String.fromCodePoint()",
        Connection::Helper("string_fromcodepoint"),
    ),
    (
        "core.type String.fromCodePoints()",
        Connection::Helper("string_fromcodepoints"),
    ),
    (
        "core.type String.get end()",
        Connection::Helper("string_end"),
    ),
    (
        "core.type String.get isEmpty()",
        Connection::Translate(is_empty),
    ),
    ("core.type String.get()", Connection::Helper("string_get")),
    (
        "core.type String.hasAtLeast()",
        Connection::Helper("string_hasatleast"),
    ),
    (
        "core.type String.hasIndex()",
        Connection::Helper("string_hasindex"),
    ),
    (
        "core.type String.indexOf()",
        Connection::Helper("string_indexof"),
    ),
    ("core.type String.next()", Connection::Helper("string_next")),
    ("core.type String.prev()", Connection::Helper("string_prev")),
    (
        "core.type String.slice()",
        Connection::Helper("string_slice"),
    ),
    (
        "core.type String.split()",
        Connection::Helper("string_split"),
    ),
    ("core.type String.step()", Connection::Helper("string_step")),
    (
        "core.type String.toFloat64()",
        Connection::Helper("string_tofloat64"),
    ),
    (
        "core.type String.toInt32()",
        Connection::Helper("string_toint32"),
    ),
    (
        "core.type String.toInt64()",
        Connection::Helper("string_toint64"),
    ),
    ("core.type String.toString()", Connection::Same),
    ("core.type String.toUtf8()", Connection::Same),
    (
        "core.type StringBuilder.append()",
        Connection::Helper("stringbuilder_append"),
    ),
    (
        "core.type StringBuilder.appendBetween()",
        Connection::Helper("stringbuilder_appendbetween"),
    ),
    (
        "core.type StringBuilder.appendCodePoint()",
        Connection::Helper("stringbuilder_appendcodepoint"),
    ),
    (
        "core.type StringBuilder.clear()",
        Connection::Helper("stringbuilder_clear"),
    ),
    (
        "core.type StringBuilder.constructor()",
        Connection::Helper("stringbuilder_constructor"),
    ),
    (
        "core.type StringBuilder.get end()",
        Connection::Helper("stringbuilder_end"),
    ),
    (
        "core.type StringBuilder.toString()",
        Connection::Helper("stringbuilder_tostring"),
    ),
    (
        "core.type StringIndex.none",
        Connection::Translate(string_index_none),
    ),
    (
        "core.type StringIndexOption.compareTo()",
        Connection::Translate(string_index_compare_to),
    ),
    (
        "core.type StringIndexOption.eq()",
        Connection::Translate(equals),
    ),
];

/// How a connected type is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TypeConnection {
    /// Not kept: a module `let` of this type isn't declared, and its
    /// methods ignore it as a receiver. `Console` is, since `Console.log`
    /// is `temper.log`, as Kotlin's is (Kotlin keeps a `0.0` for the
    /// console).
    Erased,
}

/// Sorted by qname.
pub const TYPES: &[(&str, TypeConnection)] = &[("core.type Console", TypeConnection::Erased)];

/// The runtime function a std key connects to, as Kotlin's Lua support
/// network names it: the key's parts after its module, each its last
/// word without parentheses, joined by `_` and lowercased
/// (`std/testing.type Test.get passing()` is `test_passing`).
pub fn std_helper(key: &str) -> Option<String> {
    if !key.starts_with("std/") {
        return None;
    }
    let parts: Vec<String> = (key.split(['.']).skip(1))
        .flat_map(|p| p.split("::"))
        .map(|p| {
            p.rsplit(' ')
                .next()
                .unwrap_or(p)
                .trim_end_matches(['(', ')'])
        })
        .map(str::to_lowercase)
        .collect();
    Some(parts.join("_"))
}

/// The connection for a declaration's qname.
pub fn lookup(qname: &str) -> Option<Connection> {
    TABLE
        .binary_search_by_key(&qname, |(k, _)| k)
        .ok()
        .map(|i| TABLE[i].1)
}

/// The connection for a type's qname.
pub fn lookup_type(qname: &str) -> Option<TypeConnection> {
    TYPES
        .binary_search_by_key(&qname, |(k, _)| k)
        .ok()
        .map(|i| TYPES[i].1)
}

/// `temper.log(message)`, Lua's `print` but on Lua 5.1, whose `print`
/// stops at a NUL.
fn console_log(t: &mut Translator<'_>, args: &[NodeId]) -> Result<Expr, NotYet> {
    let [console, message] = args else {
        return Err(NotYet {
            what: "`Console.log` with other than a message".into(),
        });
    };
    if !t.is_erased(*console) {
        return Err(NotYet {
            what: "a console other than the module's".into(),
        });
    }
    let message = t.expr(*message)?;
    t.uses_temper = true;
    Ok(Expr::name("temper").method("log", vec![message]))
}

/// The receiver and the radix, if given.
fn receiver_and_radix(
    t: &Translator<'_>,
    args: &[NodeId],
) -> Result<(NodeId, Option<NodeId>), NotYet> {
    match args {
        [n] => Ok((*n, None)),
        [n, r] if matches!(t.node(*r), Node::Omitted {}) => Ok((*n, None)),
        [n, r] => Ok((*n, Some(*r))),
        _ => Err(NotYet {
            what: "`toString` without its receiver".into(),
        }),
    }
}

/// `Int32.toString()`: `tostring(n)`, or with a radix, the runtime's
/// `temper.int32_tostring(n, radix)`, as Kotlin's.
fn int_to_string(t: &mut Translator<'_>, args: &[NodeId]) -> Result<Expr, NotYet> {
    let (n, radix) = receiver_and_radix(t, args)?;
    let n = t.expr(n)?;
    match radix {
        None => Ok(Expr::name("tostring").call(vec![n])),
        Some(r) => {
            let r = t.expr(r)?;
            Ok(crate::ops::temper().method("int32_tostring", vec![n, r]))
        }
    }
}

/// `Boolean.toString()`: `tostring(b)`, as Kotlin's.
fn boolean_to_string(t: &mut Translator<'_>, args: &[NodeId]) -> Result<Expr, NotYet> {
    let (b, _) = receiver_and_radix(t, args)?;
    Ok(Expr::name("tostring").call(vec![t.expr(b)?]))
}

/// `s == ""`, where Kotlin's is `#s == 0`.
fn is_empty(t: &mut Translator<'_>, args: &[NodeId]) -> Result<Expr, NotYet> {
    let [s] = args else {
        return Err(NotYet {
            what: "`isEmpty` without its receiver".into(),
        });
    };
    Ok(Expr::bin(Bin::Eq, t.expr(*s)?, Expr::Str(String::new())))
}

/// `temper.float64_e()`, as Kotlin's.
fn float64_e(t: &mut Translator<'_>, _: &[NodeId]) -> Result<Expr, NotYet> {
    t.uses_temper = true;
    Ok(crate::ops::temper().method("float64_e", Vec::new()))
}

/// `math.pi`, as Kotlin's.
fn float64_pi(_: &mut Translator<'_>, _: &[NodeId]) -> Result<Expr, NotYet> {
    Ok(Expr::name("math").member("pi"))
}

/// `1`: string indices are byte offsets from 1, as Kotlin's.
fn string_begin(_: &mut Translator<'_>, _: &[NodeId]) -> Result<Expr, NotYet> {
    Ok(Expr::Int(1))
}

/// `{ temper.generator_next(g) }`: a step's result as a table, `{ true,
/// value }`, or `{}` once the generator is done, since the runtime's
/// generators give Lua's `for` loops `true` and the value, or nothing.
fn next_safe(t: &mut Translator<'_>, args: &[NodeId]) -> Result<Expr, NotYet> {
    let [g] = args else {
        return Err(NotYet {
            what: "nextSafe's arguments".into(),
        });
    };
    let g = t.expr(*g)?;
    t.uses_temper = true;
    Ok(Expr::Array(vec![
        crate::ops::temper().method("generator_next", vec![g]),
    ]))
}

/// `-1`, no string index, as Kotlin's.
fn string_index_none(_: &mut Translator<'_>, _: &[NodeId]) -> Result<Expr, NotYet> {
    Ok(Expr::Int(-1))
}

/// The two operands of a string index option's operator method.
fn operands(t: &mut Translator<'_>, args: &[NodeId]) -> Result<(Expr, Expr), NotYet> {
    let [a, b] = args else {
        return Err(NotYet {
            what: "a string index comparison without two operands".into(),
        });
    };
    Ok((t.expr(*a)?, t.expr(*b)?))
}

/// `a - b`: string indices, and no index, are integers, as Kotlin's.
fn string_index_compare_to(t: &mut Translator<'_>, args: &[NodeId]) -> Result<Expr, NotYet> {
    let (a, b) = operands(t, args)?;
    Ok(Expr::bin(Bin::Sub, a, b))
}

fn bytes_length(t: &mut Translator<'_>, args: &[NodeId]) -> Result<Expr, NotYet> {
    let [b] = args else {
        return Err(NotYet {
            what: "`Bytes.length` without its receiver".into(),
        });
    };
    Ok(Expr::unary(Unary::Len, t.expr(*b)?))
}

fn bytes_get(t: &mut Translator<'_>, args: &[NodeId]) -> Result<Expr, NotYet> {
    let [b, i] = args else {
        return Err(NotYet {
            what: "`Bytes.get` without an index".into(),
        });
    };
    let (b, i) = (t.expr(*b)?, t.expr(*i)?);
    t.uses_temper = true;
    let call = crate::ops::temper().method("bytes_get", vec![b.clone(), i.clone()]);
    let simple = |e: &Expr| matches!(e, Expr::Name(_) | Expr::Int(_));
    if !simple(&b) || !simple(&i) {
        return Ok(call);
    }
    let at = Expr::bin(Bin::Add, i.clone(), Expr::Int(1));
    let byte = Expr::name("string").method("byte", vec![b, at]);
    let checked = Expr::bin(Bin::And, Expr::bin(Bin::Ge, i, Expr::Int(0)), byte);
    Ok(Expr::bin(Bin::Or, checked, call))
}

/// `a == b`.
fn equals(t: &mut Translator<'_>, args: &[NodeId]) -> Result<Expr, NotYet> {
    let (a, b) = operands(t, args)?;
    Ok(Expr::bin(Bin::Eq, a, b))
}

/// Whether this backend connects a std declaration, by its key
/// (`temper_tmpl::qname::std_key`): Kotlin's Lua (`LuaSupportNetwork.kt`)
/// connects every std key, to the runtime function the key spells
/// (`temper.test_bail`), so a std `@connected` member never uses its
/// Temper body here. Which std keys a backend connects is its own
/// (notes/tmpl/open-questions.md, 48).
pub fn connects_std(key: &str) -> bool {
    key.starts_with("std/")
}
