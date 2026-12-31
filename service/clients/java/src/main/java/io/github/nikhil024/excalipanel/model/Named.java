// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** Something of the model with the name it had then, for when it's gone. */
public final class Named extends Thing {
    public String id() {
        return read("id", String.class);
    }

    public Named id(String value) {
        put("id", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public Named name(String value) {
        put("name", value);
        return this;
    }
}
