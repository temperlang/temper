#pragma once
// Services (Temper RFC 674): `import(I)` of an interface links to the
// implementation the environment provides for `I`, keyed by `I`'s qname.
#include <cstdint>
#include <map>
#include <memory>
#include <mutex>
#include <random>
#include <string>
#include "any_value.hpp"
#include "casting.hpp"
#include "temper_bubble.hpp"

namespace temper {
    namespace core {

        namespace Services {
            namespace detail {
                inline std::map<std::string, std::shared_ptr<AnyValueBase>>& registry() {
                    static std::map<std::string, std::shared_ptr<AnyValueBase>> services;
                    return services;
                }

                inline std::mutex& mutex() {
                    static std::mutex m;
                    return m;
                }
            }

            /// Makes `implementation` what later `link`s of the qname give.
            template<class T>
            void provide(const std::string& qname, std::shared_ptr<T> implementation) {
                std::lock_guard<std::mutex> lock(detail::mutex());
                detail::registry()[qname] = std::shared_ptr<AnyValueBase>(std::move(implementation));
            }

            /// The implementation provided for the interface `T`, by its
            /// qname, bubbling if none is or it isn't a `T`.
            template<class T>
            std::shared_ptr<T> link(const std::string& qname) {
                std::shared_ptr<AnyValueBase> found;
                {
                    std::lock_guard<std::mutex> lock(detail::mutex());
                    auto it = detail::registry().find(qname);
                    if (it != detail::registry().end()) {
                        found = it->second;
                    }
                }
                if (found == nullptr) {
                    throw TemperBubble("no service provides " + qname);
                }
                return temper_upcast<T>(found);
            }
        }

        namespace StrongRandom {
            /// 64 random bits from the platform's nondeterministic source,
            /// for std/random's `SystemStrongRandom`.
            inline int64_t int64() {
                static std::random_device device;
                static std::mutex m;
                std::lock_guard<std::mutex> lock(m);
                uint64_t bits = 0;
                for (int i = 0; i < 64; i += 32) {
                    bits = (bits << 32) | static_cast<uint32_t>(device());
                }
                return static_cast<int64_t>(bits);
            }
        }

    }
}
