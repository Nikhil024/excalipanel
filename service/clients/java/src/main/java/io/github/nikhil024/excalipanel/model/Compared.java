// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What differs between an earlier and a later text of a contract. */
public final class Compared extends Thing {
    /** Whether anything of it breaks others. */
    public Boolean breaks() {
        return read("breaks", Boolean.class);
    }

    public Compared breaks(Boolean value) {
        put("breaks", value);
        return this;
    }

    /** How many of each weight there are, and as `texts` how many descriptions are others. */
    public Map<String, Long> count() {
        return readMap("count", Long.class);
    }

    public Compared count(Map<String, Long> value) {
        put("count", value);
        return this;
    }

    /** Whether there are more than are listed. */
    public Boolean cut() {
        return read("cut", Boolean.class);
    }

    public Compared cut(Boolean value) {
        put("cut", value);
        return this;
    }

    public List<Different> differences() {
        return readList("differences", Different.class);
    }

    public Compared differences(List<Different> value) {
        put("differences", value);
        return this;
    }
}
