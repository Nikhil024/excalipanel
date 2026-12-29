// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What teams.delete can be asked with. */
public final class TeamsDeleteQuery extends Thing {
    /** Another team. Without one what the deleted one owns has an owner less, and is open to all if that was the only one. */
    public String heir() {
        return read("heir", String.class);
    }

    public TeamsDeleteQuery heir(String value) {
        put("heir", value);
        return this;
    }
}
