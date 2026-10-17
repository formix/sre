// Export the analysis facts that annotation passes need, without decompiling
// (fast): the function index, every instruction with its operand objects, and
// Ghidra's defined strings with their references.
//
// listing.tsv operand objects: per operand, comma-separated tokens
// R:<register> or S:<hex value>, operands separated by ';'.
//
// Script args: <output directory>
//@category SRE

import java.io.File;
import java.io.PrintWriter;

import ghidra.app.script.GhidraScript;
import ghidra.program.model.lang.Register;
import ghidra.program.model.listing.Data;
import ghidra.program.model.listing.DataIterator;
import ghidra.program.model.listing.Function;
import ghidra.program.model.listing.FunctionIterator;
import ghidra.program.model.listing.Instruction;
import ghidra.program.model.listing.InstructionIterator;
import ghidra.program.model.scalar.Scalar;
import ghidra.program.model.symbol.Reference;

public class ExportListing extends GhidraScript {

    @Override
    protected void run() throws Exception {
        File out = new File(getScriptArgs()[0]);
        out.mkdirs();

        int n = 0;
        try (PrintWriter idx = new PrintWriter(new File(out, "functions.tsv"), "UTF-8");
             PrintWriter lst = new PrintWriter(new File(out, "listing.tsv"), "UTF-8")) {
            idx.println("address\tname\tsize\tcallers\tcallees");
            lst.println("function\taddress\tmnemonic\toperands\tobjects");
            FunctionIterator it = currentProgram.getFunctionManager().getFunctions(true);
            while (it.hasNext() && !monitor.isCancelled()) {
                Function f = it.next();
                idx.printf("%s\t%s\t%d\t%d\t%d%n", f.getEntryPoint(), f.getName(),
                        f.getBody().getNumAddresses(),
                        f.getCallingFunctions(monitor).size(),
                        f.getCalledFunctions(monitor).size());
                InstructionIterator ii = currentProgram.getListing().getInstructions(f.getBody(), true);
                while (ii.hasNext()) {
                    Instruction in = ii.next();
                    StringBuilder text = new StringBuilder();
                    StringBuilder objs = new StringBuilder();
                    for (int op = 0; op < in.getNumOperands(); op++) {
                        if (op > 0) {
                            text.append(',');
                            objs.append(';');
                        }
                        text.append(in.getDefaultOperandRepresentation(op));
                        boolean first = true;
                        for (Object o : in.getOpObjects(op)) {
                            String tok = o instanceof Register ? "R:" + ((Register) o).getName()
                                : o instanceof Scalar ? "S:" + Long.toHexString(((Scalar) o).getUnsignedValue())
                                : null;
                            if (tok != null) {
                                objs.append(first ? "" : ",").append(tok);
                                first = false;
                            }
                        }
                    }
                    lst.printf("%s\t%s\t%s\t%s\t%s%n", f.getEntryPoint(), in.getAddress(),
                            in.getMnemonicString(), text.toString().replace("\t", " "), objs);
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
                StringBuilder rs = new StringBuilder();
                for (Reference ref : getReferencesTo(d.getAddress())) {
                    Function f = getFunctionContaining(ref.getFromAddress());
                    if (rs.length() > 0) {
                        rs.append(',');
                    }
                    rs.append(f != null ? f.getEntryPoint().toString() : ref.getFromAddress().toString());
                }
                String v = String.valueOf(d.getValue()).replace("\\", "\\\\").replace("\t", "\\t")
                        .replace("\n", "\\n").replace("\r", "\\r");
                s.printf("%s\t%s\t%s%n", d.getAddress(), rs, v);
            }
        }
        println("done: listed " + n + " functions");
    }
}
