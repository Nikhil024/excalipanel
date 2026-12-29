// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** A story told on a diagram, step by step. */
public final class Flow extends Thing {
    public Long created() {
        return read("created", Long.class);
    }

    public Flow created(Long value) {
        put("created", value);
        return this;
    }

    public String description() {
        return read("description", String.class);
    }

    public Flow description(String value) {
        put("description", value);
        return this;
    }

    public String diagram() {
        return read("diagram", String.class);
    }

    public Flow diagram(String value) {
        put("diagram", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public Flow id(String value) {
        put("id", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public Flow name(String value) {
        put("name", value);
        return this;
    }

    public Double order() {
        return read("order", Double.class);
    }

    public Flow order(Double value) {
        put("order", value);
        return this;
    }

    public List<Step> steps() {
        return readList("steps", Step.class);
    }

    public Flow steps(List<Step> value) {
        put("steps", value);
        return this;
    }

    public Long updated() {
        return read("updated", Long.class);
    }

    public Flow updated(Long value) {
        put("updated", value);
        return this;
    }
}
