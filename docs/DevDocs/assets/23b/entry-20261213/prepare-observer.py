"""Materialize the fixed source plus an observation-only patch in an isolated directory."""
import argparse, hashlib, io, json, pathlib, subprocess, tarfile, difflib

def sha(data):
    return hashlib.sha256(data).hexdigest()

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--source", required=True)
    parser.add_argument("--destination", required=True)
    parser.add_argument("--receipt", required=True)
    parser.add_argument("--cmake-patch")
    args = parser.parse_args()
    destination = pathlib.Path(args.destination)
    destination.mkdir(parents=True, exist_ok=False)
    receipt = pathlib.Path(args.receipt).resolve()
    commit = "fd20aaf2f8a14097b16552c0f8d7422cbe6105f1"
    # Reproduce the Windows materialization exactly on every host; blob identities
    # remain separately audited against the original 282-file Git manifest.
    archive = subprocess.check_output(["git", "-c", "core.autocrlf=true", "-C", args.source, "archive", commit])
    with tarfile.open(fileobj=io.BytesIO(archive)) as tar:
        tar.extractall(destination, filter="data")
    cmake_patch = pathlib.Path(args.cmake_patch).resolve() if args.cmake_patch else (receipt.parents[1]/"23a-ollvm/entry-20261213-fix2/xollvm-cmake.patch").resolve()
    subprocess.run(["git", "apply", str(cmake_patch)], cwd=destination, check=True)
    changes = {}
    def edit(name, replacements):
        path = destination/name
        before = path.read_text(encoding="utf-8")
        after = before
        for old, new in replacements:
            assert after.count(old) == 1, (name, old, after.count(old))
            after = after.replace(old, new)
        path.write_bytes(after.encode())
        changes[name] = (before, after)
    header = "include/llvm/Transforms/Obfuscator/ObfReport.h"
    edit(header, [("namespace llvm::obf {", """namespace llvm::obf {

    // Xiao 23B observation only: never consulted by transformations or RNG.
    struct XiaoObservation {
        uint64_t EligibleSites = 0;
        uint64_t Transformations = 0;
        bool BudgetLimited = false;
        std::string Reason = "no_eligible_sites";
    };
    extern thread_local XiaoObservation XiaoCurrentObservation;
"""), ("\t\tstd::string Id;", "\t\tstd::string Id;\n        XiaoObservation Xiao;")])
    for name in ["Substitution.cpp", "BogusControlFlow.cpp", "Flattening.cpp"]:
        edit(name, [("using namespace llvm;", '#include "llvm/Transforms/Obfuscator/ObfReport.h"\n\nusing namespace llvm;')])
    # Extend the already tracked change, retaining its original baseline for the diff.
    def extend(name, replacements):
        original = changes[name][0]
        edit(name, replacements)
        changes[name] = (original, changes[name][1])
    extend("Substitution.cpp", [
        ("\t\tbool modified = false;", """\t\tbool modified = false;
        SmallVector<BinaryOperator*, 64> XiaoCandidates;
        for (BasicBlock& BB : F) collectFromBlock(BB, XiaoCandidates);
        llvm::obf::XiaoCurrentObservation.EligibleSites = XiaoCandidates.size();
        if (!XiaoCandidates.empty()) llvm::obf::XiaoCurrentObservation.Reason = "";"""),
        ("\t\t\t\tMaxSites = budgetSites;", "\t\t\t\tllvm::obf::XiaoCurrentObservation.BudgetLimited = true;\n\t\t\t\tMaxSites = budgetSites;"),
        ("\t\t\t\t\t\treturn modified;", "\t\t\t\t\t\tllvm::obf::XiaoCurrentObservation.BudgetLimited = true;\n\t\t\t\t\t\treturn modified;"),
        ("\t\t\t\t++SitesDone;", "\t\t\t\t++SitesDone;\n                ++llvm::obf::XiaoCurrentObservation.Transformations;")])
    extend("BogusControlFlow.cpp", [
        ("\t\t++NumAddedBasicBlocks;", "\t\t++NumAddedBasicBlocks;\n        ++llvm::obf::XiaoCurrentObservation.Transformations;"),
        ("\t\tint probability = Ctx.Cfg.prob;", """        for (BasicBlock& BB : F) {
            if (&BB == &F.getEntryBlock() || !canObfuscateBlock(&BB)) continue;
            auto It = BB.getFirstNonPHIOrDbgOrLifetime();
            while (It != BB.end() && isa<AllocaInst>(&*It)) ++It;
            if (It != BB.end()) ++llvm::obf::XiaoCurrentObservation.EligibleSites;
        }
        if (llvm::obf::XiaoCurrentObservation.EligibleSites) llvm::obf::XiaoCurrentObservation.Reason = "";
\t\tint probability = Ctx.Cfg.prob;"""),
        ("\t\t\t\titerations = std::max", "\t\t\t\tllvm::obf::XiaoCurrentObservation.BudgetLimited = true;\n\t\t\t\titerations = std::max"),
        ("\t\t\t\t\tbreak;", "\t\t\t\t\tllvm::obf::XiaoCurrentObservation.BudgetLimited = true;\n\t\t\t\t\tbreak;"),
        ("\t\t\t\t\t\treturn modified;", "\t\t\t\t\t\tllvm::obf::XiaoCurrentObservation.BudgetLimited = true;\n\t\t\t\t\t\treturn modified;"),
        ('\t\t\tllvm::obf::recordObfPassSkip(Ctx.FOC, "bcf",', '\t\t\tllvm::obf::XiaoCurrentObservation.Reason = R;\n\t\t\tllvm::obf::recordObfPassSkip(Ctx.FOC, "bcf",')])
    extend("Flattening.cpp", [
        ('\t\tllvm::obf::recordObfPassSkip(Ctx.FOC, "flattening",\n', '\t\tllvm::obf::XiaoCurrentObservation.Reason = Str;\n\t\tllvm::obf::recordObfPassSkip(Ctx.FOC, "flattening",\n'),
        ("\tPreservedAnalyses LowerPA =", '    llvm::obf::XiaoCurrentObservation.EligibleSites = 1;\n    llvm::obf::XiaoCurrentObservation.Reason = "";\n\tPreservedAnalyses LowerPA ='),
        ("\t\t++Flattened;", "\t\t++Flattened;\n        ++llvm::obf::XiaoCurrentObservation.Transformations;"),
        ('\tllvm::obf::recordObfPassSkip(Ctx.FOC, "flattening", "flatten_failed");', '    llvm::obf::XiaoCurrentObservation.Reason = "flatten_failed";\n\tllvm::obf::recordObfPassSkip(Ctx.FOC, "flattening", "flatten_failed");')])
    edit("include/llvm/Transforms/Obfuscator.h", [
        ("\t\t\tbool Reporting =", "            std::unordered_map<std::string, llvm::obf::XiaoObservation> XiaoObservations;\n\t\t\tbool Reporting ="),
        ("\t\t\t\tPreservedAnalyses PA = Entry.Run(F, FAM);", """                llvm::obf::XiaoCurrentObservation = {};
\t\t\t\tPreservedAnalyses PA = Entry.Run(F, FAM);
                XiaoObservations[Entry.Name] = llvm::obf::XiaoCurrentObservation;"""),
        ("\t\t\t\t\tPR.Id = R.PassName;", "\t\t\t\t\tPR.Id = R.PassName;\n                    PR.Xiao = XiaoObservations[R.PassName];")])
    edit("ObfReport.cpp", [('namespace llvm::obf {', 'namespace llvm::obf {\n    thread_local XiaoObservation XiaoCurrentObservation;'), ( '\t\tO["id"] = P.Id;', '''\t\tO["id"] = P.Id;
        O["eligible"] = P.Xiao.EligibleSites > 0;
        O["eligible_sites"] = (int64_t)P.Xiao.EligibleSites;
        O["transformations"] = (int64_t)P.Xiao.Transformations;
        O["actual_changed"] = P.Xiao.Transformations > 0;
        O["observation_reason"] = P.Xiao.Reason;
        O["budget_limited"] = P.Xiao.BudgetLimited;''')])
    patch = "".join("".join(difflib.unified_diff(before.splitlines(True),after.splitlines(True),fromfile="a/"+name,tofile="b/"+name)) for name,(before,after) in sorted(changes.items()))
    (receipt/"xollvm-observation.patch").write_bytes(patch.encode())
    files = []
    for name in subprocess.check_output(["git", "-C", args.source, "ls-tree", "-r", "--name-only", commit], text=True).splitlines():
        data = (destination/name).read_bytes()
        files.append(dict(path=name,sha256=sha(data),bytes=len(data),changed_in_23b=name in changes,provenance_signed_off=False))
    assert len(files) == 282
    encoded = (json.dumps(files,indent=2)+"\n").encode()
    (receipt/"source-files.json").write_bytes(encoded)
    identity = dict(commit=commit,baseline_tree="c18e4bc9fc2b770f7957dbbedddb15b32c7910ed",files=282,
        patch_order=["23A xollvm-cmake.patch","23B xollvm-observation.patch"],observation_patch_sha256=sha(patch.encode()),
        applied_content_tree_sha256=sha("".join(f["path"]+"\0"+f["sha256"]+"\n" for f in files).encode()),manifest_sha256=sha(encoded),
        independent_review="pending",source_risk_acceptance="23A entry-20261213-fix2/source-risk-acceptance.json; 236 unproven; not extended provenance proof")
    (receipt/"source-identity.json").write_text(json.dumps(identity,indent=2)+"\n",encoding="utf-8")
    print(json.dumps(identity))

if __name__ == "__main__":
    main()

