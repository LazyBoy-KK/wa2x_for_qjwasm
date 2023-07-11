/*
 * Copyright (C) 2023 韩朴宇.  All rights reserved.
 * SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
 */

#include "lld/Common/Driver.h"

using namespace lld;

extern "C" int RustSafeLldMain(int argc, const char **argv) {
    SafeReturn ret = safeLldMain(argc, argv, llvm::outs(), llvm::errs());
    return ret.ret;
}