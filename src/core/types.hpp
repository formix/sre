#pragma once

#include <cstdint>

// Project integer and floating-point aliases (cpp20-coding-rules.md, 4.1).
// Widths follow the original Borland C++ 3.0 16-bit build (docs/DESIGN.md,
// "Integer types"): int -> i16, long -> i32.

using i8 = std::int8_t;
using i16 = std::int16_t;
using i32 = std::int32_t;
using i64 = std::int64_t;

using u8 = std::uint8_t;
using u16 = std::uint16_t;
using u32 = std::uint32_t;
using u64 = std::uint64_t;

using f32 = float;
using f64 = double;

namespace sre::core
{

// The original computed 16-bit expressions in 16 bits, where C++ promotes
// them to 32 bits. These reproduce its wrap-around where it matters.

// Value of a 16-bit signed result that wrapped around.
constexpr i16 wrap16(i32 value)
{
    return static_cast<i16>(static_cast<u16>(static_cast<u32>(value) & 0xFFFFU));
}

// A 16-bit value reread as unsigned, as Borland's usual arithmetic
// conversions did when int and unsigned int were mixed.
constexpr u16 as_u16(i16 value)
{
    return static_cast<u16>(value);
}

} // namespace sre::core
