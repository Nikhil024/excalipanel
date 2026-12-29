// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

public final class DraftFields extends Thing {
    /** Puts it aside, or takes it up again. One that was merged stays that. */
    public Boolean archived() {
        return read("archived", Boolean.class);
    }

    public DraftFields archived(Boolean value) {
        put("archived", value);
        return this;
    }

    public String description() {
        return read("description", String.class);
    }

    public DraftFields description(String value) {
        put("description", value);
        return this;
    }

    public String name() {
        return read("name", String.class);
    }

    public DraftFields name(String value) {
        put("name", value);
        return this;
    }
}
