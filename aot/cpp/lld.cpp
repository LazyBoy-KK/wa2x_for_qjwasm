#include "lld/Common/Driver.h"

using namespace lld;

extern "C" int RustSafeLldMain(int argc, const char **argv) {
    SafeReturn ret = safeLldMain(argc, argv, llvm::outs(), llvm::errs());
    return ret.ret;
}