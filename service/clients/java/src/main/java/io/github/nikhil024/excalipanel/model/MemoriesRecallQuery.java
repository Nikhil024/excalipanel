// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What memories.recall can be asked with. */
public final class MemoriesRecallQuery extends Thing {
    /** How many, 50 at most. Without it 10. */
    public Long limit() {
        return read("limit", Long.class);
    }

    public MemoriesRecallQuery limit(Long value) {
        put("limit", value);
        return this;
    }

    /** Only those about this object, something in it or something that it's in, by its id. */
    public String object() {
        return read("object", String.class);
    }

    public MemoriesRecallQuery object(String value) {
        put("object", value);
        return this;
    }

    /** In words. It goes by these and not by what they mean. */
    public String question() {
        return read("question", String.class);
    }

    public MemoriesRecallQuery question(String value) {
        put("question", value);
        return this;
    }
}
