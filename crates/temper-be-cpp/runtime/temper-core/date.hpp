#pragma once
#include <cstdint>
#include <ctime>
#include <memory>
#include <sstream>
#include <string>
#include <type_traits>
#include "temper_panic.hpp"
#include "base_types.hpp"

namespace temper {
    namespace core {

        namespace Date {

            template<class D>
            int32_t getYear(const std::shared_ptr<D>& d) {
                return d->year;
            }

            template<class D>
            int32_t getMonth(const std::shared_ptr<D>& d) {
                return d->month;
            }

            template<class D>
            int32_t getDay(const std::shared_ptr<D>& d) {
                return d->day;
            }

            template<class D>
            int32_t getDayOfWeek(const std::shared_ptr<D>& d) {
                static int t[] = {0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4};
                int64_t y = d->year;
                int64_t m = d->month;
                if (m < 1 || m > 12) {
                    panic<int32_t>("month out of range");
                }
                if (m < 3) {
                    y = y - 1;
                }
                int64_t dow = (y + y/4 - y/100 + y/400 + t[m-1] + d->day) % 7;
                if (dow < 0) {
                    dow = dow + 7;
                }
                return static_cast<int32_t>(dow);
            }

            template<class D>
            Str toString(
            const std::shared_ptr<D>& d,
            typename std::enable_if<
            std::is_same<decltype(std::declval<D>().year), int32_t>::value
            && std::is_same<decltype(std::declval<D>().month), int32_t>::value
            && std::is_same<decltype(std::declval<D>().day), int32_t>::value
            >::type* = nullptr
            ) {
                std::ostringstream oss;
                int32_t y = d->year;
                if (y < 0) {
                    oss << '-'; y = -y;
                }
                if (y < 10) {
                    oss << "000";
                } else if (y < 100) {
                    oss << "00";
                } else if (y < 1000) {
                    oss << "0";
                }
                oss << y << '-';
                if (d->month < 10) {
                    oss << '0';
                }
                oss << d->month << '-';
                if (d->day < 10) {
                    oss << '0';
                }
                oss << d->day;
                return oss.str();
            }

            template<class D>
            int32_t yearsBetween(const std::shared_ptr<D>& from, const std::shared_ptr<D>& to) {
                int32_t years = to->year - from->year;
                if (to->month < from->month
                || (to->month == from->month && to->day < from->day)) {
                    years = years - 1;
                }
                return years;
            }

            /// Whether there's such a day in the proleptic Gregorian calendar.
            inline bool isValid(int32_t year, int32_t month, int32_t day) {
                static const int32_t days[] = {31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31};
                if (month < 1 || month > 12 || day < 1) {
                    return false;
                }
                bool leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
                int32_t last = month == 2 && leap ? 29 : days[month - 1];
                return day <= last;
            }

            /// Panics unless there's such a day in the proleptic Gregorian calendar.
            inline void requireValid(int32_t year, int32_t month, int32_t day) {
                if (!isValid(year, month, day)) {
                    panic("no such date");
                }
            }

            template<class D>
            std::shared_ptr<D> makeDate(int32_t year, int32_t month, int32_t day) {
                requireValid(year, month, day);
                std::shared_ptr<D> d = std::make_shared<D>();
                d->year = year;
                d->month = month;
                d->day = day;
                return d;
            }

            template<class D>
            std::shared_ptr<D> fromIso(const Str& isoString) {
                size_t pos = 0;
                bool is_negative = false;
                if (!isoString.empty() && isoString[0] == '-') {
                    is_negative = true;
                    pos = 1;
                }
                size_t dash1 = isoString.find('-', pos);
                if (dash1 == std::string::npos) {
                    return nullptr;
                }
                size_t dash2 = isoString.find('-', dash1 + 1);
                if (dash2 == std::string::npos) {
                    return nullptr;
                }
                int32_t y = 0, m = 0, d = 0;
                try {
                    y = std::stoi(isoString.substr(pos, dash1 - pos));
                    if (is_negative) {
                        y = -y;
                    }
                    m = std::stoi(isoString.substr(dash1 + 1, dash2 - dash1 - 1));
                    d = std::stoi(isoString.substr(dash2 + 1));
                } catch (const std::exception&) {
                    return nullptr;
                }
                if (!isValid(y, m, d)) {
                    return nullptr;
                }
                return makeDate<D>(y, m, d);
            }

            template<class D>
            std::shared_ptr<D> today() {
                std::time_t now = std::time(nullptr);
                std::tm tm;
#if defined(_WIN32) || defined(_WIN64)
                localtime_s(&tm, &now);
#else
                localtime_r(&now, &tm);
#endif
                return makeDate<D>(tm.tm_year + 1900, tm.tm_mon + 1, tm.tm_mday);
            }

        }

    }
}
