// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** An object with its name. */
public final class NamedObject extends Thing {
    public String id() {
        return read("id", String.class);
    }

    public NamedObject id(String value) {
        put("id", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public NamedObject name(String value) {
        put("name", value);
        return this;
    }
}
