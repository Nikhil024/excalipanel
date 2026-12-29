// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class NewDomain extends Thing {
    public String description() {
        return read("description", String.class);
    }

    public NewDomain description(String value) {
        put("description", value);
        return this;
    }

    public List<String> handles() {
        return readList("handles", String.class);
    }

    public NewDomain handles(List<String> value) {
        put("handles", value);
        return this;
    }

    public String id() {
        return read("id", String.class);
    }

    public NewDomain id(String value) {
        put("id", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public NewDomain name(String value) {
        put("name", value);
        return this;
    }
}
