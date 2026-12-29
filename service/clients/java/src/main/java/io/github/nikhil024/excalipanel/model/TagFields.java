// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class TagFields extends Thing {
    public String color() {
        return read("color", String.class);
    }

    public TagFields color(String value) {
        put("color", value);
        return this;
    }

    public String group() {
        return read("group", String.class);
    }

    public TagFields group(String value) {
        put("group", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public TagFields name(String value) {
        put("name", value);
        return this;
    }

    public Double order() {
        return read("order", Double.class);
    }

    public TagFields order(Double value) {
        put("order", value);
        return this;
    }
}
