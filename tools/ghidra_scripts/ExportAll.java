// Export every function's decompiled C, plus strings with their referencing
// functions, so reconstruction work can grep plain text instead of driving
// Ghidra interactively.
//
// Script args: <output directory>
//@category SRE

import java.io.File;
import java.io.PrintWriter;

import ghidra.app.decompiler.DecompInterface;
import ghidra.app.decompiler.DecompileResults;
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.listing.Data;
import ghidra.program.model.listing.DataIterator;
import ghidra.program.model.listing.Function;
import ghidra.program.model.listing.FunctionIterator;
import ghidra.program.model.symbol.Reference;

public class ExportAll extends GhidraScript {

    @Override
    protected void run() throws Exception {
        File out = new File(getScriptArgs()[0]);
        out.mkdirs();

        DecompInterface ifc = new DecompInterface();
        ifc.openProgram(currentProgram);

        int n = 0;
        try (PrintWriter all = new PrintWriter(new File(out, "functions.c"), "UTF-8");
             PrintWriter idx = new PrintWriter(new File(out, "functions.tsv"), "UTF-8")) {
            idx.println("address\tname\tsize\tcallers\tcallees");
            FunctionIterator it = currentProgram.getFunctionManager().getFunctions(true);
            while (it.hasNext() && !monitor.isCancelled()) {
                Function f = it.next();
                idx.printf("%s\t%s\t%d\t%d\t%d%n", f.getEntryPoint(), f.getName(),
                        f.getBody().getNumAddresses(),
                        f.getCallingFunctions(monitor).size(),
                        f.getCalledFunctions(monitor).size());
                DecompileResults r = ifc.decompileFunction(f, 120, monitor);
                all.printf("// ===== %s @ %s =====%n", f.getName(), f.getEntryPoint());
                if (r.decompileCompleted()) {
                    all.println(r.getDecompiledFunction().getC());
                } else {
                    all.println("// decompile failed: " + r.getErrorMessage());
                }
                n++;
            }
        }

        try (PrintWriter s = new PrintWriter(new File(out, "strings.tsv"), "UTF-8")) {
            s.println("address\treferencing_functions\tvalue");
            DataIterator di = currentProgram.getListing().getDefinedData(true);
            while (di.hasNext()) {
                Data d = di.next();
                if (!d.hasStringValue()) {
                    continue;
                }
                StringBuilder refs = new StringBuilder();
                for (Reference ref : getReferencesTo(d.getAddress())) {
                    Function f = getFunctionContaining(ref.getFromAddress());
                    if (refs.length() > 0) {
                        refs.append(',');
                    }
                    refs.append(f != null ? f.getEntryPoint().toString() : ref.getFromAddress().toString());
                }
                String v = String.valueOf(d.getValue()).replace("\t", "\\t").replace("\n", "\\n").replace("\r", "\\r");
                s.printf("%s\t%s\t%s%n", d.getAddress(), refs, v);
            }
        }
        println("exported " + n + " functions to " + out);
    }
}
