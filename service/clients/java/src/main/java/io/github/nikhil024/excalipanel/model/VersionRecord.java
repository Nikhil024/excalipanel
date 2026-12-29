// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** A version, without the model in it. */
public final class VersionRecord extends Thing {
    /** Who kept it. Only if it's new. */
    public String author() {
        return read("author", String.class);
    }

    public VersionRecord author(String value) {
        put("author", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public VersionRecord id(String value) {
        put("id", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public VersionRecord name(String value) {
        put("name", value);
        return this;
    }

    public String notes() {
        return read("notes", String.class);
    }

    public VersionRecord notes(String value) {
        put("notes", value);
        return this;
    }
}
