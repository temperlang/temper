//! The connection tables: how core's connected declarations and types are
//! written, by qname, with Kotlin's strings as keys (notes/tmpl/names.md,
//! "Connected declarations"). Each entry gives what Kotlin's C++ backend
//! gives for it (its `CppSupportNetwork.kt`), or a plainer equivalent:
//! `isEmpty` is `s.empty()` rather than `core::String::isEmpty(s)`, and
//! `Int32`'s `toString()`, `min`, and `max` are `std::to_string`,
//! `std::min`, and `std::max` rather than the runtime's wrappers of them.

use crate::NotYet;
use crate::translate::Translator;
use crate::tree::{Bin, Expr};
use temper_tmpl::{Node, NodeId};

/// Custom output: from the call's argument nodes, a method's receiver
/// first, and `Omitted` for an argument left out.
pub type Hook = fn(&mut Translator<'_>, &[NodeId]) -> Result<Expr, NotYet>;

/// How a connected declaration is written.
#[derive(Clone, Copy)]
pub enum Connection {
    /// A function, given the arguments, a method's receiver first: of
    /// the runtime's, relative to `temper::core` (`Console::log`), or of
    /// the standard library's, qualified (`std::min`).
    Call(&'static str),
    /// A function template of the runtime's, given its receiver's type
    /// arguments, which C++ can't always deduce (a list of
    /// `core::Str`s and a concatenation's `std::string`), then the
    /// arguments, the receiver first: `core::List::getOr<core::Str>(built,
    /// 5, TEMPER_STR("?"))`.
    Templated(&'static str),
    /// A function template of the runtime's that makes the call's value,
    /// given that type's arguments: `core::Map::make<core::Str,
    /// int32_t>(entries)`.
    Making(&'static str),
    /// A function template of the runtime's given the class the call
    /// makes, then the arguments: `core::Date::makeDate<Date>(y, m, d)`,
    /// as Kotlin's for std's `Date`.
    Made(&'static str),
    /// A static function of the runtime's class template that the call
    /// makes, given the arguments: `core::ValueResult<T>::make(v)`.
    Static(&'static str, &'static str),
    /// Custom output.
    Translate(Hook),
}

pub const BOUNDARY: &[temper_tmpl::boundary::HostMutable] = &[temper_tmpl::boundary::HostMutable {
    ty: "core.type Bytes",
    copy_in: "core.bytesFromHost()",
    copy_out: None,
}];

/// Sorted by qname.
pub const TABLE: &[(&str, Connection)] = &[
    ("core.async()", Connection::Call("async_run")),
    ("core.awakeUpon()", Connection::Call("awake_upon")),
    ("core.bytesFromHost()", Connection::Call("Bytes::fromHost")),
    ("core.doneResult()", Connection::Call("doneResult")),
    ("core.empty()", Connection::Call("empty")),
    (
        "core.fromValidUtf8()",
        Connection::Call("Bytes::fromValidUtf8"),
    ),
    ("core.getConsole()", Connection::Translate(get_console)),
    (
        "core.getPromiseResultSync()",
        Connection::Call("get_promise_result_sync"),
    ),
    ("core.listedMap()", Connection::Call("List::map")),
    (
        "core.listedReduceFrom()",
        Connection::Call("List::reduceFrom"),
    ),
    (
        "core.listedReduceFromIndex()",
        Connection::Call("List::reduceFromIndex"),
    ),
    (
        "core.mappedToListWith()",
        Connection::Call("Mapped::toListWith"),
    ),
    (
        "core.safeAdaptGeneratorFn()",
        Connection::Making("safe_adapt_generator_fn"),
    ),
    (
        "core.type Boolean.toString()",
        Connection::Call("Boolean::toString"),
    ),
    (
        "core.type Bytes.concat()",
        Connection::Call("Bytes::concat"),
    ),
    ("core.type Bytes.eq()", Connection::Call("Bytes::eq")),
    (
        "core.type Bytes.get length()",
        Connection::Call("Bytes::length"),
    ),
    ("core.type Bytes.get()", Connection::Call("Bytes::get")),
    (
        "core.type Bytes.getF64Be()",
        Connection::Call("Bytes::getF64Be"),
    ),
    (
        "core.type Bytes.getF64Le()",
        Connection::Call("Bytes::getF64Le"),
    ),
    (
        "core.type Bytes.getI16Be()",
        Connection::Call("Bytes::getI16Be"),
    ),
    (
        "core.type Bytes.getI16Le()",
        Connection::Call("Bytes::getI16Le"),
    ),
    (
        "core.type Bytes.getI32Be()",
        Connection::Call("Bytes::getI32Be"),
    ),
    (
        "core.type Bytes.getI32Le()",
        Connection::Call("Bytes::getI32Le"),
    ),
    (
        "core.type Bytes.getI64Be()",
        Connection::Call("Bytes::getI64Be"),
    ),
    (
        "core.type Bytes.getI64Le()",
        Connection::Call("Bytes::getI64Le"),
    ),
    ("core.type Bytes.getI8()", Connection::Call("Bytes::getI8")),
    (
        "core.type Bytes.getU16Be()",
        Connection::Call("Bytes::getU16Be"),
    ),
    (
        "core.type Bytes.getU16Le()",
        Connection::Call("Bytes::getU16Le"),
    ),
    (
        "core.type Bytes.getU32Be()",
        Connection::Call("Bytes::getU32Be"),
    ),
    (
        "core.type Bytes.getU32Le()",
        Connection::Call("Bytes::getU32Le"),
    ),
    (
        "core.type Bytes.getU64BitsBe()",
        Connection::Call("Bytes::getI64Be"),
    ),
    (
        "core.type Bytes.getU64BitsLe()",
        Connection::Call("Bytes::getI64Le"),
    ),
    ("core.type Bytes.getU8()", Connection::Call("Bytes::getU8")),
    ("core.type Bytes.slice()", Connection::Call("Bytes::slice")),
    (
        "core.type BytesBuilder.append()",
        Connection::Call("BytesBuilder::append"),
    ),
    (
        "core.type BytesBuilder.appendF64Be()",
        Connection::Call("BytesBuilder::appendF64Be"),
    ),
    (
        "core.type BytesBuilder.appendF64Le()",
        Connection::Call("BytesBuilder::appendF64Le"),
    ),
    (
        "core.type BytesBuilder.appendI16Be()",
        Connection::Call("BytesBuilder::appendI16Be"),
    ),
    (
        "core.type BytesBuilder.appendI16Le()",
        Connection::Call("BytesBuilder::appendI16Le"),
    ),
    (
        "core.type BytesBuilder.appendI32Be()",
        Connection::Call("BytesBuilder::appendI32Be"),
    ),
    (
        "core.type BytesBuilder.appendI32Le()",
        Connection::Call("BytesBuilder::appendI32Le"),
    ),
    (
        "core.type BytesBuilder.appendI64Be()",
        Connection::Call("BytesBuilder::appendI64Be"),
    ),
    (
        "core.type BytesBuilder.appendI64Le()",
        Connection::Call("BytesBuilder::appendI64Le"),
    ),
    (
        "core.type BytesBuilder.appendI8()",
        Connection::Call("BytesBuilder::appendI8"),
    ),
    (
        "core.type BytesBuilder.appendU16Be()",
        Connection::Call("BytesBuilder::appendU16Be"),
    ),
    (
        "core.type BytesBuilder.appendU16Le()",
        Connection::Call("BytesBuilder::appendU16Le"),
    ),
    (
        "core.type BytesBuilder.appendU32Be()",
        Connection::Call("BytesBuilder::appendU32Be"),
    ),
    (
        "core.type BytesBuilder.appendU32Le()",
        Connection::Call("BytesBuilder::appendU32Le"),
    ),
    (
        "core.type BytesBuilder.appendU64BitsBe()",
        Connection::Call("BytesBuilder::appendI64Be"),
    ),
    (
        "core.type BytesBuilder.appendU64BitsLe()",
        Connection::Call("BytesBuilder::appendI64Le"),
    ),
    (
        "core.type BytesBuilder.appendU8()",
        Connection::Call("BytesBuilder::appendU8"),
    ),
    (
        "core.type BytesBuilder.appendUtf8()",
        Connection::Call("BytesBuilder::appendUtf8"),
    ),
    (
        "core.type BytesBuilder.constructor()",
        Connection::Call("BytesBuilder::make"),
    ),
    (
        "core.type BytesBuilder.get length()",
        Connection::Call("BytesBuilder::length"),
    ),
    (
        "core.type BytesBuilder.setF64Be()",
        Connection::Call("BytesBuilder::setF64Be"),
    ),
    (
        "core.type BytesBuilder.setF64Le()",
        Connection::Call("BytesBuilder::setF64Le"),
    ),
    (
        "core.type BytesBuilder.setI16Be()",
        Connection::Call("BytesBuilder::setI16Be"),
    ),
    (
        "core.type BytesBuilder.setI16Le()",
        Connection::Call("BytesBuilder::setI16Le"),
    ),
    (
        "core.type BytesBuilder.setI32Be()",
        Connection::Call("BytesBuilder::setI32Be"),
    ),
    (
        "core.type BytesBuilder.setI32Le()",
        Connection::Call("BytesBuilder::setI32Le"),
    ),
    (
        "core.type BytesBuilder.setI64Be()",
        Connection::Call("BytesBuilder::setI64Be"),
    ),
    (
        "core.type BytesBuilder.setI64Le()",
        Connection::Call("BytesBuilder::setI64Le"),
    ),
    (
        "core.type BytesBuilder.setI8()",
        Connection::Call("BytesBuilder::setI8"),
    ),
    (
        "core.type BytesBuilder.setU16Be()",
        Connection::Call("BytesBuilder::setU16Be"),
    ),
    (
        "core.type BytesBuilder.setU16Le()",
        Connection::Call("BytesBuilder::setU16Le"),
    ),
    (
        "core.type BytesBuilder.setU32Be()",
        Connection::Call("BytesBuilder::setU32Be"),
    ),
    (
        "core.type BytesBuilder.setU32Le()",
        Connection::Call("BytesBuilder::setU32Le"),
    ),
    (
        "core.type BytesBuilder.setU64BitsBe()",
        Connection::Call("BytesBuilder::setI64Be"),
    ),
    (
        "core.type BytesBuilder.setU64BitsLe()",
        Connection::Call("BytesBuilder::setI64Le"),
    ),
    (
        "core.type BytesBuilder.setU8()",
        Connection::Call("BytesBuilder::setU8"),
    ),
    (
        "core.type BytesBuilder.toBytes()",
        Connection::Call("BytesBuilder::toBytes"),
    ),
    ("core.type Console.log()", Connection::Call("Console::log")),
    ("core.type Float64.abs()", Connection::Call("Float64::abs")),
    (
        "core.type Float64.acos()",
        Connection::Call("Float64::acos"),
    ),
    (
        "core.type Float64.asin()",
        Connection::Call("Float64::asin"),
    ),
    (
        "core.type Float64.atan()",
        Connection::Call("Float64::atan"),
    ),
    (
        "core.type Float64.atan2()",
        Connection::Call("Float64::atan2"),
    ),
    (
        "core.type Float64.ceil()",
        Connection::Call("Float64::ceil"),
    ),
    ("core.type Float64.cos()", Connection::Call("Float64::cos")),
    (
        "core.type Float64.cosh()",
        Connection::Call("Float64::cosh"),
    ),
    ("core.type Float64.e", Connection::Call("Float64::e")),
    ("core.type Float64.exp()", Connection::Call("Float64::exp")),
    (
        "core.type Float64.expm1()",
        Connection::Call("Float64::expm1"),
    ),
    (
        "core.type Float64.floor()",
        Connection::Call("Float64::floor"),
    ),
    (
        "core.type Float64.fromBits()",
        Connection::Call("Float64::fromBits"),
    ),
    ("core.type Float64.log()", Connection::Call("Float64::log")),
    (
        "core.type Float64.log10()",
        Connection::Call("Float64::log10"),
    ),
    (
        "core.type Float64.log1p()",
        Connection::Call("Float64::log1p"),
    ),
    ("core.type Float64.max()", Connection::Call("Float64::max")),
    ("core.type Float64.min()", Connection::Call("Float64::min")),
    (
        "core.type Float64.near()",
        Connection::Translate(float64_near),
    ),
    ("core.type Float64.pi", Connection::Call("Float64::pi")),
    (
        "core.type Float64.round()",
        Connection::Call("Float64::round"),
    ),
    (
        "core.type Float64.sign()",
        Connection::Call("Float64::sign"),
    ),
    ("core.type Float64.sin()", Connection::Call("Float64::sin")),
    (
        "core.type Float64.sinh()",
        Connection::Call("Float64::sinh"),
    ),
    (
        "core.type Float64.sqrt()",
        Connection::Call("Float64::sqrt"),
    ),
    ("core.type Float64.tan()", Connection::Call("Float64::tan")),
    (
        "core.type Float64.tanh()",
        Connection::Call("Float64::tanh"),
    ),
    (
        "core.type Float64.toBits()",
        Connection::Call("Float64::toBits"),
    ),
    (
        "core.type Float64.toInt32()",
        Connection::Call("Float64::toInt32"),
    ),
    (
        "core.type Float64.toInt32Unsafe()",
        Connection::Call("Float64::toInt32Unsafe"),
    ),
    (
        "core.type Float64.toInt64()",
        Connection::Call("Float64::toInt64"),
    ),
    (
        "core.type Float64.toInt64Unsafe()",
        Connection::Call("Float64::toInt64Unsafe"),
    ),
    (
        "core.type Float64.toString()",
        Connection::Call("Float64::toString"),
    ),
    (
        "core.type Int32.get signum()",
        Connection::Call("Int::signum"),
    ),
    ("core.type Int32.max()", Connection::Call("std::max")),
    ("core.type Int32.min()", Connection::Call("std::min")),
    (
        "core.type Int32.toFloat64()",
        Connection::Call("Int::toFloat64"),
    ),
    (
        "core.type Int32.toInt64()",
        Connection::Call("Int::toInt64"),
    ),
    (
        "core.type Int32.toString()",
        Connection::Translate(int_to_string),
    ),
    ("core.type Int64.max()", Connection::Call("std::max")),
    ("core.type Int64.min()", Connection::Call("std::min")),
    (
        "core.type Int64.toFloat64()",
        Connection::Call("Int64::toFloat64"),
    ),
    (
        "core.type Int64.toFloat64Unsafe()",
        Connection::Call("Int64::toFloat64Unsafe"),
    ),
    (
        "core.type Int64.toInt32()",
        Connection::Call("Int64::toInt32"),
    ),
    (
        "core.type Int64.toInt32Unsafe()",
        Connection::Call("Int64::toInt32Unsafe"),
    ),
    (
        "core.type Int64.toString()",
        Connection::Translate(int64_to_string),
    ),
    (
        "core.type List.get length()",
        Connection::Templated("List::length"),
    ),
    ("core.type List.get()", Connection::Templated("List::get")),
    ("core.type List.toList()", Connection::Translate(same)),
    (
        "core.type List.toListBuilder()",
        Connection::Templated("List::toListBuilder"),
    ),
    (
        "core.type ListBuilder.add()",
        Connection::Templated("ListBuilder::add"),
    ),
    (
        "core.type ListBuilder.addAll()",
        Connection::Templated("ListBuilder::addAll"),
    ),
    (
        "core.type ListBuilder.clear()",
        Connection::Templated("ListBuilder::clear"),
    ),
    (
        "core.type ListBuilder.constructor()",
        Connection::Making("ListBuilder::make"),
    ),
    (
        "core.type ListBuilder.get length()",
        Connection::Templated("List::length"),
    ),
    (
        "core.type ListBuilder.removeLast()",
        Connection::Templated("ListBuilder::removeLast"),
    ),
    (
        "core.type ListBuilder.reverse()",
        Connection::Templated("ListBuilder::reverse"),
    ),
    (
        "core.type ListBuilder.set()",
        Connection::Templated("ListBuilder::set"),
    ),
    (
        "core.type ListBuilder.sort()",
        Connection::Call("ListBuilder::sort"),
    ),
    (
        "core.type ListBuilder.splice()",
        Connection::Templated("ListBuilder::splice"),
    ),
    (
        "core.type ListBuilder.toList()",
        Connection::Templated("List::toList"),
    ),
    (
        "core.type ListBuilder.toListBuilder()",
        Connection::Templated("List::toListBuilder"),
    ),
    (
        "core.type Listed.filter()",
        Connection::Call("List::filter"),
    ),
    (
        "core.type Listed.get isEmpty()",
        Connection::Templated("List::isEmpty"),
    ),
    (
        "core.type Listed.get length()",
        Connection::Templated("List::length"),
    ),
    ("core.type Listed.get()", Connection::Templated("List::get")),
    (
        "core.type Listed.getOr()",
        Connection::Templated("List::getOr"),
    ),
    ("core.type Listed.join()", Connection::Call("List::join")),
    (
        "core.type Listed.reduce()",
        Connection::Call("List::reduce"),
    ),
    (
        "core.type Listed.slice()",
        Connection::Templated("List::slice"),
    ),
    (
        "core.type Listed.sorted()",
        Connection::Call("List::sorted"),
    ),
    (
        "core.type Listed.toList()",
        Connection::Templated("List::toList"),
    ),
    (
        "core.type Listed.toListBuilder()",
        Connection::Templated("List::toListBuilder"),
    ),
    (
        "core.type Map.constructor()",
        Connection::Making("Map::make"),
    ),
    (
        "core.type Map.forEach()",
        Connection::Call("Mapped::forEach"),
    ),
    (
        "core.type MapBuilder.clear()",
        Connection::Templated("MapBuilder::clear"),
    ),
    (
        "core.type MapBuilder.constructor()",
        Connection::Making("Map::make"),
    ),
    (
        "core.type MapBuilder.remove()",
        Connection::Templated("MapBuilder::remove"),
    ),
    (
        "core.type MapBuilder.set()",
        Connection::Templated("MapBuilder::set"),
    ),
    (
        "core.type Mapped.get length()",
        Connection::Templated("Mapped::length"),
    ),
    (
        "core.type Mapped.get()",
        Connection::Templated("Mapped::get"),
    ),
    (
        "core.type Mapped.getOr()",
        Connection::Templated("Mapped::getOr"),
    ),
    (
        "core.type Mapped.has()",
        Connection::Templated("Mapped::has"),
    ),
    (
        "core.type Mapped.keys()",
        Connection::Templated("Mapped::keys"),
    ),
    (
        "core.type Mapped.toList()",
        Connection::Templated("Mapped::toList"),
    ),
    (
        "core.type Mapped.toMap()",
        Connection::Templated("Mapped::toMap"),
    ),
    (
        "core.type Mapped.toMapBuilder()",
        Connection::Templated("Mapped::toMapBuilder"),
    ),
    (
        "core.type Mapped.values()",
        Connection::Templated("Mapped::values"),
    ),
    (
        "core.type Pair.constructor()",
        Connection::Making("PairFactory::make"),
    ),
    (
        "core.type PromiseBuilder.breakPromise()",
        Connection::Call("breakpromise"),
    ),
    (
        "core.type PromiseBuilder.complete()",
        Connection::Call("complete"),
    ),
    (
        "core.type PromiseBuilder.constructor()",
        Connection::Making("PromiseBuilderNs::make"),
    ),
    (
        "core.type PromiseBuilder.get promise()",
        Connection::Call("getpromise"),
    ),
    (
        "core.type SafeGenerator.nextSafe()",
        Connection::Call("next"),
    ),
    ("core.type String.begin", Connection::Call("String::begin")),
    (
        "core.type String.countBetween()",
        Connection::Call("String::countBetween"),
    ),
    (
        "core.type String.fromCodePoint()",
        Connection::Call("String::fromCodepoint"),
    ),
    (
        "core.type String.fromCodePoints()",
        Connection::Call("String::fromCodepoints"),
    ),
    (
        "core.type String.get end()",
        Connection::Call("String::end"),
    ),
    (
        "core.type String.get isEmpty()",
        Connection::Translate(is_empty),
    ),
    ("core.type String.get()", Connection::Call("String::get")),
    (
        "core.type String.hasAtLeast()",
        Connection::Call("String::hasAtLeast"),
    ),
    (
        "core.type String.hasIndex()",
        Connection::Call("String::hasIndex"),
    ),
    (
        "core.type String.indexOf()",
        Connection::Call("String::indexOf"),
    ),
    ("core.type String.next()", Connection::Call("String::next")),
    ("core.type String.prev()", Connection::Call("String::prev")),
    (
        "core.type String.slice()",
        Connection::Call("String::slice"),
    ),
    (
        "core.type String.split()",
        Connection::Call("String::split"),
    ),
    ("core.type String.step()", Connection::Call("String::step")),
    (
        "core.type String.toFloat64()",
        Connection::Call("String::toFloat64"),
    ),
    (
        "core.type String.toInt32()",
        Connection::Call("String::toInt32"),
    ),
    (
        "core.type String.toInt64()",
        Connection::Call("String::toInt64"),
    ),
    ("core.type String.toString()", Connection::Translate(same)),
    (
        "core.type String.toUtf8()",
        Connection::Call("Bytes::toUtf8"),
    ),
    (
        "core.type StringBuilder.append()",
        Connection::Call("StringBuilder::append"),
    ),
    (
        "core.type StringBuilder.appendBetween()",
        Connection::Call("StringBuilder::appendBetween"),
    ),
    (
        "core.type StringBuilder.appendCodePoint()",
        Connection::Call("StringBuilder::appendCodepoint"),
    ),
    (
        "core.type StringBuilder.clear()",
        Connection::Call("StringBuilder::clear"),
    ),
    (
        "core.type StringBuilder.constructor()",
        Connection::Call("StringBuilder::make"),
    ),
    (
        "core.type StringBuilder.get end()",
        Connection::Call("StringBuilder::end"),
    ),
    (
        "core.type StringBuilder.toString()",
        Connection::Call("StringBuilder::toString"),
    ),
    (
        "core.type StringIndex.none",
        Connection::Call("String::none"),
    ),
    (
        "core.type StringIndexOption.compareTo()",
        Connection::Call("Compare::cmp"),
    ),
    (
        "core.type StringIndexOption.eq()",
        Connection::Translate(index_eq),
    ),
    (
        "core.type ValueResult.constructor()",
        Connection::Static("ValueResult", "make"),
    ),
    // The runtime's `testBail(test)`, as Kotlin's: it throws.
    (
        "std/collections.type BitVector.constructor()",
        Connection::Call("BitVector::make"),
    ),
    (
        "std/collections.type BitVector.get()",
        Connection::Call("BitVector::get"),
    ),
    (
        "std/collections.type BitVector.set()",
        Connection::Call("BitVector::set"),
    ),
    (
        "std/collections.type Queue.add()",
        Connection::Templated("Queue::add"),
    ),
    (
        "std/collections.type Queue.constructor()",
        Connection::Making("Queue::make"),
    ),
    (
        "std/collections.type Queue.get isEmpty()",
        Connection::Templated("Queue::isEmpty"),
    ),
    (
        "std/collections.type Queue.removeFirst()",
        Connection::Templated("Queue::removeFirst"),
    ),
    (
        "std/regex.type Regex.compiledFind()",
        Connection::Call("Regex::compiledFind"),
    ),
    (
        "std/regex.type Regex.compiledFound()",
        Connection::Call("Regex::compiledFound"),
    ),
    (
        "std/regex.type Regex.compiledReplace()",
        Connection::Call("Regex::compiledReplace"),
    ),
    (
        "std/regex.type Regex.compiledSplit()",
        Connection::Call("Regex::compiledSplit"),
    ),
    (
        "std/regex.type RegexFormatter.pushCaptureName()",
        Connection::Call("Regex::pushCaptureName"),
    ),
    (
        "std/regex.type RegexFormatter.pushCodeTo()",
        Connection::Call("Regex::pushCodeTo"),
    ),
    (
        "std/regex.type RegexFormatter.regexCompileFormatted()",
        Connection::Call("Regex::compileFormatted"),
    ),
    (
        "std/temporal.type Date.constructor()",
        Connection::Made("Date::makeDate"),
    ),
    (
        "std/temporal.type Date.fromIsoString()",
        Connection::Made("Date::fromIso"),
    ),
    (
        "std/temporal.type Date.get dayOfWeek()",
        Connection::Translate(date_day_of_week),
    ),
    (
        "std/temporal.type Date.toString()",
        Connection::Call("Date::toString"),
    ),
    (
        "std/temporal.type Date.today()",
        Connection::Made("Date::today"),
    ),
    (
        "std/temporal.type Date.yearsBetween()",
        Connection::Call("Date::yearsBetween"),
    ),
    ("std/testing.type Test.bail()", Connection::Call("testBail")),
];

/// How a connected type is written, relative to `temper::core` where it
/// starts with `core::`, which the header spells out, and with its one
/// type argument for `{item}`.
/// Sorted by qname. String indices are `int32_t`, and the others the
/// runtime's, as Kotlin's.
pub const TYPES: &[(&str, &str)] = &[
    (
        "core.type Bytes",
        "std::shared_ptr<std::vector<uint8_t> const>",
    ),
    (
        "core.type BytesBuilder",
        "std::shared_ptr<std::vector<uint8_t>>",
    ),
    ("core.type Console", "std::shared_ptr<core::Console::Type>"),
    ("core.type Empty", "std::shared_ptr<core::Empty>"),
    ("core.type NoStringIndex", "int32_t"),
    ("core.type StringBuilder", "std::shared_ptr<std::string>"),
    ("core.type StringIndex", "int32_t"),
    ("core.type StringIndexOption", "int32_t"),
    (
        "std/collections.type BitVector",
        "std::shared_ptr<std::vector<bool>>",
    ),
    (
        "std/collections.type Queue",
        "std::shared_ptr<std::deque<{item}>>",
    ),
];

/// The connection for a declaration's qname.
pub fn lookup(qname: &str) -> Option<Connection> {
    TABLE
        .binary_search_by_key(&qname, |(k, _)| k)
        .ok()
        .map(|i| TABLE[i].1)
}

/// The connection for a type's qname.
pub fn lookup_type(qname: &str) -> Option<&'static str> {
    TYPES
        .binary_search_by_key(&qname, |(k, _)| k)
        .ok()
        .map(|i| TYPES[i].1)
}

/// `core::Console::get_console()`, which logs to `std::cout`, as
/// Kotlin's; it takes no name.
fn get_console(t: &mut Translator<'_>, args: &[NodeId]) -> Result<Expr, NotYet> {
    match args {
        [] => {}
        [n] if matches!(t.node(*n), Node::Omitted {}) => {}
        _ => {
            return Err(NotYet {
                what: "`getConsole` with a name".into(),
            });
        }
    }
    Ok(t.core("Console::get_console").call(Vec::new()))
}

/// `s.empty()`, where Kotlin's is `core::String::isEmpty(s)`.
fn is_empty(t: &mut Translator<'_>, args: &[NodeId]) -> Result<Expr, NotYet> {
    let [s] = args else {
        return Err(NotYet {
            what: "`String.isEmpty` without its receiver".into(),
        });
    };
    let s = t.expr(*s)?;
    Ok(s.method("empty", Vec::new()))
}

/// `std::to_string(n)` without a radix, else the runtime's
/// `core::Int64::toString(n, radix)`.
fn int64_to_string(t: &mut Translator<'_>, args: &[NodeId]) -> Result<Expr, NotYet> {
    match args {
        [n] => Ok(Expr::name("std::to_string").call(vec![t.expr(*n)?])),
        [n, r] if matches!(t.node(*r), Node::Omitted {}) => {
            Ok(Expr::name("std::to_string").call(vec![t.expr(*n)?]))
        }
        [n, r] => {
            let args = t.operands(&[*n, *r])?;
            Ok(t.core("Int64::toString").call(args))
        }
        _ => Err(NotYet {
            what: "`Int64.toString` without its receiver".into(),
        }),
    }
}

/// `std::to_string(n)` without a radix, else the runtime's
/// `core::Int::toString(n, radix)`, which writes its own digits.
fn int_to_string(t: &mut Translator<'_>, args: &[NodeId]) -> Result<Expr, NotYet> {
    let (n, radix) = match args {
        [n] => (*n, None),
        [n, r] if matches!(t.node(*r), Node::Omitted {}) => (*n, None),
        [n, r] => (*n, Some(*r)),
        _ => {
            return Err(NotYet {
                what: "`Int32.toString` without its receiver".into(),
            });
        }
    };
    match radix {
        None => {
            let n = t.expr(n)?;
            Ok(Expr::name("std::to_string").call(vec![n]))
        }
        Some(r) => {
            let args = t.operands(&[n, r])?;
            Ok(t.core("Int::toString").call(args))
        }
    }
}

/// The receiver itself: `List.toList()`, of a list that never changes,
/// and `String.toString()`.
fn same(t: &mut Translator<'_>, args: &[NodeId]) -> Result<Expr, NotYet> {
    match args {
        [x] => t.expr(*x),
        _ => Err(NotYet {
            what: "`toList` or `toString` with arguments".into(),
        }),
    }
}

/// `core::Compare::eq(a, b)`: string indices are `int32_t`s, which
/// Kotlin compares with `==`, but `i == i` is a self-comparison
/// (`-Wtautological-compare`).
fn index_eq(t: &mut Translator<'_>, args: &[NodeId]) -> Result<Expr, NotYet> {
    if args.len() != 2 {
        return Err(NotYet {
            what: "`StringIndexOption.eq` without two operands".into(),
        });
    }
    let both = t.operands(args)?;
    Ok(t.core("Compare::eq").call(both))
}

/// `core::Float64::near(x, y, relTol, absTol)`: tolerances left out at
/// the end dropped, as its defaults leave them, and one left out before
/// one given `nullptr`, an empty `NullableParam`.
fn float64_near(t: &mut Translator<'_>, args: &[NodeId]) -> Result<Expr, NotYet> {
    let given = (args.iter())
        .rposition(|&a| !matches!(t.node(a), Node::Omitted {}))
        .map_or(0, |i| i + 1);
    let args = &args[..given];
    let present: Vec<NodeId> = (args.iter().copied())
        .filter(|&a| !matches!(t.node(a), Node::Omitted {}))
        .collect();
    let mut values = t.operands(&present)?.into_iter();
    let out = (args.iter())
        .map(|&a| match t.node(a) {
            Node::Omitted {} => Expr::name("nullptr"),
            _ => values.next().unwrap_or(Expr::name("nullptr")),
        })
        .collect();
    Ok(t.core("Float64::near").call(out))
}

/// `(core::Date::getDayOfWeek(d) + 6) % 7 + 1`: ISO's weekday, Sunday 7,
/// where the runtime's, as Kotlin's, gives Sunday 0
/// (notes/kotlin-differences.md); 7 stays 7 should the runtime's change.
fn date_day_of_week(t: &mut Translator<'_>, args: &[NodeId]) -> Result<Expr, NotYet> {
    let [d] = args else {
        return Err(NotYet {
            what: "`Date.dayOfWeek` without its receiver".into(),
        });
    };
    let d = t.expr(*d)?;
    let day = t.core("Date::getDayOfWeek").call(vec![d]);
    let shifted = Expr::bin(Bin::Add, day, Expr::Int(6));
    let iso = Expr::bin(Bin::Mod, shifted, Expr::Int(7));
    Ok(Expr::bin(Bin::Add, iso, Expr::Int(1)))
}

/// std's connected keys this backend connects, sorted, as Kotlin's
/// C++ support network (`CppSupportNetwork.kt`) lists them; its other std
/// `@connected` members use their Temper bodies. Which std keys a backend
/// connects is its own (notes/tmpl/open-questions.md, 48).
pub const STD: &[&str] = &[
    "std/collections.type BitVector",
    "std/collections.type BitVector.constructor()",
    "std/collections.type BitVector.get()",
    "std/collections.type BitVector.set()",
    "std/collections.type Queue",
    "std/collections.type Queue.add()",
    "std/collections.type Queue.constructor()",
    "std/collections.type Queue.get isEmpty()",
    "std/collections.type Queue.removeFirst()",
    "std/regex.type Regex.compiledFind()",
    "std/regex.type Regex.compiledFound()",
    "std/regex.type Regex.compiledReplace()",
    "std/regex.type Regex.compiledSplit()",
    "std/regex.type RegexFormatter.pushCaptureName()",
    "std/regex.type RegexFormatter.pushCodeTo()",
    "std/regex.type RegexFormatter.regexCompileFormatted()",
    "std/temporal.type Date.constructor()",
    "std/temporal.type Date.day",
    "std/temporal.type Date.fromIsoString()",
    "std/temporal.type Date.get dayOfWeek()",
    "std/temporal.type Date.month",
    "std/temporal.type Date.toString()",
    "std/temporal.type Date.today()",
    "std/temporal.type Date.year",
    "std/temporal.type Date.yearsBetween()",
    "std/testing.type Test.bail()",
];

/// std's bodiless connected functions that this backend gives a function
/// template of the runtime's, by key: the template, given the class the
/// function's promise is of, and the runtime header that has it. std
/// `net`'s `sendRequest` sends through the runtime's pluggable client
/// (`net.hpp`). Bodiless functions not here give broken promises.
pub const BODILESS: &[(&str, &str, &str)] = &[(
    "std/net.sendRequest()",
    "net::sendRequest",
    "<temper-core/net.hpp>",
)];

/// [`BODILESS`]'s template and header for a key.
pub fn bodiless(key: &str) -> Option<(&'static str, &'static str)> {
    (BODILESS.iter())
        .find(|(k, _, _)| *k == key)
        .map(|&(_, f, header)| (f, header))
}

/// Whether this backend connects a std declaration, by its key
/// (`temper_tmpl::qname::std_key`).
pub fn connects_std(key: &str) -> bool {
    STD.binary_search(&key).is_ok()
}
