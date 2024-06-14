/*
 * Copyright (C) 2023 韩朴宇.  All rights reserved.
 * SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
 */

#include "llvm/IR/GlobalValue.h"
#include "llvm/IR/IRBuilder.h"

using namespace llvm;

extern "C" void RustLLVMSetDSOLocal(LLVMValueRef Global, bool Local) {
  unwrap<GlobalValue>(Global)->setDSOLocal(Local);
}

extern "C" void RustBuilderSetFPConstrained(LLVMBuilderRef b) {
  auto builder = unwrap(b);
  builder->setIsFPConstrained(true);
  builder->setDefaultConstrainedRounding(RoundingMode::NearestTiesToEven);
  builder->setDefaultConstrainedExcept(fp::ebStrict);
}

