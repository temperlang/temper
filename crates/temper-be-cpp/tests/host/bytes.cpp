#include <bytes-host/init.hpp>

#include <cstdint>
#include <cstdio>
#include <memory>
#include <string>
#include <vector>

namespace {

typedef std::shared_ptr<std::vector<uint8_t> const> Bytes;

std::string hex(std::vector<uint8_t> const &b) {
  std::string out;
  for (uint8_t v : b) {
    char text[3];
    std::snprintf(text, sizeof text, "%02x", v);
    out += text;
  }
  return out;
}

void line(char const *what, std::string const &value) {
  std::printf("%s %s\n", what, value.c_str());
}

struct Keeper : bytes_host::Sink {
  mutable Bytes data;
  void take(Bytes const &given) const override {
    data = given;
  }
};

}  // namespace

int main() {
  auto given = std::make_shared<std::vector<uint8_t>>(std::vector<uint8_t>{1, 2, 3});
  bytes_host::keep(given);
  (*given)[0] = 9;
  line("keep", bytes_host::heldHex());
  bytes_host::keepMaybe(given);
  (*given)[1] = 9;
  line("keepMaybe", bytes_host::heldHex());
  auto box = bytes_host::Box::make(given);
  (*given)[2] = 9;
  line("Box", box->hex());
  Bytes mine = std::make_shared<std::vector<uint8_t> const>(std::vector<uint8_t>{4, 5});
  std::string same = "false";
  if (bytes_host::same(mine) == mine) {
    same = "true";
  }
  line("same", same);
  auto six = std::make_shared<std::vector<uint8_t>>(std::vector<uint8_t>{6});
  auto parts = std::make_shared<std::vector<Bytes>>();
  parts->push_back(six);
  parts->push_back(std::make_shared<std::vector<uint8_t> const>(std::vector<uint8_t>{7}));
  bytes_host::keepAll(parts);
  (*six)[0] = 0;
  (*parts)[1] = std::make_shared<std::vector<uint8_t> const>(std::vector<uint8_t>{0});
  line("keepAll", bytes_host::keptAllHex());
  auto packet = bytes_host::Packet::make(given);
  (*given)[0] = 1;
  line("Packet", hex(*packet->get_payload()));
  bytes_host::feed(std::make_shared<Keeper>());
  line("Sink", bytes_host::heldHex());
  return 0;
}
