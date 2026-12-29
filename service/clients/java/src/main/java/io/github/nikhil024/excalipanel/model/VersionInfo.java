// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** How things once were. What's in it is read with `?version=` at the other operations, and can't be changed. */
public final class VersionInfo extends Thing {
    public String author() {
        return read("author", String.class);
    }

    public VersionInfo author(String value) {
        put("author", value);
        return this;
    }

    /** The proposal that it's the outcome of. */
    public String draft() {
        return read("draft", String.class);
    }

    public VersionInfo draft(String value) {
        put("draft", value);
        return this;
    }

    /** The day that it was made for by itself. */
    public String due() {
        return read("due", String.class);
    }

    public VersionInfo due(String value) {
        put("due", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public VersionInfo id(String value) {
        put("id", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public VersionInfo name(String value) {
        put("name", value);
        return this;
    }

    public String notes() {
        return read("notes", String.class);
    }

    public VersionInfo notes(String value) {
        put("notes", value);
        return this;
    }

    public Long time() {
        return read("time", Long.class);
    }

    public VersionInfo time(Long value) {
        put("time", value);
        return this;
    }
}
