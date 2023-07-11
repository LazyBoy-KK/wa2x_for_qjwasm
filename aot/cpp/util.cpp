/*
 * Copyright (C) 2023 韩朴宇.  All rights reserved.
 * SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
 */

#include <iostream>
#include "llvm/MC/TargetRegistry.h"
using namespace llvm;

extern "C" void print_registered_targets() {
    for (const auto &t : TargetRegistry::targets()) {
        std::cout << t.getName() << ": " << t.getShortDescription() << std::endl;
    }
}