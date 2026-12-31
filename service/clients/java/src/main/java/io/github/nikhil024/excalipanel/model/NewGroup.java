// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class NewGroup extends Thing {
    public String id() {
        return read("id", String.class);
    }

    public NewGroup id(String value) {
        put("id", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public NewGroup name(String value) {
        put("name", value);
        return this;
    }

    public Double order() {
        return read("order", Double.class);
    }

    public NewGroup order(Double value) {
        put("order", value);
        return this;
    }

    /** What the diagrams in it look into: an object, a domain, or the landscape. */
    public String scope() {
        return read("scope", String.class);
    }

    public NewGroup scope(String value) {
        put("scope", value);
        return this;
    }
}
