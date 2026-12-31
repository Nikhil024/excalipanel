// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** Why something is left as it is. */
public final class RuleException extends Thing {
    public String author() {
        return read("author", String.class);
    }

    public RuleException author(String value) {
        put("author", value);
        return this;
    }

    public String reason() {
        return read("reason", String.class);
    }

    public RuleException reason(String value) {
        put("reason", value);
        return this;
    }

    /** In milliseconds since 1970. */
    public Long time() {
        return read("time", Long.class);
    }

    public RuleException time(Long value) {
        put("time", value);
        return this;
    }
}
