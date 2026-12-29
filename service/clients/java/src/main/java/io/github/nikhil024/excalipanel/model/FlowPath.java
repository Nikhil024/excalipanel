// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class FlowPath extends Thing {
    public String id() {
        return read("id", String.class);
    }

    public FlowPath id(String value) {
        put("id", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public FlowPath name(String value) {
        put("name", value);
        return this;
    }

    public List<Step> steps() {
        return readList("steps", Step.class);
    }

    public FlowPath steps(List<Step> value) {
        put("steps", value);
        return this;
    }
}
