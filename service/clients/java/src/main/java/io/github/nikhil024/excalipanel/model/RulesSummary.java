// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What was looked at, and how each rule came out. */
public final class RulesSummary extends Thing {
    public Long connections() {
        return read("connections", Long.class);
    }

    public RulesSummary connections(Long value) {
        put("connections", value);
        return this;
    }

    public Long objects() {
        return read("objects", Long.class);
    }

    public RulesSummary objects(Long value) {
        put("objects", value);
        return this;
    }

    public List<RuleState> rules() {
        return readList("rules", RuleState.class);
    }

    public RulesSummary rules(List<RuleState> value) {
        put("rules", value);
        return this;
    }
}
