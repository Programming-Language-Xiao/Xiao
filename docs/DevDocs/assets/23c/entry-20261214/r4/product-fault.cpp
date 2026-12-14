// R4 isolated candidate only: digest admitted by a separately rebuilt fixture core.
// Derived from archived fault-plugin.cpp; no production manifest/source changes.
#include "llvm/IR/PassManager.h"
#include "llvm/IR/Constants.h"
#include "llvm/IR/Instructions.h"
#include "llvm/Passes/PassBuilder.h"
#include "llvm/Plugins/PassPlugin.h"
#include <cstdlib>
#include "llvm/Support/CommandLine.h"
static llvm::cl::opt<std::string> all("obf-all", llvm::cl::init(""));
static llvm::cl::opt<std::string> order("obf-pipeline-ordering", llvm::cl::init(""));
static llvm::cl::opt<unsigned long long> seed("obf-seed", llvm::cl::init(1));
static llvm::cl::opt<bool> deterministic("obf-deterministic");
static llvm::cl::opt<bool> verify("obf-verify");
static llvm::cl::opt<std::string> report("obf-report-json", llvm::cl::init(""));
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
#if FAULT_KIND == 1
        if (N == "obfuscation") { PM.addPass(ProbeCrash()); return true; }
#elif FAULT_KIND == 2
        if (N == "obfuscation") { PM.addPass(ProbeInvalid()); return true; }
#endif
        if (N == "23b-crash") { PM.addPass(ProbeCrash()); return true; }
        if (N == "23b-invalid") { PM.addPass(ProbeInvalid()); return true; }
        return false;
      });
    }};
}
