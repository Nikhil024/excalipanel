// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class GroupFields extends Thing {
    public String name() {
        return read("name", String.class);
    }

    public GroupFields name(String value) {
        put("name", value);
        return this;
    }

    public Double order() {
        return read("order", Double.class);
    }

    public GroupFields order(Double value) {
        put("order", value);
        return this;
    }
}
