#include "core/rng.hpp"

namespace sre::core
{

namespace
{

constexpr u64 multiplier = 6364136223846793005ULL;

} // namespace

// pcg32_srandom_r: the stream selects the increment, the seed the start.
Rng::Rng(u64 seed, u64 stream) : current{.state = 0, .increment = (stream << 1U) | 1U}
{
    next_u32();
    current.state += seed;
    next_u32();
}

Rng::Rng(const RngState& saved) : current{saved}
{
}

RngState Rng::state() const
{
    return current;
}

u32 Rng::next_u32()
{
    const u64 old_state = current.state;
    current.state = old_state * multiplier + current.increment;
    const auto xorshifted = static_cast<u32>(((old_state >> 18U) ^ old_state) >> 27U);
    const auto rotation = static_cast<u32>(old_state >> 59U);
    return (xorshifted >> rotation) | (xorshifted << ((32U - rotation) & 31U));
}

u32 Rng::below(u32 bound)
{
    if (bound == 0)
    {
        return 0;
    }
    // Reject the low values that would make some results more likely.
    const auto threshold = static_cast<u32>((0x1'0000'0000ULL - bound) % bound);
    while (true)
    {
        const u32 value = next_u32();
        if (value >= threshold)
        {
            return value % bound;
        }
    }
}

} // namespace sre::core
