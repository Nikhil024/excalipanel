// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class NewEnvironment extends Thing {
    public String color() {
        return read("color", String.class);
    }

    public NewEnvironment color(String value) {
        put("color", value);
        return this;
    }

    public String description() {
        return read("description", String.class);
    }

    public NewEnvironment description(String value) {
        put("description", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public NewEnvironment id(String value) {
        put("id", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public NewEnvironment name(String value) {
        put("name", value);
        return this;
    }

    /** Without it it's the last one. */
    public Double order() {
        return read("order", Double.class);
    }

    public NewEnvironment order(Double value) {
        put("order", value);
        return this;
    }
}
