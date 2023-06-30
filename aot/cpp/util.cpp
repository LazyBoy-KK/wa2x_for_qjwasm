#include <iostream>
#include "llvm/MC/TargetRegistry.h"
using namespace llvm;

extern "C" void print_registered_targets() {
    for (const auto &t : TargetRegistry::targets()) {
        std::cout << t.getName() << ": " << t.getShortDescription() << std::endl;
    }
}