#pragma once
#include <cstdint>
#include <map>
#include <memory>
#include <utility>
#include <vector>
#include "temper_panic.hpp"
#include "base_types.hpp"
#include "expected.hpp"
#include "failure.hpp"
#include "list.hpp"
#include "nullable_param.hpp"
#include "pair.hpp"

namespace temper {
    namespace core {

        namespace Mapped {

            template<class Key, class Value>
            struct Ordered {
                std::vector<Key> order;
                std::map<Key, Value> data;
            };

            template<class Key, class Value>
            int32_t length(const std::shared_ptr<Ordered<Key, Value>>& m) {
                return static_cast<int32_t>(m->data.size());
            }

            // The key's value, or a `MissingKey` failure.
            template<class Key, class Value>
            Expected<Value, std::shared_ptr<MissingKey>> get(
                const std::shared_ptr<Ordered<Key, Value>>& m,
                Key key
            ) {
                typename std::map<Key, Value>::iterator it = m->data.find(key);
                if (it == m->data.end()) {
                    return unexpected(MissingKey::make());
                }
                return it->second;
            }

            // The key's value, or `fallback`, which may be null where
            // `Value` isn't nullable: `getOr` given a null.
            template<class Key, class Value>
            NullableParam<Value> getOrNull(
                const std::shared_ptr<Ordered<Key, Value>>& m,
                Key key,
                NullableParam<Value> fallback
            ) {
                typename std::map<Key, Value>::iterator it = m->data.find(key);
                if (it != m->data.end()) {
                    return it->second;
                }
                return fallback;
            }

            template<class Key, class Value>
            Value getOr(const std::shared_ptr<Ordered<Key, Value>>& m, Key key, Value defaultValue) {
                typename std::map<Key, Value>::iterator it = m->data.find(key);
                if (it != m->data.end()) {
                    return it->second;
                }
                return defaultValue;
            }

            template<class Key, class Value>
            bool has(const std::shared_ptr<Ordered<Key, Value>>& m, Key key) {
                return m->data.find(key) != m->data.end();
            }

            template<class Key, class Value>
            std::shared_ptr<std::vector<Key>> keys(const std::shared_ptr<Ordered<Key, Value>>& m) {
                std::shared_ptr<std::vector<Key>> result = std::make_shared<std::vector<Key>>();
                for (const Key& k : m->order) {
                    result->push_back(k);
                }
                return result;
            }

            template<class Key, class Value>
            std::shared_ptr<std::vector<Value>> values(const std::shared_ptr<Ordered<Key, Value>>& m) {
                std::shared_ptr<std::vector<Value>> result = std::make_shared<std::vector<Value>>();
                for (const Key& k : m->order) {
                    result->push_back(m->data.at(k));
                }
                return result;
            }

            template<class Key, class Value>
            std::shared_ptr<Ordered<Key, Value>> toMap(const std::shared_ptr<Ordered<Key, Value>>& m) {
                std::shared_ptr<Ordered<Key, Value>> result = std::make_shared<Ordered<Key, Value>>();
                result->data = m->data;
                result->order = m->order;
                return result;
            }

            template<class Key, class Value>
            std::shared_ptr<Ordered<Key, Value>> toMapBuilder(const std::shared_ptr<Ordered<Key, Value>>& m) {
                std::shared_ptr<Ordered<Key, Value>> result = std::make_shared<Ordered<Key, Value>>();
                result->data = m->data;
                result->order = m->order;
                return result;
            }

            // Those that call back (`forEach` and `toListWith`) are a
            // `Map`'s, which nothing changes, but a `MapBuilder` is the same
            // C++ type, which host code may pass and its callback change.
            // So each holds the map, which the callback might otherwise free
            // by reassigning what `m` refers to, and walks its keys by
            // index while there are more, copying each key and its value
            // before the callback runs, never keeping an iterator or a
            // reference into storage that a change may free, as list walks
            // do (list.hpp).
            template<class Key, class Value>
            std::shared_ptr<std::vector<std::shared_ptr<Pair<Key, Value>>>> toList(const std::shared_ptr<Ordered<Key, Value>>& m) {
                std::shared_ptr<std::vector<std::shared_ptr<Pair<Key, Value>>>> result =
                std::make_shared<std::vector<std::shared_ptr<Pair<Key, Value>>>>();
                result->reserve(m->order.size());
                for (const Key& k : m->order) {
                    result->push_back(std::make_shared<Pair<Key, Value>>(k, m->data.at(k)));
                }
                return result;
            }

            template<class Key, class Value>
            std::shared_ptr<std::vector<std::shared_ptr<Pair<Key, Value>>>> toListBuilder(const std::shared_ptr<Ordered<Key, Value>>& m) {
                return toList(m);
            }

            // `forEach` and `toListWith` with a callback that may fail
            // (RFC 164's failure parameters), as `List`'s `try` forms, and
            // each plain form as its `try` form whose callback can't fail.
            // Each holds the map and walks its keys by index, as above.
            template<class Key, class Value, class F>
            auto tryForEach(const std::shared_ptr<Ordered<Key, Value>>& m, F fn)
                -> Expected<void, List::FailureOf<F, const Key&, const Value&>> {
                const std::shared_ptr<Ordered<Key, Value>> held = m;
                for (std::size_t i = 0; i < held->order.size(); ++i) {
                    const Key k = held->order[i];
                    typename std::map<Key, Value>::const_iterator found = held->data.find(k);
                    if (found == held->data.end()) {
                        continue;
                    }
                    const Value v = found->second;
                    auto r = fn(k, v);
                    if (!r.has_value()) {
                        return unexpected(r.error());
                    }
                }
                return {};
            }

            template<class Key, class Value, class F>
            auto tryToListWith(const std::shared_ptr<Ordered<Key, Value>>& m, F fn)
                -> Expected<
                    std::shared_ptr<std::vector<List::ValueOf<F, const Key&, const Value&>>>,
                    List::FailureOf<F, const Key&, const Value&>
                > {
                auto result = std::make_shared<std::vector<List::ValueOf<F, const Key&, const Value&>>>();
                const std::shared_ptr<Ordered<Key, Value>> held = m;
                for (std::size_t i = 0; i < held->order.size(); ++i) {
                    const Key k = held->order[i];
                    typename std::map<Key, Value>::const_iterator found = held->data.find(k);
                    if (found == held->data.end()) {
                        continue;
                    }
                    const Value v = found->second;
                    auto r = fn(k, v);
                    if (!r.has_value()) {
                        return unexpected(r.error());
                    }
                    result->push_back(std::move(*r));
                }
                return result;
            }

            template<class Key, class Value, class F>
            void forEach(const std::shared_ptr<Ordered<Key, Value>>& m, F fn) {
                (void)tryForEach(m, [&fn](const Key& k, const Value& v) -> Expected<void, Never> {
                    fn(k, v);
                    return {};
                });
            }

            template<class Key, class Value, class F>
            auto toListWith(const std::shared_ptr<Ordered<Key, Value>>& m, F fn)
                -> std::shared_ptr<std::vector<decltype(fn(std::declval<const Key&>(), std::declval<const Value&>()))>> {
                return *tryToListWith(m, List::CantFail<F>{fn});
            }

            template<class Key, class Value, class F>
            auto toListBuilderWith(const std::shared_ptr<Ordered<Key, Value>>& m, F fn)
                -> std::shared_ptr<std::vector<decltype(fn(std::declval<const Key&>(), std::declval<const Value&>()))>> {
                return toListWith(m, fn);
            }

        }

    }
}
