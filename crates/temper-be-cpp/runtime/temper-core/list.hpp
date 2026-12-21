#pragma once
#include <algorithm>
#include <cstdint>
#include <initializer_list>
#include <memory>
#include <sstream>
#include <string>
#include <type_traits>
#include <utility>
#include <vector>
#include "temper_bubble.hpp"
#include "base_types.hpp"
#include "any_value.hpp"

namespace temper {
    namespace core {
        namespace List {

            template<class Elem, class Arg>
            typename std::enable_if<std::is_convertible<Arg, Elem>::value, Elem>::type
            convert_elem(Arg&& arg) {
                return static_cast<Elem>(std::forward<Arg>(arg));
            }

            template<class Elem, class Arg>
            typename std::enable_if<
                !std::is_convertible<Arg, Elem>::value
                && std::is_same<Elem, std::shared_ptr<AnyValueBase>>::value,
                Elem
            >::type
            convert_elem(Arg&& arg) {
                return any_box(std::forward<Arg>(arg));
            }

            // Room for a list literal's items, but none for Booleans: a vector<bool>
            // packs 64 to a word, so its first push_back makes room for most literals,
            // and g++ 12 to 14 at -O3 report a false -Warray-bounds in libstdc++'s
            // vector<bool> reserve, failing -Wall -Werror release builds.
            template<class Elem>
            void reserve_items(std::vector<Elem>& list, std::size_t n) {
                list.reserve(n);
            }

            inline void reserve_items(std::vector<bool>&, std::size_t) {}

            template<class Elem, class... Args>
            std::shared_ptr<std::vector<Elem>> make(Args... args) {
                std::shared_ptr<std::vector<Elem>> list = std::make_shared<std::vector<Elem>>();
                reserve_items(*list, sizeof...(Args));
                // Expand the pack in a braced list, which runs in order, rather than
                // recursing, which copied the rest of the pack at each step and ran past
                // the compiler's template depth for long list literals.
                int expand[] = {0, (list->push_back(convert_elem<Elem>(std::move(args))), 0)...};
                (void) expand;
                return list;
            }

            // A list literal too long for one function, which compilers take
            // a long time over, as its parts, each made by a lambda of its own.
            template<class Elem, class... Parts>
            std::shared_ptr<std::vector<Elem>> make_parts(Parts const &... parts) {
                std::initializer_list<std::shared_ptr<std::vector<Elem>>> all = {parts...};
                std::shared_ptr<std::vector<Elem>> list = std::make_shared<std::vector<Elem>>();
                std::size_t size = 0;
                for (auto const & part : all) {
                    size += part->size();
                }
                list->reserve(size);
                for (auto const & part : all) {
                    list->insert(list->end(), part->begin(), part->end());
                }
                return list;
            }

            template<
                class Base,
                class Derived,
                class = typename std::enable_if<
                    !std::is_same<Base, Derived>::value
                    && std::is_convertible<Derived, Base>::value
                >::type
            >
            std::shared_ptr<std::vector<Base>> upcast(const std::shared_ptr<std::vector<Derived>>& src) {
                std::shared_ptr<std::vector<Base>> result = std::make_shared<std::vector<Base>>();
                result->reserve(src->size());
                for (const Derived& elem : *src) {
                    result->push_back(elem);
                }
                return result;
            }

            template<class T>
            std::shared_ptr<std::vector<T>> upcast(const std::shared_ptr<std::vector<T>>& src) {
                return src;
            }

            // A list's items for a range-for in host code, `for (auto x :
            // core::List::items(lib::names()))`. It keeps the list alive for
            // the loop, where, before C++23 (P2718), a range-for over
            // `*lib::names()` refers to the vector of a temporary
            // `shared_ptr`, freed before the loop runs (C++ finds no `begin`
            // for a `shared_ptr` to a `std::vector` of its own). It reads
            // each item by index while the index is less than the list's
            // length then, as Temper's walks do, so a loop that changes a
            // builder it walks stays in bounds. For a range-for only, not
            // `<algorithm>` or ranges, and each item is a copy: take it as
            // `auto` or `const auto&`, not `auto&`. The list mustn't be null:
            // check a nullable list's none first.
            template<class Elem>
            struct Items {
                struct Iterator {
                    const std::vector<Elem>* list;
                    std::size_t index;
                    Elem operator*() const {
                        return (*list)[index];
                    }
                    Iterator& operator++() {
                        ++index;
                        return *this;
                    }
                    bool operator!=(const Iterator&) const {
                        return index < list->size();
                    }
                    bool operator==(const Iterator& other) const {
                        return !(*this != other);
                    }
                };
                std::shared_ptr<std::vector<Elem>> list;
                Iterator begin() const {
                    return Iterator{list.get(), 0};
                }
                Iterator end() const {
                    return Iterator{list.get(), 0};
                }
            };

            template<class Elem>
            Items<Elem> items(std::shared_ptr<std::vector<Elem>> list) {
                return Items<Elem>{std::move(list)};
            }

            template<class Elem>
            bool isEmpty(const std::shared_ptr<std::vector<Elem>>& list) {
                return list->empty();
            }

            template<class Elem>
            int32_t length(const std::shared_ptr<std::vector<Elem>>& list) {
                return static_cast<int32_t>(list->size());
            }

            template<class Elem>
            Elem get(const std::shared_ptr<std::vector<Elem>>& list, int32_t index) {
                int32_t sz = static_cast<int32_t>(list->size());
                if (index < 0 || index >= sz) {
                    index_out_of_bounds<Elem>(index, list->size());
                }
                return (*list)[index];
            }

            template<class Elem>
            Elem getOr(const std::shared_ptr<std::vector<Elem>>& list, int32_t index, Elem defaultValue) {
                int32_t sz = static_cast<int32_t>(list->size());
                return (index >= 0 && index < sz) ? (*list)[index] : defaultValue;
            }

            template<class Elem, class F>
            void forEach(const std::shared_ptr<std::vector<Elem>>& list, F fn) {
                const std::shared_ptr<std::vector<Elem>> held = list;
                for (std::size_t i = 0; i < held->size(); ++i) {
                    const Elem elem = (*held)[i];
                    fn(elem);
                }
            }

            template<class Elem>
            std::shared_ptr<std::vector<Elem>> toList(const std::shared_ptr<std::vector<Elem>>& list) {
                return std::make_shared<std::vector<Elem>>(*list);
            }

            template<class Elem>
            std::shared_ptr<std::vector<Elem>> toListBuilder(const std::shared_ptr<std::vector<Elem>>& list) {
                return std::make_shared<std::vector<Elem>>(*list);
            }

            // Walks, which call back (`forEach`, `map`, `filter`, `join`
            // with a function, and the `reduce`s), read item 0, 1, 2, …
            // while the index is less than the list's size at that moment,
            // so a callback that changes the builder it walks sees its
            // changes as they happen. Each copies the item before the
            // callback runs, and holds the vector itself (and `join` its
            // separator), never a reference or iterator into its storage,
            // which a change may free, nor to what a callback may reassign.

            template<class Elem, class F>
            auto map(
                const std::shared_ptr<std::vector<Elem>>& list,
                F fn
            ) -> std::shared_ptr<std::vector<decltype(fn(std::declval<const Elem&>()))>> {
                using R = decltype(fn(std::declval<const Elem&>()));
                std::shared_ptr<std::vector<R>> result = std::make_shared<std::vector<R>>();
                result->reserve(list->size());
                const std::shared_ptr<std::vector<Elem>> held = list;
                for (std::size_t i = 0; i < held->size(); ++i) {
                    const Elem elem = (*held)[i];
                    result->push_back(fn(elem));
                }
                return result;
            }

            template<class Elem, class F>
            std::shared_ptr<std::vector<Elem>> filter(const std::shared_ptr<std::vector<Elem>>& list, F fn) {
                std::shared_ptr<std::vector<Elem>> result = std::make_shared<std::vector<Elem>>();
                const std::shared_ptr<std::vector<Elem>> held = list;
                for (std::size_t i = 0; i < held->size(); ++i) {
                    const Elem elem = (*held)[i];
                    if (fn(elem)) {
                        result->push_back(elem);
                    }
                }
                return result;
            }

            template<class Elem>
            Str join(const std::shared_ptr<std::vector<Elem>>& list, const Str& separator) {
                std::ostringstream oss;
                bool first = true;
                for (const Elem& elem : *list) {
                    if (!first) {
                        oss << separator;
                    }
                    oss << elem;
                    first = false;
                }
                return Str::written_to(oss.rdbuf());
            }

            template<class Elem, class F>
            Str join(const std::shared_ptr<std::vector<Elem>>& list, const Str& separator, F fn) {
                std::ostringstream oss;
                bool first = true;
                const std::shared_ptr<std::vector<Elem>> held = list;
                const Str between = separator;
                for (std::size_t i = 0; i < held->size(); ++i) {
                    const Elem elem = (*held)[i];
                    if (!first) {
                        oss << between;
                    }
                    oss << fn(elem);
                    first = false;
                }
                return Str::written_to(oss.rdbuf());
            }

            template<class Elem, class F>
            std::shared_ptr<std::vector<Elem>> sorted(const std::shared_ptr<std::vector<Elem>>& list, F comparator) {
                std::shared_ptr<std::vector<Elem>> result = std::make_shared<std::vector<Elem>>(*list);
                std::stable_sort(
                    result->begin(),
                    result->end(),
                    [&comparator](const Elem& a, const Elem& b) {
                        return comparator(a, b) < 0;
                    }
                );
                return result;
            }

            template<class Elem>
            int32_t indexOf(const std::shared_ptr<std::vector<Elem>>& list, Elem value) {
                int32_t sz = static_cast<int32_t>(list->size());
                for (int32_t i = 0; i < sz; ++i) {
                    if ((*list)[i] == value) {
                        return i;
                    }
                }
                return -1;
            }

            template<class Elem>
            std::shared_ptr<std::vector<Elem>> slice(
                const std::shared_ptr<std::vector<Elem>>& list,
                int32_t start,
                int32_t end_pos
            ) {
                int32_t sz = static_cast<int32_t>(list->size());
                if (start < 0) {
                    start = 0;
                }
                if (end_pos > sz) {
                    end_pos = sz;
                }
                if (start >= end_pos) {
                    return std::make_shared<std::vector<Elem>>();
                }
                return std::make_shared<std::vector<Elem>>(
                    list->begin() + start,
                    list->begin() + end_pos
                );
            }

            // From `index`, defined below.
            template<class Elem, class Acc, class F>
            Acc reduceFromIndex(
                const std::shared_ptr<std::vector<Elem>>& list,
                Acc init,
                int32_t index,
                F fn
            );

            template<class Elem, class F>
            Elem reduce(const std::shared_ptr<std::vector<Elem>>& list, F fn) {
                if (list->empty()) {
                    // As reading its first value does.
                    index_out_of_bounds<Elem>(0, 0);
                }
                Elem first = (*list)[0];
                return reduceFromIndex(list, first, 1, fn);
            }

            template<class Elem, class Acc, class F>
            Acc reduceFrom(const std::shared_ptr<std::vector<Elem>>& list, Acc init, F fn) {
                return reduceFromIndex(list, init, 0, fn);
            }

            // From `index`, none past the end; a negative index fails as
            // `get` does.
            template<class Elem, class Acc, class F>
            Acc reduceFromIndex(
                const std::shared_ptr<std::vector<Elem>>& list,
                Acc init,
                int32_t index,
                F fn
            ) {
                if (index < 0) {
                    get(list, index);
                }
                const std::shared_ptr<std::vector<Elem>> held = list;
                Acc acc = init;
                for (std::size_t i = static_cast<std::size_t>(index); i < held->size(); ++i) {
                    const Elem elem = (*held)[i];
                    acc = fn(acc, elem);
                }
                return acc;
            }

        }
    }
}
