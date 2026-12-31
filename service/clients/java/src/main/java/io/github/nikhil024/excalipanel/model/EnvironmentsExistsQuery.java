// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** What environments.exists can be asked with. */
public final class EnvironmentsExistsQuery extends Thing {
    /** A proposal. */
    public String draft() {
        return read("draft", String.class);
    }

    public EnvironmentsExistsQuery draft(String value) {
        put("draft", value);
        return this;
    }

    /** A version, which can only be looked at. */
    public String version() {
        return read("version", String.class);
    }

    public EnvironmentsExistsQuery version(String value) {
        put("version", value);
        return this;
    }
}
