// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** Whether something is there. */
public final class Exists extends Thing {
    public Boolean exists() {
        return read("exists", Boolean.class);
    }

    public Exists exists(Boolean value) {
        put("exists", value);
        return this;
    }
}
