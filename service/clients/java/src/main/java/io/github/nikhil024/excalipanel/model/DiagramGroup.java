// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** Holds diagrams of the same scope together in lists. */
public final class DiagramGroup extends Thing {
    public String id() {
        return read("id", String.class);
    }

    public DiagramGroup id(String value) {
        put("id", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public DiagramGroup name(String value) {
        put("name", value);
        return this;
    }

    public Double order() {
        return read("order", Double.class);
    }

    public DiagramGroup order(Double value) {
        put("order", value);
        return this;
    }

    public String scope() {
        return read("scope", String.class);
    }

    public DiagramGroup scope(String value) {
        put("scope", value);
        return this;
    }
}
