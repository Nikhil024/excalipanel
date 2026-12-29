// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** Nothing else of a version can change. */
public final class VersionFields extends Thing {
    public String name() {
        return read("name", String.class);
    }

    public VersionFields name(String value) {
        put("name", value);
        return this;
    }

    public String notes() {
        return read("notes", String.class);
    }

    public VersionFields notes(String value) {
        put("notes", value);
        return this;
    }
}
