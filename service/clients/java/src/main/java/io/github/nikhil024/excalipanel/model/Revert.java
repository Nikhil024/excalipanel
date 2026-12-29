// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** Once that somebody went back to a version. */
public final class Revert extends Thing {
    public String author() {
        return read("author", String.class);
    }

    public Revert author(String value) {
        put("author", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public Revert id(String value) {
        put("id", value);
        return this;
    }

    /** The version of how things were right before it, to undo it with. */
    public String kept() {
        return read("kept", String.class);
    }

    public Revert kept(String value) {
        put("kept", value);
        return this;
    }

    /** What was done, with the name that the version had then. */
    public String name() {
        return read("name", String.class);
    }

    public Revert name(String value) {
        put("name", value);
        return this;
    }

    public String reason() {
        return read("reason", String.class);
    }

    public Revert reason(String value) {
        put("reason", value);
        return this;
    }

    public Long time() {
        return read("time", Long.class);
    }

    public Revert time(Long value) {
        put("time", value);
        return this;
    }

    /** The version that it went back to. It may be deleted by now. Missing if that wasn't noted yet, as in older landscapes. */
    public String version() {
        return read("version", String.class);
    }

    public Revert version(String value) {
        put("version", value);
        return this;
    }
}
