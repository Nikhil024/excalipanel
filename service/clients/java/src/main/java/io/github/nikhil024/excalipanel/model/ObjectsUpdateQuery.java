// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What objects.update can be asked with. */
public final class ObjectsUpdateQuery extends Thing {
    /** Whether diagrams change to fit another kind or parent: what can't be on one any more is taken off, and a diagram that can't be there goes. */
    public Boolean adapt() {
        return read("adapt", Boolean.class);
    }

    public ObjectsUpdateQuery adapt(Boolean value) {
        put("adapt", value);
        return this;
    }

    /** A proposal. */
    public String draft() {
        return read("draft", String.class);
    }

    public ObjectsUpdateQuery draft(String value) {
        put("draft", value);
        return this;
    }
}
