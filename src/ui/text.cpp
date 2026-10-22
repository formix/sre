#include "ui/text.hpp"

#include "app/version.hpp"

#include <algorithm>
#include <clocale>
#include <cstdlib>
#include <string>

#include <libintl.h>

namespace sre::ui
{

namespace
{

constexpr const char* domain = "sre";

std::string_view fallback(const char* key)
{
    const std::string_view wanted(key);
    const auto texts = fallback_texts();
    const auto found = std::ranges::lower_bound(texts, wanted, {}, &FallbackText::key);
    if (found != texts.end() && found->key == wanted)
    {
        return found->text;
    }
    return wanted; // a missing text shows its key, easy to spot
}

// gettext returns its argument itself when it has no translation.
std::string_view translated_or_fallback(const char* key, const char* result)
{
    return result == key ? fallback(key) : std::string_view(result);
}

} // namespace

void init_texts()
{
    std::setlocale(LC_ALL, "");
    const char* directory = std::getenv("SRE_LOCALE_DIR");
    const std::string locale_dir = directory != nullptr ? directory : std::string(app::locale_dir);
    bindtextdomain(domain, locale_dir.c_str());
    bind_textdomain_codeset(domain, "UTF-8");
    textdomain(domain);
}

std::string_view text(TextKey key)
{
    return translated_or_fallback(key.c_str(), gettext(key.c_str()));
}

std::string_view plural_text(TextKey singular, TextKey plural, i64 n)
{
    const auto count = static_cast<unsigned long>(n < 0 ? -n : n); // interop: ngettext
    const char* result = ngettext(singular.c_str(), plural.c_str(), count);
    if (result == singular.c_str() || result == plural.c_str())
    {
        return fallback(result);
    }
    return result;
}

} // namespace sre::ui
