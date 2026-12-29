// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** Somebody who can be mentioned. */
public final class Reader extends Thing {
    public String name() {
        return read("name", String.class);
    }

    public Reader name(String value) {
        put("name", value);
        return this;
    }

    public String user() {
        return read("user", String.class);
    }

    public Reader user(String value) {
        put("user", value);
        return this;
    }
}
