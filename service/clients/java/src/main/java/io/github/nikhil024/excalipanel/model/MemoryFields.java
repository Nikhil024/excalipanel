// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What to change of one. If it says something else by now, rather say a new one that takes its place. */
public final class MemoryFields extends Thing {
    public List<String> about() {
        return readList("about", String.class);
    }

    public MemoryFields about(List<String> value) {
        put("about", value);
        return this;
    }

    public MemoryKind kind() {
        return read("kind", MemoryKind.class);
    }

    public MemoryFields kind(MemoryKind value) {
        put("kind", value);
        return this;
    }

    public String text() {
        return read("text", String.class);
    }

    public MemoryFields text(String value) {
        put("text", value);
        return this;
    }

    public String title() {
        return read("title", String.class);
    }

    public MemoryFields title(String value) {
        put("title", value);
        return this;
    }
}
