// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What runs.against can be asked with. */
public final class RunsAgainstQuery extends Thing {
    /** The id or the name of an environment. Without it the one that's called live or production, or else the first one. */
    public String environment() {
        return read("environment", String.class);
    }

    public RunsAgainstQuery environment(String value) {
        put("environment", value);
        return this;
    }
}
