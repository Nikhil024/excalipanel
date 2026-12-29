// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class Wanted extends Thing {
    public String about() {
        return read("about", String.class);
    }

    public Wanted about(String value) {
        put("about", value);
        return this;
    }

    public String value() {
        return read("value", String.class);
    }

    public Wanted value(String value) {
        put("value", value);
        return this;
    }
}
