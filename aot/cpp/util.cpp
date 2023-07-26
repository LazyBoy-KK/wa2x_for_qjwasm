/*
 * Copyright (C) 2023 韩朴宇.  All rights reserved.
 * SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
 */

#include "llvm/IR/GlobalValue.h"

using namespace llvm;

extern "C" void RustLLVMSetDSOLocal(LLVMValueRef Global, bool Local) {
  unwrap<GlobalValue>(Global)->setDSOLocal(Local);
}
