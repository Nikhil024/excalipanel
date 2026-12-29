// Made by service/clients/generate.mjs from the description of the API. Changes belong there.
package io.github.nikhil024.excalipanel.model;

import com.fasterxml.jackson.databind.JsonNode;
import java.util.List;
import java.util.Map;

/** The revisions that something was looked at. They're those of the model and of the draft, and not the one of the landscape that's in the header `Revision`. */
public final class Reviewed extends Thing {
    public Long draft() {
        return read("draft", Long.class);
    }

    public Reviewed draft(Long value) {
        put("draft", value);
        return this;
    }

    public Long model() {
        return read("model", Long.class);
    }

    public Reviewed model(Long value) {
        put("model", value);
        return this;
    }
}
