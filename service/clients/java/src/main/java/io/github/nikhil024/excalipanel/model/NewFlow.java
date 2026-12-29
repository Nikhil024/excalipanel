// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class NewFlow extends Thing {
    public String description() {
        return read("description", String.class);
    }

    public NewFlow description(String value) {
        put("description", value);
        return this;
    }

    /** The diagram it's told on. */
    public String diagram() {
        return read("diagram", String.class);
    }

    public NewFlow diagram(String value) {
        put("diagram", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public NewFlow id(String value) {
        put("id", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public NewFlow name(String value) {
        put("name", value);
        return this;
    }

    public Double order() {
        return read("order", Double.class);
    }

    public NewFlow order(Double value) {
        put("order", value);
        return this;
    }

    public List<StepFields> steps() {
        return readList("steps", StepFields.class);
    }

    public NewFlow steps(List<StepFields> value) {
        put("steps", value);
        return this;
    }
}
