// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What of a model can't be as it was asked for. */
public final class Wrong extends Thing {
    /** Such as `missing-reference`, `duplicate-name`, `read-only` or `invalid-field`. */
    public String code() {
        return read("code", String.class);
    }

    public Wrong code(String value) {
        put("code", value);
        return this;
    }

    public String field() {
        return read("field", String.class);
    }

    public Wrong field(String value) {
        put("field", value);
        return this;
    }

    /** The record that's wrong. */
    public String id() {
        return read("id", String.class);
    }

    public Wrong id(String value) {
        put("id", value);
        return this;
    }

    public String message() {
        return read("message", String.class);
    }

    public Wrong message(String value) {
        put("message", value);
        return this;
    }
}
