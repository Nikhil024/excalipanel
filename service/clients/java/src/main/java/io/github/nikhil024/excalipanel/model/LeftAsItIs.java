// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** Why somebody left it as it is. */
public final class LeftAsItIs extends Thing {
    public String author() {
        return read("author", String.class);
    }

    public LeftAsItIs author(String value) {
        put("author", value);
        return this;
    }

    public String reason() {
        return read("reason", String.class);
    }

    public LeftAsItIs reason(String value) {
        put("reason", value);
        return this;
    }

    /** In milliseconds since 1970. */
    public Long time() {
        return read("time", Long.class);
    }

    public LeftAsItIs time(Long value) {
        put("time", value);
        return this;
    }
}
