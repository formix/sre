// Apply identified function names and prototypes (tools/rtl_names.tsv format)
// to the saved project, and remove false functions inside DGROUP (data bytes
// that auto-analysis disassembled). This changes the analysis, so a full
// export (tools/export.sh) should follow.
//
// TSV columns: address (real seg:off, Ghidra numbering), name, prototype
// (C declaration, may be empty), confidence, note. Calling conventions in the
// prototype (__cdecl16far / __cdecl16near) are applied separately from the
// parsed signature.
//
// Script args: <names.tsv> <DGROUP paragraph, image-relative, hex> <DGROUP size, hex>
//@category SRE

import java.io.BufferedReader;
import java.io.FileReader;
import java.util.ArrayList;
import java.util.List;

import ghidra.app.cmd.disassemble.DisassembleCommand;
import ghidra.app.cmd.function.ApplyFunctionSignatureCmd;
import ghidra.app.cmd.function.CreateFunctionCmd;
import ghidra.app.script.GhidraScript;
import ghidra.app.util.cparser.C.CParserUtils;
import ghidra.program.model.address.Address;
import ghidra.program.model.address.SegmentedAddressSpace;
import ghidra.program.model.data.FunctionDefinitionDataType;
import ghidra.program.model.listing.Function;
import ghidra.program.model.symbol.SourceType;

public class ApplyNames extends GhidraScript {

    private static final int GHIDRA_BASE = 0x1000;
    private static final String[] CONVENTIONS = {"__cdecl16far", "__cdecl16near", "__stdcall16far"};

    @Override
    protected void run() throws Exception {
        String[] args = getScriptArgs();
        SegmentedAddressSpace space =
            (SegmentedAddressSpace) currentProgram.getAddressFactory().getDefaultAddressSpace();

        int removed = removeDgroupFunctions(space, Integer.parseInt(args[1], 16),
                Integer.parseInt(args[2], 16));

        int named = 0, created = 0, typed = 0;
        List<String> problems = new ArrayList<>();
        try (BufferedReader r = new BufferedReader(new FileReader(args[0]))) {
            String line;
            while ((line = r.readLine()) != null) {
                if (line.isEmpty() || line.startsWith("#") || line.startsWith("address\t")) {
                    continue;
                }
                String[] f = line.split("\t", -1);
                String[] so = f[0].split(":");
                Address a = space.getAddress(Integer.parseInt(so[0], 16), Integer.parseInt(so[1], 16));
                String name = f[1];
                String proto = f.length > 2 ? f[2].trim() : "";

                Function fn = getFunctionAt(a);
                if (fn == null) {
                    // A mis-sized neighbour may have swallowed this entry: split
                    // it off, then recreate the neighbour so it ends before it.
                    Function containing = getFunctionContaining(a);
                    Address neighbour = containing != null ? containing.getEntryPoint() : null;
                    if (containing != null) {
                        removeFunction(containing);
                    }
                    new DisassembleCommand(a, null, true).applyTo(currentProgram, monitor);
                    if (new CreateFunctionCmd(a).applyTo(currentProgram, monitor)) {
                        created++;
                    }
                    if (neighbour != null && getFunctionAt(neighbour) == null) {
                        new CreateFunctionCmd(neighbour).applyTo(currentProgram, monitor);
                    }
                    fn = getFunctionAt(a);
                }
                if (fn == null) {
                    problems.add(f[0] + " " + name + ": no function could be created");
                    continue;
                }
                fn.setName(name, SourceType.USER_DEFINED);
                named++;

                if (proto.isEmpty()) {
                    continue;
                }
                String convention = null;
                for (String c : CONVENTIONS) {
                    if (proto.contains(c)) {
                        convention = c;
                        proto = proto.replace(c, " ");
                    }
                }
                try {
                    FunctionDefinitionDataType def =
                        CParserUtils.parseSignature(null, currentProgram, proto + ";", true);
                    if (def == null) {
                        problems.add(f[0] + " " + name + ": prototype did not parse: " + proto);
                        continue;
                    }
                    new ApplyFunctionSignatureCmd(a, def, SourceType.USER_DEFINED)
                            .applyTo(currentProgram, monitor);
                    if (convention != null) {
                        fn.setCallingConvention(convention);
                    }
                    fn.setName(name, SourceType.USER_DEFINED);
                    typed++;
                } catch (Exception e) {
                    problems.add(f[0] + " " + name + ": " + e.getMessage());
                }
            }
        }
        for (String p : problems) {
            println("problem: " + p);
        }
        println("done: removed " + removed + " DGROUP functions; named " + named
                + " (created " + created + "), typed " + typed + ", problems " + problems.size());
    }

    private int removeDgroupFunctions(SegmentedAddressSpace space, int dgroup, int size)
            throws Exception {
        Address start = space.getAddress(GHIDRA_BASE + dgroup, 0);
        Address end = space.getAddress(GHIDRA_BASE + dgroup, size - 1);
        List<Function> doomed = new ArrayList<>();
        for (Function fn : currentProgram.getFunctionManager().getFunctions(true)) {
            Address e = fn.getEntryPoint();
            if (e.compareTo(start) >= 0 && e.compareTo(end) <= 0) {
                doomed.add(fn);
            }
        }
        for (Function fn : doomed) {
            ghidra.program.model.address.AddressSetView body = fn.getBody();
            removeFunction(fn);
            clearListing(body);
        }
        return doomed.size();
    }
}
