// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** A place where things run, such as Live or Staging. Nodes are in it, and it's what `parent` and `domain` of them name. */
public final class Environment extends Thing {
    /** A color as in an element. */
    public String color() {
        return read("color", String.class);
    }

    public Environment color(String value) {
        put("color", value);
        return this;
    }

    public Long created() {
        return read("created", Long.class);
    }

    public Environment created(Long value) {
        put("created", value);
        return this;
    }

    public String description() {
        return read("description", String.class);
    }

    public Environment description(String value) {
        put("description", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public Environment id(String value) {
        put("id", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public Environment name(String value) {
        put("name", value);
        return this;
    }

    public Double order() {
        return read("order", Double.class);
    }

    public Environment order(Double value) {
        put("order", value);
        return this;
    }

    /** What people said about what runs there, by `namespace/kind/name`. */
    public Map<String, RunningTie> ties() {
        return readMap("ties", RunningTie.class);
    }

    public Environment ties(Map<String, RunningTie> value) {
        put("ties", value);
        return this;
    }

    public Long updated() {
        return read("updated", Long.class);
    }

    public Environment updated(Long value) {
        put("updated", value);
        return this;
    }
}
