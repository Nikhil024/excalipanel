// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class SimilarMemory extends Thing {
    public MemoryLikeness how() {
        return read("how", MemoryLikeness.class);
    }

    public SimilarMemory how(MemoryLikeness value) {
        put("how", value);
        return this;
    }

    public Memory memory() {
        return read("memory", Memory.class);
    }

    public SimilarMemory memory(Memory value) {
        put("memory", value);
        return this;
    }

    /** How many words both have out of all that either has, from 0 to 1. */
    public Double much() {
        return read("much", Double.class);
    }

    public SimilarMemory much(Double value) {
        put("much", value);
        return this;
    }
}
