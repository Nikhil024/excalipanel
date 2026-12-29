// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** One of the ways that a flow can go on. */
public final class PathFields extends Thing {
    public String id() {
        return read("id", String.class);
    }

    public PathFields id(String value) {
        put("id", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public PathFields name(String value) {
        put("name", value);
        return this;
    }

    public List<StepFields> steps() {
        return readList("steps", StepFields.class);
    }

    public PathFields steps(List<StepFields> value) {
        put("steps", value);
        return this;
    }
}
