// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class Tag extends Thing {
    /** A color as in an element. */
    public String color() {
        return read("color", String.class);
    }

    public Tag color(String value) {
        put("color", value);
        return this;
    }

    public String group() {
        return read("group", String.class);
    }

    public Tag group(String value) {
        put("group", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public Tag id(String value) {
        put("id", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public Tag name(String value) {
        put("name", value);
        return this;
    }

    public Double order() {
        return read("order", Double.class);
    }

    public Tag order(Double value) {
        put("order", value);
        return this;
    }
}
