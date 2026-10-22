#pragma once

#include "core/types.hpp"

namespace sre::core
{

// Everything needed to resume a generator; saved in the galaxy database.
struct RngState
{
    u64 state = 0;
    u64 increment = 0;
};

// PCG32 (pcg-random.org, "pcg32_random_r"): deterministic, seedable, the
// same results with every compiler and standard library. Never global: one
// object is passed to the game logic (docs/DESIGN.md, "Randomness").
class Rng
{
public:
    Rng(u64 seed, u64 stream);
    explicit Rng(const RngState& saved);

    [[nodiscard]] RngState state() const;

    // Next 32 random bits.
    u32 next_u32();

    // Uniform value in [0, bound), without modulo bias; 0 when bound is 0.
    u32 below(u32 bound);

private:
    RngState current;
};

} // namespace sre::core
