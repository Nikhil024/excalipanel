// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class FieldChange extends Thing {
    public JsonNode after() {
        return node("after");
    }

    public FieldChange after(JsonNode value) {
        put("after", value);
        return this;
    }

    public JsonNode before() {
        return node("before");
    }

    public FieldChange before(JsonNode value) {
        put("before", value);
        return this;
    }

    /** The field, or none if the whole record came or went. */
    public String field() {
        return read("field", String.class);
    }

    public FieldChange field(String value) {
        put("field", value);
        return this;
    }

    public Subject subject() {
        return read("subject", Subject.class);
    }

    public FieldChange subject(Subject value) {
        put("subject", value);
        return this;
    }
}
