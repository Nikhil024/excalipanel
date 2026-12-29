// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What objects.delete can be asked with. */
public final class ObjectsDeleteQuery extends Thing {
    /** A proposal. */
    public String draft() {
        return read("draft", String.class);
    }

    public ObjectsDeleteQuery draft(String value) {
        put("draft", value);
        return this;
    }
}
