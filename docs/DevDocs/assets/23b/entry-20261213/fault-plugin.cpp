// Isolated probe only. Never included in the product manifest or accepted by preflight.
#include "llvm/IR/PassManager.h"
#include "llvm/IR/Constants.h"
#include "llvm/IR/Instructions.h"
#include "llvm/Passes/PassBuilder.h"
#include "llvm/Plugins/PassPlugin.h"
#include <cstdlib>
using namespace llvm;
struct ProbeCrash : PassInfoMixin<ProbeCrash> {
  PreservedAnalyses run(Module &, ModuleAnalysisManager &) { std::abort(); }
};
struct ProbeInvalid : PassInfoMixin<ProbeInvalid> {
  PreservedAnalyses run(Module &M, ModuleAnalysisManager &) {
    Function &F = *M.getFunction("main");
    F.getEntryBlock().getTerminator()->eraseFromParent();
    ReturnInst::Create(M.getContext(), ConstantInt::get(Type::getInt64Ty(M.getContext()), 1), &F.getEntryBlock());
    return PreservedAnalyses::none();
  }
};
extern "C" LLVM_ATTRIBUTE_WEAK PassPluginLibraryInfo llvmGetPassPluginInfo() {
  return {LLVM_PLUGIN_API_VERSION, "23b-isolated-fault", LLVM_VERSION_STRING,
    [](PassBuilder &PB) {
      PB.registerPipelineParsingCallback([](StringRef N, ModulePassManager &PM, ArrayRef<PassBuilder::PipelineElement>) {
        if (N == "23b-crash") { PM.addPass(ProbeCrash()); return true; }
        if (N == "23b-invalid") { PM.addPass(ProbeInvalid()); return true; }
        return false;
      });
    }};
}
