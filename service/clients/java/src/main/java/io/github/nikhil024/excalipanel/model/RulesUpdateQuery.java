// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What rules.update can be asked with. */
public final class RulesUpdateQuery extends Thing {
    /** A proposal. */
    public String draft() {
        return read("draft", String.class);
    }

    public RulesUpdateQuery draft(String value) {
        put("draft", value);
        return this;
    }
}
