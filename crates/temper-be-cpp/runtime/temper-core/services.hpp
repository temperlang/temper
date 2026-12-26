#pragma once
// Services (Temper RFC 674): `import(I)` of an interface calls the
// provider the environment has for `I`, keyed by `I`'s qname, and gives
// what it makes.
#include <cstdint>
#include <functional>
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
                using Provider = std::function<std::shared_ptr<AnyValueBase>()>;

                inline std::map<std::string, Provider>& registry() {
                    static std::map<std::string, Provider> services;
                    return services;
                }

                inline std::mutex& mutex() {
                    static std::mutex m;
                    return m;
                }
            }

            /// Makes `provider` what later `link`s of the qname call.
            template<class T>
            void provide(const std::string& qname, std::function<std::shared_ptr<T>()> provider) {
                std::lock_guard<std::mutex> lock(detail::mutex());
                detail::registry()[qname] = [provider = std::move(provider)]() {
                    return std::shared_ptr<AnyValueBase>(provider());
                };
            }

            /// What the provider for the interface `T` makes, by `T`'s
            /// qname, bubbling if there's no provider or it makes nothing.
            /// The provider runs outside the lock, so it may link too.
            template<class T>
            std::shared_ptr<T> link(const std::string& qname) {
                detail::Provider provider;
                {
                    std::lock_guard<std::mutex> lock(detail::mutex());
                    auto it = detail::registry().find(qname);
                    if (it != detail::registry().end()) {
                        provider = it->second;
                    }
                }
                std::shared_ptr<AnyValueBase> found = provider ? provider() : nullptr;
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
