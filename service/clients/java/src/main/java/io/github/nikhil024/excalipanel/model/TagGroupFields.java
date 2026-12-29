// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class TagGroupFields extends Thing {
    public String icon() {
        return read("icon", String.class);
    }

    public TagGroupFields icon(String value) {
        put("icon", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public TagGroupFields name(String value) {
        put("name", value);
        return this;
    }

    public Double order() {
        return read("order", Double.class);
    }

    public TagGroupFields order(Double value) {
        put("order", value);
        return this;
    }
}
