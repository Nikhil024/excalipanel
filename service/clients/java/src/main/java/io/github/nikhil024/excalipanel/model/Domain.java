// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class Domain extends Thing {
    public Long created() {
        return read("created", Long.class);
    }

    public Domain created(Long value) {
        put("created", value);
        return this;
    }

    public String description() {
        return read("description", String.class);
    }

    public Domain description(String value) {
        put("description", value);
        return this;
    }

    /** What apps that look at code call it, to find it again whatever its name is. */
    public List<String> handles() {
        return readList("handles", String.class);
    }

    public Domain handles(List<String> value) {
        put("handles", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public Domain id(String value) {
        put("id", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public Domain name(String value) {
        put("name", value);
        return this;
    }

    public Double order() {
        return read("order", Double.class);
    }

    public Domain order(Double value) {
        put("order", value);
        return this;
    }

    /** The hidden object that all others of the domain are in. */
    public String root() {
        return read("root", String.class);
    }

    public Domain root(String value) {
        put("root", value);
        return this;
    }

    public Long updated() {
        return read("updated", Long.class);
    }

    public Domain updated(Long value) {
        put("updated", value);
        return this;
    }
}
