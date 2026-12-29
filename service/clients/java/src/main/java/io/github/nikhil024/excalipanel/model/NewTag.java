// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class NewTag extends Thing {
    /** As in `#a5d8ff`, or empty. */
    public String color() {
        return read("color", String.class);
    }

    public NewTag color(String value) {
        put("color", value);
        return this;
    }

    public String group() {
        return read("group", String.class);
    }

    public NewTag group(String value) {
        put("group", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public NewTag id(String value) {
        put("id", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public NewTag name(String value) {
        put("name", value);
        return this;
    }

    /** Where it is in its group. Without it it's the last. */
    public Double order() {
        return read("order", Double.class);
    }

    public NewTag order(Double value) {
        put("order", value);
        return this;
    }
}
