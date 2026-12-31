// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** Where the key of a diagram is, by its top left corner. */
public final class KeyPlace extends Thing {
    public Double x() {
        return read("x", Double.class);
    }

    public KeyPlace x(Double value) {
        put("x", value);
        return this;
    }

    public Double y() {
        return read("y", Double.class);
    }

    public KeyPlace y(Double value) {
        put("y", value);
        return this;
    }
}
