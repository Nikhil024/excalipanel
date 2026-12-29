// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class Duplicating extends Thing {
    /** Without it, it's called the same with `copy` behind it. */
    public String name() {
        return read("name", String.class);
    }

    public Duplicating name(String value) {
        put("name", value);
        return this;
    }
}
