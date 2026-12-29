// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class NewRevert extends Thing {
    /** Why. It's kept in the history. */
    public String reason() {
        return read("reason", String.class);
    }

    public NewRevert reason(String value) {
        put("reason", value);
        return this;
    }

    /** The version to go back to. */
    public String version() {
        return read("version", String.class);
    }

    public NewRevert version(String value) {
        put("version", value);
        return this;
    }
}
