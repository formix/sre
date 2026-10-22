#include "app/version.hpp"

#include <iostream>

// The terminal, the galaxy lock and the subcommands (play, reset, sysop,
// maint) come next; for now the program only reports its build.
int main() // interop: the C++ entry point
{
    std::cout << "sre " << sre::app::version << " (text set: " << sre::app::text_set << ")\n";
    return 0;
}
