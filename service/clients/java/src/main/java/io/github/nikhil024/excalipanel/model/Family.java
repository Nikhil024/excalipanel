// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** Something that there are events of. */
public final class Family extends Thing {
    /** To be told of only one of them. */
    public List<String> events() {
        return readList("events", String.class);
    }

    public Family events(List<String> value) {
        put("events", value);
        return this;
    }

    /** To be told of all of it. */
    public String name() {
        return read("name", String.class);
    }

    public Family name(String value) {
        put("name", value);
        return this;
    }
}
