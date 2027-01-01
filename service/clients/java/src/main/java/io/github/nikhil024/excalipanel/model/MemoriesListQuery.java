// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What memories.list can be asked with. */
public final class MemoriesListQuery extends Thing {
    public MemoryKind kind() {
        return read("kind", MemoryKind.class);
    }

    public MemoriesListQuery kind(MemoryKind value) {
        put("kind", value);
        return this;
    }

    /** Those about this object, something in it or something that it's in, by its id. */
    public String object() {
        return read("object", String.class);
    }

    public MemoriesListQuery object(String value) {
        put("object", value);
        return this;
    }

    public MemoryState state() {
        return read("state", MemoryState.class);
    }

    public MemoriesListQuery state(MemoryState value) {
        put("state", value);
        return this;
    }

    /** Words that all have to be in it. */
    public String text() {
        return read("text", String.class);
    }

    public MemoriesListQuery text(String value) {
        put("text", value);
        return this;
    }

    /** The `next` of the page before. */
    public String cursor() {
        return read("cursor", String.class);
    }

    public MemoriesListQuery cursor(String value) {
        put("cursor", value);
        return this;
    }

    /** How many at most, up to 200. Without it 50. */
    public Long limit() {
        return read("limit", Long.class);
    }

    public MemoriesListQuery limit(Long value) {
        put("limit", value);
        return this;
    }
}
