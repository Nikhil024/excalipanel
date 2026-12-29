// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class LeftOut extends Thing {
    public Long count() {
        return read("count", Long.class);
    }

    public LeftOut count(Long value) {
        put("count", value);
        return this;
    }

    public String what() {
        return read("what", String.class);
    }

    public LeftOut what(String value) {
        put("what", value);
        return this;
    }
}
