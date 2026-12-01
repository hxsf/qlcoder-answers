#include <array>
#include <cstdint>
#include <iostream>
#include <unordered_map>
#include <vector>

class Generator {
    std::array<uint32_t, 624> state{};
    size_t position = state.size();

public:
    Generator() {
        for (uint32_t i = 1; i < state.size(); ++i) {
            uint32_t previous = state[i - 1];
            state[i] = 1812433253U * (previous ^ (previous >> 30)) + i;
        }
    }

    uint32_t next() {
        if (position == state.size()) {
            for (size_t i = 0; i < state.size(); ++i) {
                uint32_t bits = (state[i] & 0x80000000U) |
                                (state[(i + 1) % 624] & 0x7fffffffU);
                state[i] = state[(i + 397) % 624] ^ (bits >> 1) ^
                           ((bits & 1) ? 0x9908b0dfU : 0);
            }
            position = 0;
        }
        return state[position++];
    }
};

int main() {
    uint32_t winner = 0, highest = 0;
    for (uint32_t group = 0; group < 4; ++group) {
        Generator generator;
        std::vector<uint8_t> counts(1U << 29);
        std::unordered_map<uint32_t, uint32_t> overflow;
        for (uint64_t i = 0; i < 5000000000ULL; ++i) {
            uint32_t id = generator.next();
            if ((id >> 30) != group) continue;

            uint8_t &byte = counts[(id & 0x3fffffffU) >> 1];
            unsigned shift = (id & 1U) * 4;
            uint32_t count = (byte >> shift) & 15;
            if (count == 15) {
                count += ++overflow[id];
            } else {
                byte += 1U << shift;
                ++count;
            }
            if (count > highest) {
                highest = count;
                winner = id;
            }
        }
    }
    std::cout << winner << " " << highest << "\n";
}
