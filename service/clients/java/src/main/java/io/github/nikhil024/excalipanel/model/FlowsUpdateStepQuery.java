// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What flows.updateStep can be asked with. */
public final class FlowsUpdateStepQuery extends Thing {
    /** A proposal. */
    public String draft() {
        return read("draft", String.class);
    }

    public FlowsUpdateStepQuery draft(String value) {
        put("draft", value);
        return this;
    }
}
