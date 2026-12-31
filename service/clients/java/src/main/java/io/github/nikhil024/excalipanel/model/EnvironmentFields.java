// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class EnvironmentFields extends Thing {
    public String color() {
        return read("color", String.class);
    }

    public EnvironmentFields color(String value) {
        put("color", value);
        return this;
    }

    public String description() {
        return read("description", String.class);
    }

    public EnvironmentFields description(String value) {
        put("description", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public EnvironmentFields name(String value) {
        put("name", value);
        return this;
    }

    public Double order() {
        return read("order", Double.class);
    }

    public EnvironmentFields order(Double value) {
        put("order", value);
        return this;
    }
}
