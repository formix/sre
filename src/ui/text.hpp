#pragma once

#include "core/types.hpp"

#include <span>
#include <string_view>

// Texts by stable key (docs/DESIGN.md, "Text"): gettext translates them
// (catalogs data/locale/<set>/<language>.po); when it has no translation
// (C locale, missing language) the English text of the set chosen at build
// time, compiled into the program, is used.
namespace sre::ui
{

// A text key; only literals, so that gettext gets a lasting C string.
class TextKey
{
public:
    consteval TextKey(const char* key) : id(key) // NOLINT(google-explicit-constructor)
    {
    }

    [[nodiscard]] const char* c_str() const
    {
        return id;
    }

private:
    const char* id;
};

struct FallbackText
{
    std::string_view key;
    std::string_view text;
};

// Generated at build time from the chosen set's en.po, sorted by key.
std::span<const FallbackText> fallback_texts();

// Sets the locale and binds the gettext domain "sre" to the catalogs.
void init_texts();

std::string_view text(TextKey key);

// The singular or plural form for n (ngettext).
std::string_view plural_text(TextKey singular, TextKey plural, i64 n);

} // namespace sre::ui
