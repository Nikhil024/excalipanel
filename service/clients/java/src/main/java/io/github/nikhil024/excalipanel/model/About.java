// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What something is about, with the name it had then. */
public final class About extends Thing {
    public String id() {
        return read("id", String.class);
    }

    public About id(String value) {
        put("id", value);
        return this;
    }

    /** A kind of record, such as `object`, or `version` or `draft`. */
    public String kind() {
        return read("kind", String.class);
    }

    public About kind(String value) {
        put("kind", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public About name(String value) {
        put("name", value);
        return this;
    }
}
