// Pre-analysis setup for the de-overlaid SRE.EXE (see tools/deoverlay.py):
//  - assume DS = DGROUP in every code segment (Borland large model), so
//    DS-relative string and global references resolve;
//  - disassemble and create functions at every overlay entry point, which are
//    reached only through stub JMP FARs that auto-analysis does not follow.
//
// Script args: <overlay_map.json> <DGROUP paragraph, image-relative, hex>
//@category SRE

import java.io.FileReader;
import java.math.BigInteger;

import com.google.gson.JsonArray;
import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;

import ghidra.app.cmd.disassemble.DisassembleCommand;
import ghidra.app.cmd.function.CreateFunctionCmd;
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.address.SegmentedAddressSpace;
import ghidra.program.model.lang.Register;
import ghidra.program.model.mem.MemoryBlock;

public class SetupSRE extends GhidraScript {

    @Override
    protected void run() throws Exception {
        String[] args = getScriptArgs();
        JsonObject map = JsonParser.parseReader(new FileReader(args[0])).getAsJsonObject();
        int dgroup = Integer.parseInt(args[1], 16);

        // Ghidra's MZ loader maps the image at paragraph 0x1000.
        SegmentedAddressSpace space =
            (SegmentedAddressSpace) currentProgram.getAddressFactory().getDefaultAddressSpace();
        int base = currentProgram.getImageBase().getOffset() > 0
            ? (int) (currentProgram.getImageBase().getOffset() >> 4) : 0x1000;
        BigInteger ds = BigInteger.valueOf(base + dgroup);

        Register dsReg = currentProgram.getRegister("DS");
        for (MemoryBlock b : currentProgram.getMemory().getBlocks()) {
            if (b.isInitialized()) {
                currentProgram.getProgramContext().setValue(dsReg, b.getStart(), b.getEnd(), ds);
            }
        }
        println("DS assumed " + ds.toString(16) + " in all initialized blocks");

        int made = 0;
        for (JsonElement oe : map.getAsJsonArray("overlays")) {
            JsonObject o = oe.getAsJsonObject();
            int seg = base + o.get("new_seg").getAsInt();
            JsonArray entries = o.getAsJsonArray("entries");
            for (JsonElement ee : entries) {
                int off = ee.getAsJsonObject().get("target_off").getAsInt();
                Address a = space.getAddress(seg, off);
                new DisassembleCommand(a, null, true).applyTo(currentProgram, monitor);
                if (getFunctionAt(a) == null
                        && new CreateFunctionCmd(a).applyTo(currentProgram, monitor)) {
                    made++;
                }
            }
        }
        println("created " + made + " overlay entry functions");
    }
}
