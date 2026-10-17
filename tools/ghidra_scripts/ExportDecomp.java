// Decompile every function to functions.c (slow: ~15 minutes for SRE.EXE).
// Run only when the Ghidra analysis has changed; annotation passes work on the
// saved output instead (see tools/annotate_strings.py).
//
// Script args: <output directory>
//@category SRE

import java.io.File;
import java.io.PrintWriter;

import ghidra.app.decompiler.DecompInterface;
import ghidra.app.decompiler.DecompileResults;
import ghidra.app.script.GhidraScript;
import ghidra.program.model.listing.Function;
import ghidra.program.model.listing.FunctionIterator;

public class ExportDecomp extends GhidraScript {

    private static final int TIMEOUT_SECONDS = 120;

    @Override
    protected void run() throws Exception {
        File out = new File(getScriptArgs()[0]);
        out.mkdirs();

        DecompInterface ifc = new DecompInterface();
        ifc.openProgram(currentProgram);

        int n = 0;
        int failed = 0;
        try (PrintWriter all = new PrintWriter(new File(out, "functions.c"), "UTF-8")) {
            FunctionIterator it = currentProgram.getFunctionManager().getFunctions(true);
            while (it.hasNext() && !monitor.isCancelled()) {
                Function f = it.next();
                all.printf("// ===== %s @ %s =====%n", f.getName(), f.getEntryPoint());
                DecompileResults r = ifc.decompileFunction(f, TIMEOUT_SECONDS, monitor);
                if (r.decompileCompleted()) {
                    all.println(r.getDecompiledFunction().getC());
                } else {
                    all.println("// decompile failed: " + r.getErrorMessage());
                    failed++;
                }
                n++;
            }
        }
        println("done: decompiled " + n + " functions, " + failed + " failed");
    }
}
