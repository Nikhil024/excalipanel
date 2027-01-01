// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** An object that one is about, as it was when somebody last said that it's right. */
public final class MemoryAbout extends Thing {
    public String id() {
        return read("id", String.class);
    }

    public MemoryAbout id(String value) {
        put("id", value);
        return this;
    }

    /** What it was called then, for when it's gone. */
    public String name() {
        return read("name", String.class);
    }

    public MemoryAbout name(String value) {
        put("name", value);
        return this;
    }

    /** Tells whether it's still the same: what it is, what it's connected with, and where its code is. See [`print_of`]. */
    public String print() {
        return read("print", String.class);
    }

    public MemoryAbout print(String value) {
        put("print", value);
        return this;
    }
}
