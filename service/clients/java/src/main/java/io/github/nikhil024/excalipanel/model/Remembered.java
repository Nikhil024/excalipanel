// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class Remembered extends Thing {
    /** The one that's kept. Missing if nothing was. */
    public Memory memory() {
        return read("memory", Memory.class);
    }

    public Remembered memory(Memory value) {
        put("memory", value);
        return this;
    }

    public MemoryOutcome outcome() {
        return read("outcome", MemoryOutcome.class);
    }

    public Remembered outcome(MemoryOutcome value) {
        put("outcome", value);
        return this;
    }

    public List<SimilarMemory> similar() {
        return readList("similar", SimilarMemory.class);
    }

    public Remembered similar(List<SimilarMemory> value) {
        put("similar", value);
        return this;
    }
}
