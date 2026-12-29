// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** Objects and connections that have any of these. */
public final class Facets extends Thing {
    public List<Status> status() {
        return readList("status", Status.class);
    }

    public Facets status(List<Status> value) {
        put("status", value);
        return this;
    }

    public List<String> tags() {
        return readList("tags", String.class);
    }

    public Facets tags(List<String> value) {
        put("tags", value);
        return this;
    }

    public List<String> teams() {
        return readList("teams", String.class);
    }

    public Facets teams(List<String> value) {
        put("teams", value);
        return this;
    }

    public List<String> technologies() {
        return readList("technologies", String.class);
    }

    public Facets technologies(List<String> value) {
        put("technologies", value);
        return this;
    }
}
