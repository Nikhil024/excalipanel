// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class DomainFields extends Thing {
    public String description() {
        return read("description", String.class);
    }

    public DomainFields description(String value) {
        put("description", value);
        return this;
    }

    public List<String> handles() {
        return readList("handles", String.class);
    }

    public DomainFields handles(List<String> value) {
        put("handles", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public DomainFields name(String value) {
        put("name", value);
        return this;
    }

    public Double order() {
        return read("order", Double.class);
    }

    public DomainFields order(Double value) {
        put("order", value);
        return this;
    }
}
