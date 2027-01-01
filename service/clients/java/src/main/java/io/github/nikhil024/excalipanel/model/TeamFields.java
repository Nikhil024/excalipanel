// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class TeamFields extends Thing {
    /** As in `#1971c2`, or empty. */
    public String color() {
        return read("color", String.class);
    }

    public TeamFields color(String value) {
        put("color", value);
        return this;
    }

    public String description() {
        return read("description", String.class);
    }

    public TeamFields description(String value) {
        put("description", value);
        return this;
    }

    /** What everybody in it may do, by landscape: `view` or `edit`. Null takes that away, and landscapes that are left out stay as they are. */
    public Map<String, Access> grants() {
        return readMap("grants", Access.class);
    }

    public TeamFields grants(Map<String, Access> value) {
        put("grants", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public TeamFields name(String value) {
        put("name", value);
        return this;
    }
}
