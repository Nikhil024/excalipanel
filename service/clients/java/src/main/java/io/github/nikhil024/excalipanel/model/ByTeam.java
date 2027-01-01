// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What somebody has because they're in a team. */
public final class ByTeam extends Thing {
    public Access access() {
        return read("access", Access.class);
    }

    public ByTeam access(Access value) {
        put("access", value);
        return this;
    }

    public String team() {
        return read("team", String.class);
    }

    public ByTeam team(String value) {
        put("team", value);
        return this;
    }
}
