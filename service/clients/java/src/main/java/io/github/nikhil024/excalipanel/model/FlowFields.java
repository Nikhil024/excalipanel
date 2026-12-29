// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** `steps` replaces all of them. To change one, use the addresses of steps. */
public final class FlowFields extends Thing {
    public String description() {
        return read("description", String.class);
    }

    public FlowFields description(String value) {
        put("description", value);
        return this;
    }

    public String diagram() {
        return read("diagram", String.class);
    }

    public FlowFields diagram(String value) {
        put("diagram", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public FlowFields name(String value) {
        put("name", value);
        return this;
    }

    public Double order() {
        return read("order", Double.class);
    }

    public FlowFields order(Double value) {
        put("order", value);
        return this;
    }

    public List<StepFields> steps() {
        return readList("steps", StepFields.class);
    }

    public FlowFields steps(List<StepFields> value) {
        put("steps", value);
        return this;
    }
}
